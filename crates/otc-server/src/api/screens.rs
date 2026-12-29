//! Settings, checks and sessions of panel screens.

use axum::{
    Json,
    extract::{Path, Query, State, WebSocketUpgrade},
    http::{HeaderMap, StatusCode},
    response::Response,
};
use otc_store::{
    ScreenCheck, ScreenInput, ScreenPolicy, ScreenSession, ScreenSettings, audit, device,
    reset_screen, screen_check, screen_session, screen_sessions, screen_settings, set_screen,
    set_setting,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use crate::{
    App,
    auth::{Admin, Engineer, Operator, Viewer, session_token},
    error::{ApiError, ApiResult},
    live::{Live, same_origin},
    reach::reach,
    screens::{self, ScreenSeat},
};

#[derive(Serialize, TS)]
#[ts(export)]
pub struct DeviceScreen {
    pub settings: ScreenSettings,
    /// Set by a user; otherwise the values come from the library.
    pub own: bool,
    /// What the last connection or check found.
    pub check: Option<ScreenCheck>,
    /// Who is on the screen now or waits for it.
    pub seats: Vec<ScreenSeat>,
    pub sessions: Vec<ScreenSession>,
}

pub async fn one(
    State(app): State<App>,
    _: Viewer,
    Path(id): Path<String>,
) -> ApiResult<Json<DeviceScreen>> {
    let seats = app.screens.list(&id);
    let (d, own, check, sessions) = app
        .db
        .run(move |c| {
            Ok((
                device(c, &id)?,
                screen_settings(c, &id)?,
                screen_check(c, &id)?,
                screen_sessions(c, &id, 30)?,
            ))
        })
        .await?;
    Ok(Json(DeviceScreen {
        own: own.is_some(),
        settings: own.unwrap_or_else(|| screens::defaults(&app, &d)),
        check,
        seats,
        sessions,
    }))
}

pub async fn set(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    Json(input): Json<ScreenInput>,
) -> ApiResult<StatusCode> {
    let vault = app.vault.clone();
    let device_id = id.clone();
    app.db
        .run(move |c| {
            set_screen(c, &vault, &id, &input)?;
            let name = device(c, &id)?.name;
            let detail = json!({
                "id": id, "method": input.method, "host": input.host, "port": input.port, "url": input.url,
                "seats": input.seats,
                "passwords_changed": input.view_password.is_some() || input.control_password.is_some(),
            });
            audit(c, &me.username, "screen.settings", &name, detail)
        })
        .await?;
    app.publish(Live::Screen(device_id));
    Ok(StatusCode::NO_CONTENT)
}

pub async fn reset(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
) -> ApiResult<StatusCode> {
    let device_id = id.clone();
    app.db
        .run(move |c| {
            reset_screen(c, &id)?;
            let name = device(c, &id)?.name;
            audit(
                c,
                &me.username,
                "screen.settings",
                &name,
                json!({ "id": id, "reset": true }),
            )
        })
        .await?;
    app.publish(Live::Screen(device_id));
    Ok(StatusCode::NO_CONTENT)
}

/// Logs in and leaves again. Only on request: some panels take a single connection.
pub async fn check(
    State(app): State<App>,
    _: Operator,
    Path(id): Path<String>,
) -> ApiResult<Json<ScreenCheck>> {
    let d = app.db.run(move |c| device(c, &id)).await?;
    if app.screens.list(&d.id).iter().any(|s| s.active) {
        return Err(ApiError::conflict("screen_in_use"));
    }
    let settings = screens::settings(&app, &d).await?;
    let check = match reach(&app, &d, &settings, false).await {
        Ok((_, _, check)) | Err(check) => check,
    };
    screens::remember(&app, &d.id, check.clone()).await;
    Ok(Json(check))
}

pub async fn live(
    State(app): State<App>,
    Viewer(user): Viewer,
    Path(id): Path<String>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> ApiResult<Response> {
    same_origin(&headers)?;
    let d = app.db.run(move |c| device(c, &id)).await?;
    let token = session_token(&headers).unwrap_or_default();
    // Keys and touches are a few bytes; nothing large ever comes from a browser.
    Ok(ws
        .max_message_size(64 * 1024)
        .on_upgrade(move |socket| screens::serve(app, user, token, d, socket)))
}

pub async fn stop(
    State(app): State<App>,
    Viewer(me): Viewer,
    Path((id, seat)): Path<(String, String)>,
) -> ApiResult<StatusCode> {
    match app.screens.stop(&id, &seat, &me) {
        None => return Err(ApiError::not_found("screen_session")),
        Some(false) => return Err(ApiError::forbidden()),
        Some(true) => {}
    }
    app.db
        .run(move |c| {
            let name = device(c, &id)?.name;
            audit(
                c,
                &me.username,
                "screen.stop",
                &name,
                json!({ "id": id, "seat": seat }),
            )
        })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct Playback {
    speed: Option<f32>,
}

pub async fn replay(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    Query(q): Query<Playback>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> ApiResult<Response> {
    same_origin(&headers)?;
    let speed = q
        .speed
        .filter(|s| s.is_finite())
        .unwrap_or(1.0)
        .clamp(0.25, 16.0);
    let session = app
        .db
        .run(move |c| {
            let s = screen_session(c, &id)?;
            if s.recording.is_some() {
                let name = device(c, &s.device_id)?.name;
                audit(
                    c,
                    &me.username,
                    "screen.replay",
                    &name,
                    json!({ "session": s.id }),
                )?;
            }
            Ok(s)
        })
        .await?;
    if session.recording.is_none() {
        return Err(ApiError::not_found("recording"));
    }
    let token = session_token(&headers).unwrap_or_default();
    Ok(ws
        .max_message_size(64 * 1024)
        .on_upgrade(move |socket| screens::play(app, token, session.id, speed, socket)))
}

pub async fn policy(State(app): State<App>, _: Viewer) -> ApiResult<Json<ScreenPolicy>> {
    Ok(Json(app.db.run(|c| ScreenPolicy::load(c)).await?))
}

pub async fn set_policy(
    State(app): State<App>,
    Admin(me): Admin,
    Json(policy): Json<ScreenPolicy>,
) -> ApiResult<Json<ScreenPolicy>> {
    policy.validate()?;
    let p = policy.clone();
    app.db
        .run(move |c| {
            set_setting(c, ScreenPolicy::KEY, &p)?;
            audit(c, &me.username, "screen.policy", "", json!(p))
        })
        .await?;
    Ok(Json(policy))
}
