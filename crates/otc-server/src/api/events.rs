use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
};
use otc_store::{
    AuditEntry, EventPage, acknowledge_events, audit_entries, event_page, verify_audit,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    App,
    auth::{Admin, Operator, Viewer},
    error::ApiResult,
    live::Live,
};

#[derive(Deserialize)]
pub struct Page {
    device: Option<String>,
    before: Option<i64>,
    limit: Option<u32>,
}

pub async fn list(
    State(app): State<App>,
    _: Viewer,
    Query(p): Query<Page>,
) -> ApiResult<Json<EventPage>> {
    Ok(Json(
        app.db
            .run(move |c| event_page(c, p.device.as_deref(), p.before, p.limit.unwrap_or(100)))
            .await?,
    ))
}

pub async fn acknowledge(
    State(app): State<App>,
    Operator(me): Operator,
    Json(ids): Json<Vec<i64>>,
) -> ApiResult<StatusCode> {
    let marked = app
        .db
        .run(move |c| acknowledge_events(c, &ids, &me.username))
        .await?;
    if marked > 0 {
        app.publish(Live::Seen);
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn audit_list(
    State(app): State<App>,
    _: Admin,
    Query(p): Query<Page>,
) -> ApiResult<Json<Vec<AuditEntry>>> {
    Ok(Json(
        app.db
            .run(move |c| audit_entries(c, p.before, p.limit.unwrap_or(100)))
            .await?,
    ))
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct AuditCheck {
    /// First entry whose chain is broken; `null` when the trail is intact.
    pub broken_at: Option<i64>,
}

pub async fn audit_verify(State(app): State<App>, _: Admin) -> ApiResult<Json<AuditCheck>> {
    Ok(Json(AuditCheck {
        broken_at: app.db.run(|c| verify_audit(c)).await?,
    }))
}
