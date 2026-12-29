use std::{net::SocketAddr, path::PathBuf};

use axum::{
    Json,
    extract::{ConnectInfo, State},
    http::{HeaderMap, header},
    response::{IntoResponse, Response},
};
use otc_store::{
    Role, User, audit, create_area, create_user, has_users, session_user, set_setting, setting,
    start_session,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use crate::{
    App,
    auth::{session_cookie, session_token},
    demo,
    error::{ApiError, ApiResult},
};

/// What the page needs before anyone has logged in.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct AppState {
    pub version: String,
    pub setup_needed: bool,
    pub user: Option<User>,
    /// Suggested backup folder; only present during setup.
    pub suggested_storage: Option<String>,
    pub storage: Option<String>,
    pub demo: bool,
}

pub async fn state(State(app): State<App>, headers: HeaderMap) -> ApiResult<Json<AppState>> {
    let token = session_token(&headers).unwrap_or_default();
    let suggestion = app.dir.join("backups").display().to_string();
    let s = app
        .db
        .run(move |c| {
            let user = session_user(c, &token)?;
            let setup_needed = !has_users(c)?;
            Ok(AppState {
                version: env!("CARGO_PKG_VERSION").into(),
                setup_needed,
                storage: if user.is_some() {
                    setting(c, "storage")?
                } else {
                    None
                },
                demo: setting(c, "demo")?.unwrap_or(false),
                user,
                suggested_storage: setup_needed.then_some(suggestion),
            })
        })
        .await?;
    Ok(Json(s))
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct SetupInput {
    pub username: String,
    pub name: String,
    pub password: String,
    pub plant: String,
    pub areas: Vec<String>,
    /// Folder for programs and images; empty uses the suggestion.
    pub storage: String,
    pub demo: bool,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct SetupResult {
    pub user: User,
    /// Shown once. Without it the data cannot be opened on another computer.
    pub recovery_code: String,
}

/// Creates the folder and proves that it is writable.
fn prepare_storage(path: &str, suggestion: PathBuf) -> ApiResult<String> {
    let dir = if path.trim().is_empty() {
        suggestion
    } else {
        PathBuf::from(path.trim())
    };
    if !dir.is_absolute() {
        return Err(ApiError::invalid("invalid_storage"));
    }
    let probe = dir.join(".otcenter-write-test");
    std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(&probe, b"ok"))
        .and_then(|()| std::fs::remove_file(&probe))
        .map_err(|e| {
            ApiError::new(
                axum::http::StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_storage",
                e.to_string(),
            )
        })?;
    Ok(dir.display().to_string())
}

pub async fn setup(
    State(app): State<App>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Json(input): Json<SetupInput>,
) -> ApiResult<Response> {
    // Whoever comes first becomes administrator, so it must be someone at this computer.
    if !peer.ip().is_loopback() {
        return Err(ApiError::forbidden());
    }
    if app.db.run(|c| has_users(c)).await? {
        return Err(ApiError::conflict("already_set_up"));
    }
    let storage = prepare_storage(&input.storage, app.dir.join("backups"))?;
    let vault = app.vault.clone();
    let dir = app.dir.clone();
    let wants_demo = input.demo;
    let (user, token, recovery_code) = app
        .db
        .run(move |c| {
            let tx = c.transaction()?;
            if has_users(&tx)? {
                return Err(otc_store::StoreError::Conflict("already_set_up"));
            }
            let user = create_user(
                &tx,
                &input.username,
                &input.name,
                &input.password,
                Role::Admin,
            )?;
            let plant = create_area(&tx, None, &input.plant)?;
            for name in input.areas.iter().filter(|a| !a.trim().is_empty()) {
                create_area(&tx, Some(&plant.id), name)?;
            }
            set_setting(&tx, "storage", &storage)?;
            audit(
                &tx,
                &user.username,
                "setup",
                &plant.name,
                json!({ "storage": storage }),
            )?;
            let token = start_session(&tx, &user.id)?;
            let code = vault.create_recovery_code(&dir)?;
            tx.commit()?;
            Ok((user, token, code))
        })
        .await?;
    if wants_demo {
        demo::install(&app).await?;
    }
    Ok((
        [(header::SET_COOKIE, session_cookie(&token))],
        Json(SetupResult {
            user,
            recovery_code,
        }),
    )
        .into_response())
}
