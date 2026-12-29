//! Backup policy, jobs and watched folders.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use otc_store::{
    BackupPolicy, BackupState, Job, Reason, Role, StoreError, Watch, WatchInput, audit,
    backup_state, backup_states, create_watch, delete_watch, device, set_automatic, set_setting,
    settle_change, watch, watches,
};
use serde::Deserialize;
use serde_json::json;
use ts_rs::TS;

use crate::{
    App,
    auth::{Admin, Engineer, Operator, Viewer},
    error::{ApiError, ApiResult},
    jobs,
    live::Live,
};

pub async fn states(State(app): State<App>, _: Viewer) -> ApiResult<Json<Vec<BackupState>>> {
    Ok(Json(app.db.run(|c| backup_states(c)).await?))
}

pub async fn policy(State(app): State<App>, _: Viewer) -> ApiResult<Json<BackupPolicy>> {
    Ok(Json(app.db.run(|c| BackupPolicy::load(c)).await?))
}

pub async fn set_policy(
    State(app): State<App>,
    Admin(me): Admin,
    Json(policy): Json<BackupPolicy>,
) -> ApiResult<Json<BackupPolicy>> {
    policy.validate()?;
    let p = policy.clone();
    app.db
        .run(move |c| {
            set_setting(c, BackupPolicy::KEY, &p)?;
            audit(c, &me.username, "backup.policy", "", json!(p))
        })
        .await?;
    Ok(Json(policy))
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct BackupRequest {
    #[serde(default)]
    pub note: String,
}

pub async fn start(
    State(app): State<App>,
    Operator(me): Operator,
    Path(id): Path<String>,
    Json(input): Json<BackupRequest>,
) -> ApiResult<Json<Job>> {
    let job =
        jobs::start_backup(&app, &id, Reason::Manual, &me.username, input.note.trim()).await?;
    app.db
        .run(move |c| {
            let name = device(c, &id)?.name;
            audit(c, &me.username, "backup.start", &name, json!({}))
        })
        .await?;
    Ok(Json(job))
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct AutomaticInput {
    pub automatic: bool,
}

pub async fn automatic(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    Json(input): Json<AutomaticInput>,
) -> ApiResult<StatusCode> {
    let key = id.clone();
    app.db
        .run(move |c| {
            let name = device(c, &key)?.name;
            set_automatic(c, &key, input.automatic)?;
            audit(
                c,
                &me.username,
                "backup.automatic",
                &name,
                json!({ "on": input.automatic }),
            )
        })
        .await?;
    app.publish(Live::History(id));
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct SettleInput {
    /// The change the person looked at, from `BackupState`.
    pub changed_at: i64,
}

/// An engineer says that the newest stored version is the program in the device.
pub async fn settle(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    Json(input): Json<SettleInput>,
) -> ApiResult<StatusCode> {
    let key = id.clone();
    app.db
        .run(move |c| {
            let name = device(c, &key)?.name;
            let state = backup_state(c, &key)?;
            // The numbers of both streams count on together; the interface offers the newest.
            let Some(number) = state.project_version.max(state.device_version) else {
                return Err(StoreError::Conflict("no_version"));
            };
            settle_change(c, &key, input.changed_at)?;
            audit(
                c,
                &me.username,
                "program.settle",
                &name,
                json!({ "version": number }),
            )
        })
        .await?;
    app.publish(Live::History(id));
    Ok(StatusCode::NO_CONTENT)
}

pub async fn job_list(State(app): State<App>, _: Viewer) -> ApiResult<Json<Vec<Job>>> {
    Ok(Json(jobs::list(&app, 200).await?))
}

pub async fn watch_list(State(app): State<App>, _: Viewer) -> ApiResult<Json<Vec<Watch>>> {
    Ok(Json(app.db.run(|c| watches(c)).await?))
}

pub async fn add_watch(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    Json(input): Json<WatchInput>,
) -> ApiResult<Json<Watch>> {
    // The server may be able to read more than the user, so only an administrator points it
    // at a folder. A bridge has its own list of permitted folders.
    if input.bridge_id.is_none() {
        if me.role < Role::Admin {
            return Err(ApiError::forbidden());
        }
        if !std::path::Path::new(input.path.trim()).is_absolute() {
            return Err(ApiError::invalid("invalid_path"));
        }
    }
    let w = app
        .db
        .run(move |c| {
            let w = create_watch(c, &id, &input)?;
            let detail = json!({ "path": w.path, "pattern": w.pattern, "bridge": w.bridge_id });
            audit(
                c,
                &me.username,
                "watch.create",
                &device(c, &id)?.name,
                detail,
            )?;
            Ok(w)
        })
        .await?;
    app.publish(Live::History(w.device_id.clone()));
    Ok(Json(w))
}

pub async fn remove_watch(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
) -> ApiResult<StatusCode> {
    let device_id = app
        .db
        .run(move |c| {
            let w = watch(c, &id)?;
            delete_watch(c, &id)?;
            let name = device(c, &w.device_id)?.name;
            audit(
                c,
                &me.username,
                "watch.delete",
                &name,
                json!({ "path": w.path }),
            )?;
            Ok(w.device_id)
        })
        .await?;
    app.publish(Live::History(device_id));
    Ok(StatusCode::NO_CONTENT)
}
