//! Network access, and the bridges that use it to deliver project folders.

use std::time::Duration;

use axum::{
    Json,
    body::Body,
    extract::{FromRequestParts, Path, Query, State},
    http::{StatusCode, header, request::Parts},
};
use futures_util::TryStreamExt;
use otc_core::{
    bridge::{
        COMPUTER_HEADER, Delivery, Pairing, Report, RunEnd, RunStep, Task, ToolOffer,
        VERSION_HEADER, Work,
    },
    folder::MAX_FILES,
};
use otc_store::{
    Bridge, Reason, Watch, WatchState, audit, bridge, bridge_by_key, bridges, create_bridge,
    delete_bridge, set_bridge_tools, set_setting, watch, watches,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use super::history::store_stream;
use crate::{
    App,
    auth::{Admin, Viewer},
    error::{ApiError, ApiResult},
    live::Live,
    network::{self, NetworkAccess, NetworkState},
    tools, watcher,
};

pub async fn network(State(app): State<App>, _: Admin) -> Json<NetworkState> {
    Json(app.network.state.borrow().clone())
}

pub async fn set_network(
    State(app): State<App>,
    Admin(me): Admin,
    Json(access): Json<NetworkAccess>,
) -> ApiResult<Json<NetworkState>> {
    if access.port < 1024 {
        return Err(ApiError::invalid("invalid_port"));
    }
    let new = access.clone();
    app.db
        .run(move |c| {
            set_setting(c, network::KEY, &new)?;
            audit(c, &me.username, "network.access", "", json!(new))
        })
        .await?;
    let mut state = app.network.state.subscribe();
    state.mark_unchanged();
    app.network.changed.send_replace(());
    // The page should show whether it worked, not only that it was asked for. While the
    // server starts, news about the setting before this one may still come in.
    let answered = async {
        while state.changed().await.is_ok() && state.borrow_and_update().access != access {}
    };
    let _ = tokio::time::timeout(Duration::from_secs(6), answered).await;
    Ok(Json(app.network.state.borrow().clone()))
}

pub async fn list(State(app): State<App>, _: Viewer) -> ApiResult<Json<Vec<Bridge>>> {
    Ok(Json(app.db.run(|c| bridges(c)).await?))
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct BridgeInput {
    pub name: String,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct NewBridge {
    pub bridge: Bridge,
    /// Shown once; whoever has it can deliver files as this bridge.
    pub code: String,
}

pub async fn create(
    State(app): State<App>,
    Admin(me): Admin,
    Json(input): Json<BridgeInput>,
) -> ApiResult<Json<NewBridge>> {
    let state = app.network.state.borrow().clone();
    let (true, Some(fingerprint)) = (state.running, state.fingerprint) else {
        return Err(ApiError::conflict("network_off"));
    };
    let (bridge, key) = app
        .db
        .run(move |c| {
            let made = create_bridge(c, &input.name)?;
            audit(c, &me.username, "bridge.create", &made.0.name, json!({}))?;
            Ok(made)
        })
        .await?;
    let mut urls = state.urls;
    if state.access.address.is_none() {
        // The name still works after the server got another address.
        let name = network::computer_name();
        urls.push(format!("https://{name}:{}", state.access.port));
    }
    let code = Pairing {
        urls,
        fingerprint,
        key,
    }
    .encode();
    Ok(Json(NewBridge { bridge, code }))
}

pub async fn remove(
    State(app): State<App>,
    Admin(me): Admin,
    Path(id): Path<String>,
) -> ApiResult<StatusCode> {
    app.db
        .run(move |c| {
            let name = bridge(c, &id)?.name;
            delete_bridge(c, &id)?;
            audit(c, &me.username, "bridge.delete", &name, json!({}))
        })
        .await?;
    app.publish(Live::Inventory);
    Ok(StatusCode::NO_CONTENT)
}

/// Lets a request through only with the key of a known bridge.
pub struct Caller(Bridge);

impl FromRequestParts<App> for Caller {
    type Rejection = ApiError;
    async fn from_request_parts(parts: &mut Parts, app: &App) -> Result<Self, ApiError> {
        let field = |name: &str| {
            let v = parts.headers.get(name).and_then(|v| v.to_str().ok());
            v.unwrap_or_default().chars().take(100).collect::<String>()
        };
        let key = field(header::AUTHORIZATION.as_str());
        let key = key.strip_prefix("Bearer ").unwrap_or_default().to_string();
        let (computer, version) = (field(COMPUTER_HEADER), field(VERSION_HEADER));
        app.db
            .run(move |c| bridge_by_key(c, &key, &computer, &version))
            .await?
            .map(Self)
            .ok_or_else(|| ApiError::new(StatusCode::UNAUTHORIZED, "unknown_bridge", ""))
    }
}

/// A watched folder, but only for the bridge it was given to.
async fn own(app: &App, caller: &Bridge, id: String) -> ApiResult<Watch> {
    let w = app.db.run(move |c| watch(c, &id)).await?;
    if w.bridge_id.as_deref() != Some(&caller.id) {
        return Err(ApiError::not_found("watch"));
    }
    Ok(w)
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Asked {
    /// Only to see whether the server knows this computer. A run goes to the one that carries
    /// it out.
    look: bool,
}

pub async fn work(
    State(app): State<App>,
    Caller(me): Caller,
    Query(asked): Query<Asked>,
) -> ApiResult<Json<Work>> {
    let list = app.db.run(|c| watches(c)).await?;
    let run = match asked.look {
        true => None,
        false => app.tools.next(&me.id),
    };
    Ok(Json(Work {
        run,
        quiet_seconds: watcher::QUIET.as_secs(),
        watches: list
            .into_iter()
            .filter(|w| w.bridge_id.as_deref() == Some(&me.id))
            .map(|w| Task {
                id: w.id,
                path: w.path,
                pattern: w.pattern,
                tool: w.tool,
            })
            .collect(),
    }))
}

pub async fn state(
    State(app): State<App>,
    Caller(me): Caller,
    Path(id): Path<String>,
    Json(r): Json<Report>,
) -> ApiResult<StatusCode> {
    let w = own(&app, &me, id).await?;
    let state = match r.state.as_str() {
        "ok" => WatchState::Ok,
        "waiting" => WatchState::Waiting,
        "error" => WatchState::Error,
        _ => return Err(ApiError::invalid("invalid_state")),
    };
    let detail: String = r.detail.chars().take(300).collect();
    watcher::report(&app, &w, state, &detail, false).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The programs that the owner of the computer lets OTCenter start.
pub async fn offer(
    State(app): State<App>,
    Caller(me): Caller,
    Json(tools): Json<Vec<ToolOffer>>,
) -> ApiResult<StatusCode> {
    let is_named = |t: &ToolOffer| !t.name.trim().is_empty() && t.name.chars().count() <= 60;
    if tools.len() > 100 || !tools.iter().all(is_named) {
        return Err(ApiError::invalid("invalid_tool"));
    }
    if tools != me.tools {
        app.db
            .run(move |c| {
                let list = json!(tools.iter().map(|t| &t.name).collect::<Vec<_>>());
                set_bridge_tools(c, &me.id, &tools)?;
                audit(
                    c,
                    &me.name,
                    "bridge.tools",
                    &me.name,
                    json!({ "tools": list }),
                )
            })
            .await?;
        app.publish(Live::Inventory);
    }
    Ok(StatusCode::NO_CONTENT)
}

fn gone() -> ApiError {
    ApiError::not_found("run")
}

/// A program still runs there.
pub async fn step(
    State(app): State<App>,
    Caller(me): Caller,
    Path(id): Path<String>,
    Json(step): Json<RunStep>,
) -> ApiResult<StatusCode> {
    let text = step.text.chars().take(300).collect();
    match app.tools.step(&me.id, &id, text) {
        true => Ok(StatusCode::NO_CONTENT),
        false => Err(gone()),
    }
}

/// A file that the bridge is to load into a device right now.
pub async fn run_file(
    State(app): State<App>,
    Caller(me): Caller,
    Path((id, sha256)): Path<(String, String)>,
) -> ApiResult<Body> {
    if !app.tools.may_fetch(&me.id, &id, &sha256) {
        return Err(gone());
    }
    let path = app.archive().await?.blobs.path(&sha256)?;
    let file = tokio::fs::File::open(path).await;
    let file = file.map_err(|_| ApiError::not_found("file"))?;
    Ok(Body::from_stream(tokio_util::io::ReaderStream::new(file)))
}

#[derive(Deserialize)]
pub struct ImageFile {
    name: String,
    size: u64,
    sha256: String,
}

/// The image that a run has made. The body is the file itself.
pub async fn run_image(
    State(app): State<App>,
    Caller(me): Caller,
    Path(id): Path<String>,
    Query(about): Query<ImageFile>,
    body: Body,
) -> ApiResult<StatusCode> {
    if !app.tools.makes_image(&me.id, &id) {
        return Err(gone());
    }
    let broken =
        |e: axum::Error| ApiError::new(StatusCode::BAD_REQUEST, "upload_failed", e.to_string());
    let data = body.into_data_stream().map_err(broken);
    let about = (&*about.name, about.size, &*about.sha256);
    crate::cards::take_of_computer(&app, &id, about, data).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn end(
    State(app): State<App>,
    Caller(me): Caller,
    Path(id): Path<String>,
    Json(end): Json<RunEnd>,
) -> ApiResult<StatusCode> {
    if end.files.len() > MAX_FILES {
        return Err(ApiError::invalid("invalid_file"));
    }
    // A bridge that is late asks again and again; whoever waited has given up long ago.
    app.tools.end(&me.id, &id, end);
    Ok(StatusCode::NO_CONTENT)
}

pub async fn missing_of_run(
    State(app): State<App>,
    Caller(me): Caller,
    Path(id): Path<String>,
    hashes: Json<Vec<String>>,
) -> ApiResult<Json<Vec<String>>> {
    if !app.tools.step(&me.id, &id, String::new()) {
        return Err(gone());
    }
    absent(&app, hashes).await
}

/// Which of these files the server does not have yet.
pub async fn missing(
    State(app): State<App>,
    Caller(me): Caller,
    Path(id): Path<String>,
    hashes: Json<Vec<String>>,
) -> ApiResult<Json<Vec<String>>> {
    own(&app, &me, id).await?;
    absent(&app, hashes).await
}

async fn absent(app: &App, Json(hashes): Json<Vec<String>>) -> ApiResult<Json<Vec<String>>> {
    if hashes.len() > MAX_FILES {
        return Err(ApiError::invalid("invalid_file"));
    }
    let archive = app.archive().await?;
    let list = tokio::task::spawn_blocking(move || {
        hashes
            .into_iter()
            .filter(|h| !archive.blobs.has(h))
            .collect()
    });
    Ok(Json(list.await.map_err(|_| otc_store::StoreError::Task)?))
}

pub async fn blob(
    State(app): State<App>,
    _: Caller,
    Path(sha256): Path<String>,
    body: Body,
) -> ApiResult<StatusCode> {
    let broken =
        |e: axum::Error| ApiError::new(StatusCode::BAD_REQUEST, "upload_failed", e.to_string());
    let (stored, _) = store_stream(&app, body.into_data_stream().map_err(broken)).await?;
    if stored != sha256 {
        return Err(ApiError::invalid("upload_failed"));
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn version(
    State(app): State<App>,
    Caller(me): Caller,
    Path(id): Path<String>,
    Json(d): Json<Delivery>,
) -> ApiResult<StatusCode> {
    let w = own(&app, &me, id).await?;
    if d.files.is_empty() || d.files.len() > MAX_FILES {
        return Err(ApiError::invalid("invalid_file"));
    }
    let files = tools::originals(&app, Some(w.prefix.clone()), d.files).await?;
    let actor: String = d.actor.chars().take(100).collect();
    let made = app
        .record_project(
            &w.device_id,
            Some(&w.prefix),
            files,
            Reason::Folder,
            actor,
            String::new(),
        )
        .await?;
    watcher::report(&app, &w, WatchState::Ok, "", made.is_some()).await?;
    Ok(StatusCode::NO_CONTENT)
}
