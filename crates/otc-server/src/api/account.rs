use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use otc_store::{
    Account, Role, StoreError, User, accounts, audit, create_user, delete_user, end_session,
    start_session, update_user, user, verify_login,
};
use serde::Deserialize;
use serde_json::json;
use ts_rs::TS;

use crate::{
    App,
    auth::{Admin, Viewer, session_cookie, session_token},
    error::{ApiError, ApiResult},
};

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct LoginInput {
    pub username: String,
    pub password: String,
}

pub async fn login(State(app): State<App>, Json(input): Json<LoginInput>) -> ApiResult<Response> {
    if let Some(seconds) = app.logins.blocked(&input.username) {
        return Err(ApiError::new(
            StatusCode::TOO_MANY_REQUESTS,
            "too_many_attempts",
            seconds.to_string(),
        ));
    }
    let name = input.username.clone();
    let found = app
        .db
        .run(
            move |c| match verify_login(c, &input.username, &input.password)? {
                Some(u) => {
                    audit(c, &u.username, "login", "", json!({}))?;
                    let token = start_session(c, &u.id)?;
                    Ok(Some((u, token)))
                }
                None => Ok(None),
            },
        )
        .await?;
    match found {
        Some((user, token)) => {
            app.logins.succeeded(&name);
            Ok(([(header::SET_COOKIE, session_cookie(&token))], Json(user)).into_response())
        }
        None => {
            app.logins.missed(&name);
            Err(ApiError::new(StatusCode::UNAUTHORIZED, "wrong_login", ""))
        }
    }
}

pub async fn logout(State(app): State<App>, headers: HeaderMap) -> ApiResult<Response> {
    if let Some(token) = session_token(&headers) {
        app.db.run(move |c| end_session(c, &token)).await?;
    }
    Ok((
        [(header::SET_COOKIE, session_cookie(""))],
        StatusCode::NO_CONTENT,
    )
        .into_response())
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct PasswordChange {
    pub current: String,
    pub password: String,
}

pub async fn change_own_password(
    State(app): State<App>,
    Viewer(me): Viewer,
    Json(input): Json<PasswordChange>,
) -> ApiResult<Response> {
    let token = app
        .db
        .run(move |c| {
            if verify_login(c, &me.username, &input.current)?.is_none() {
                return Ok(None);
            }
            otc_store::set_password(c, &me.id, &input.password)?;
            audit(c, &me.username, "user.password", &me.username, json!({}))?;
            start_session(c, &me.id).map(Some)
        })
        .await?
        .ok_or_else(|| ApiError::invalid("wrong_password"))?;
    Ok((
        [(header::SET_COOKIE, session_cookie(&token))],
        StatusCode::NO_CONTENT,
    )
        .into_response())
}

pub async fn list(State(app): State<App>, _: Admin) -> ApiResult<Json<Vec<Account>>> {
    Ok(Json(app.db.run(|c| accounts(c)).await?))
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct UserInput {
    pub username: String,
    pub name: String,
    pub password: String,
    pub role: Role,
}

pub async fn create(
    State(app): State<App>,
    Admin(me): Admin,
    Json(input): Json<UserInput>,
) -> ApiResult<Json<User>> {
    let created = app
        .db
        .run(move |c| {
            let u = create_user(c, &input.username, &input.name, &input.password, input.role)?;
            audit(
                c,
                &me.username,
                "user.create",
                &u.username,
                json!({ "role": u.role }),
            )?;
            Ok(u)
        })
        .await?;
    Ok(Json(created))
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct UserUpdate {
    pub role: Role,
    pub disabled: bool,
}

pub async fn update(
    State(app): State<App>,
    Admin(me): Admin,
    Path(id): Path<String>,
    Json(input): Json<UserUpdate>,
) -> ApiResult<Json<User>> {
    let changed = app
        .db
        .run(move |c| {
            let u = update_user(c, &id, input.role, input.disabled)?;
            audit(
                c,
                &me.username,
                "user.update",
                &u.username,
                json!({ "role": u.role, "disabled": u.disabled }),
            )?;
            Ok(u)
        })
        .await?;
    Ok(Json(changed))
}

pub async fn remove(
    State(app): State<App>,
    Admin(me): Admin,
    Path(id): Path<String>,
) -> ApiResult<StatusCode> {
    app.db
        .run(move |c| {
            if id == me.id {
                return Err(StoreError::Conflict("own_account"));
            }
            let gone = delete_user(c, &id)?;
            audit(
                c,
                &me.username,
                "user.delete",
                &gone.username,
                json!({ "name": gone.name, "role": gone.role }),
            )
        })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct NewPassword {
    pub password: String,
}

pub async fn set_password(
    State(app): State<App>,
    Admin(me): Admin,
    Path(id): Path<String>,
    Json(input): Json<NewPassword>,
) -> ApiResult<StatusCode> {
    app.db
        .run(move |c| {
            otc_store::set_password(c, &id, &input.password)?;
            audit(
                c,
                &me.username,
                "user.password",
                &user(c, &id)?.username,
                json!({}),
            )
        })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Replaces the printed recovery code; the old one stops working.
pub async fn new_recovery_code(
    State(app): State<App>,
    Admin(me): Admin,
) -> ApiResult<Json<String>> {
    let (vault, dir) = (app.vault.clone(), app.dir.clone());
    let code = app.db.run(move |c| {
        let tx = c.transaction()?;
        let code = vault.new_recovery_code(&tx, &dir)?;
        // The one in the second copies has to open with the new code.
        otc_store::want_copies(&tx)?;
        audit(&tx, &me.username, "recovery_code.create", "", json!({}))?;
        tx.commit()?;
        Ok(code)
    });
    Ok(Json(code.await?))
}
