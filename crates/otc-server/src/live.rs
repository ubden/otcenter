use axum::{
    extract::{
        State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    http::{HeaderMap, StatusCode, header},
    response::Response,
};
use otc_store::{DeviceStatus, Event, Job, session_user};
use serde::Serialize;
use tokio::{
    sync::broadcast::error::RecvError,
    time::{Duration, interval},
};
use ts_rs::TS;

use crate::{
    App,
    auth::{Viewer, session_token},
    error::{ApiError, ApiResult},
};

/// Pushed to every open browser window.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
#[ts(export)]
pub enum Live {
    Status(DeviceStatus),
    Event(Event),
    Job(Job),
    /// Versions, backup state or watched folders of this device changed.
    History(String),
    /// Images of memory cards of this device changed.
    CardImages(String),
    /// Settings, sessions or the last check of this device's screen changed.
    Screen(String),
    /// Settings, state or files of the data of this panel changed.
    Data(String),
    /// The state of a second copy changed.
    Copies,
    /// Somebody has marked events as seen.
    Seen,
    /// What is known about a new version, or how far its installation is.
    Update,
    /// The device or area list changed; fetch it again.
    Inventory,
    /// Messages were lost; fetch everything again.
    Resync,
}

pub async fn upgrade(
    State(app): State<App>,
    _: Viewer,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> ApiResult<Response> {
    same_origin(&headers)?;
    let token = session_token(&headers).unwrap_or_default();
    Ok(ws.on_upgrade(move |socket| serve(app, token, socket)))
}

/// Browsers do not apply the same-origin rule to WebSockets, so it is checked here.
pub fn same_origin(headers: &HeaderMap) -> ApiResult<()> {
    let host = headers
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    let origin = headers
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    if origin.split_once("://").is_none_or(|(_, o)| o != host) {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "forbidden",
            "foreign origin",
        ));
    }
    Ok(())
}

async fn serve(app: App, token: String, mut socket: WebSocket) {
    let mut feed = app.live.subscribe();
    let mut alive = interval(Duration::from_secs(25));
    loop {
        let message = tokio::select! {
            m = feed.recv() => match m {
                Ok(m) => m,
                Err(RecvError::Lagged(_)) => Live::Resync,
                Err(RecvError::Closed) => return,
            },
            _ = alive.tick() => {
                let token = token.clone();
                // A logout or a withdrawn account also ends its open windows.
                if !matches!(app.db.run(move |c| session_user(c, &token)).await, Ok(Some(_))) {
                    return;
                }
                if socket.send(Message::Ping(Default::default())).await.is_err() {
                    return;
                }
                continue;
            }
            incoming = socket.recv() => match incoming {
                Some(Ok(_)) => continue,
                _ => return,
            }
        };
        let Ok(text) = serde_json::to_string(&message) else {
            continue;
        };
        if socket.send(Message::Text(text.into())).await.is_err() {
            return;
        }
    }
}
