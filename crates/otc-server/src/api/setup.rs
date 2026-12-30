use std::{
    net::SocketAddr,
    path::{Path, PathBuf},
};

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
pub fn prepare_storage(path: &str, suggestion: PathBuf) -> ApiResult<String> {
    let dir = if path.trim().is_empty() {
        suggestion
    } else {
        // Without a separator at the end, so that the same folder is always written alike.
        Path::new(path.trim()).components().collect()
    };
    if !dir.is_absolute() {
        return Err(ApiError::invalid("invalid_storage"));
    }
    let probe = dir.join(".otcenter-write-test");
    std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(&probe, b"ok"))
        .and_then(|()| std::fs::remove_file(&probe))
        .map_err(|e| {
            let at = dir.display().to_string();
            // The person has rights there, but the account of the service has not.
            let is_foreign = e.kind() == std::io::ErrorKind::PermissionDenied
                && crate::serve::is_service()
                && !at.starts_with(r"\\");
            let (code, detail) = match is_foreign {
                true => ("storage_rights", at),
                false => ("invalid_storage", e.to_string()),
            };
            ApiError::new(axum::http::StatusCode::UNPROCESSABLE_ENTITY, code, detail)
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
    if app.copies.restores.is_running() {
        return Err(ApiError::conflict("restore_running"));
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
            let code = vault.new_recovery_code(&tx, &dir)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_backup_folder_is_always_written_alike() {
        let dir = tempfile::tempdir().unwrap();
        let wanted = dir.path().join("Yedek").display().to_string();
        let end = std::path::MAIN_SEPARATOR;
        for given in [
            wanted.clone(),
            format!(" {wanted}{end} "),
            format!("{wanted}{end}{end}"),
        ] {
            assert_eq!(prepare_storage(&given, PathBuf::new()).unwrap(), wanted);
        }
        assert!(prepare_storage("Yedek", PathBuf::new()).is_err());
    }
}
