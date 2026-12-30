//! Second copies: where they lie, how they are, and the way back from one.

use std::{convert::Infallible, net::SocketAddr, path::PathBuf};

use axum::{
    Json,
    body::Body,
    extract::{ConnectInfo, Path, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use futures_util::stream;
use otc_store::{
    Copied, CopyTarget, CopyTargetInput, Job, audit, copied, copy_target, copy_targets,
    count_copied, delete_copy_target, device, has_users,
};
use serde::Deserialize;
use serde_json::json;
use ts_rs::TS;

use crate::{
    App,
    auth::{Admin, Engineer, Viewer},
    copies::{self, RestoreFound, RestoreInput, RestoreLook, RestoreState, Task},
    error::{ApiError, ApiResult},
    live::Live,
};

pub async fn list(State(app): State<App>, _: Viewer) -> ApiResult<Json<Vec<CopyTarget>>> {
    let list = app.db.run(|c| {
        let mut list = copy_targets(c)?;
        list.iter_mut().try_for_each(|t| count_copied(c, t))?;
        Ok(list)
    });
    Ok(Json(list.await?))
}

fn detail(t: &CopyTarget) -> serde_json::Value {
    json!({ "path": t.path, "images": t.images, "screens": t.screens, "enabled": t.enabled })
}

async fn announce(
    app: &App,
    by: String,
    action: &'static str,
    mut t: CopyTarget,
) -> ApiResult<Json<CopyTarget>> {
    let t = app.db.run(move |c| {
        audit(c, &by, action, &t.name, detail(&t))?;
        count_copied(c, &mut t)?;
        Ok(t)
    });
    let t = t.await?;
    app.publish(Live::Copies);
    Ok(Json(t))
}

pub async fn create(
    State(app): State<App>,
    Admin(me): Admin,
    Json(input): Json<CopyTargetInput>,
) -> ApiResult<Json<CopyTarget>> {
    let t = copies::save(&app, None, input).await?;
    announce(&app, me.username, "copy_target.create", t).await
}

pub async fn update(
    State(app): State<App>,
    Admin(me): Admin,
    Path(id): Path<String>,
    Json(input): Json<CopyTargetInput>,
) -> ApiResult<Json<CopyTarget>> {
    let t = copies::save(&app, Some(id), input).await?;
    announce(&app, me.username, "copy_target.update", t).await
}

/// OTCenter forgets the target. The files there stay.
pub async fn remove(
    State(app): State<App>,
    Admin(me): Admin,
    Path(id): Path<String>,
) -> ApiResult<StatusCode> {
    if copies::is_busy(&app, &id) {
        return Err(ApiError::conflict("copy_busy"));
    }
    app.db
        .run(move |c| {
            let tx = c.transaction()?;
            let t = copy_target(&tx, &id)?;
            delete_copy_target(&tx, &id)?;
            audit(&tx, &me.username, "copy_target.delete", &t.name, detail(&t))?;
            Ok(tx.commit()?)
        })
        .await?;
    app.publish(Live::Copies);
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct CopyTestInput {
    /// The target that is being changed. Its stored password is used when none is given.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub id: Option<String>,
    pub target: CopyTargetInput,
    /// Backup folder as chosen in the first setup, where nothing is stored yet. Empty for the
    /// suggested one.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub storage: Option<String>,
}

/// Answers with a `CopyTrial` in each line, as soon as it is known.
pub async fn test(
    State(app): State<App>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    admin: Result<Admin, ApiError>,
    Json(input): Json<CopyTestInput>,
) -> ApiResult<Response> {
    let mut storage = None;
    if let Err(e) = admin {
        // The first setup asks before there is an administrator, under the rule of a restore.
        may_restore(&app, peer).await.map_err(|_| e)?;
        let chosen = input.storage.unwrap_or_default();
        storage = Some(match chosen.trim() {
            "" => app.dir.join("backups"),
            chosen => PathBuf::from(chosen),
        });
    }
    let told = copies::test(&app, input.id, input.target, storage).await?;
    let lines = stream::unfold(told, |mut told| async {
        let mut line = serde_json::to_vec(&told.recv().await?).ok()?;
        line.push(b'\n');
        Some((Ok::<_, Infallible>(line), told))
    });
    let kind = [(header::CONTENT_TYPE, "application/x-ndjson")];
    Ok((kind, Body::from_stream(lines)).into_response())
}

pub async fn start(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
) -> ApiResult<Json<Job>> {
    let task = Task::Copy { full: true };
    copies::start(&app, &id, task, &me.username).await.map(Json)
}

pub async fn check(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
) -> ApiResult<Json<Job>> {
    copies::start(&app, &id, Task::Check, &me.username)
        .await
        .map(Json)
}

/// Which versions of a device exist in a second copy.
pub async fn of_device(
    State(app): State<App>,
    _: Viewer,
    Path(id): Path<String>,
) -> ApiResult<Json<Vec<Copied>>> {
    let list = app.db.run(move |c| {
        device(c, &id)?;
        copied(c, &id)
    });
    Ok(Json(list.await?))
}

/// Like the setup: only for somebody at this computer, and only while there is nothing here.
async fn may_restore(app: &App, peer: SocketAddr) -> ApiResult<()> {
    if !peer.ip().is_loopback() {
        return Err(ApiError::forbidden());
    }
    if app.db.run(|c| has_users(c)).await? {
        return Err(ApiError::conflict("already_set_up"));
    }
    Ok(())
}

pub async fn look(
    State(app): State<App>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Json(input): Json<RestoreLook>,
) -> ApiResult<Json<Vec<RestoreFound>>> {
    may_restore(&app, peer).await?;
    copies::look(input).await.map(Json)
}

pub async fn restore(
    State(app): State<App>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Json(input): Json<RestoreInput>,
) -> ApiResult<Json<RestoreState>> {
    may_restore(&app, peer).await?;
    copies::restore(&app, input, true).await.map(Json)
}

/// Also answers after the restore, when there are users again but nobody has logged in.
pub async fn restore_state(
    State(app): State<App>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
) -> ApiResult<Json<RestoreState>> {
    if !peer.ip().is_loopback() {
        return Err(ApiError::forbidden());
    }
    Ok(Json(app.copies.restores.state()))
}

pub async fn stop_restore(
    State(app): State<App>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
) -> ApiResult<StatusCode> {
    if !peer.ip().is_loopback() {
        return Err(ApiError::forbidden());
    }
    app.copies.restores.stop();
    Ok(StatusCode::NO_CONTENT)
}
