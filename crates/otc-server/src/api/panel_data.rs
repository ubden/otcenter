//! Recipes and logs of panels: the way to them, what was fetched, and its contents by date.

use std::time::Instant;

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::Response,
};
use otc_core::Driver;
use otc_drivers::ftp::Haul;
use otc_store::{
    DataContent, DataFile, DataGap, DataKind, DataTotals, DataWay, DataWayInput, Device, Job,
    Reason, StoreResult, audit, data_content, data_contents, data_file, data_files, data_totals,
    data_way, device, set_data_way,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use super::history::send;
use crate::{
    App,
    auth::{Engineer, Operator, Viewer},
    compare::{self, TextView},
    error::{ApiError, ApiResult},
    live::Live,
    panel_data::{self, DRIVER, LIMITS, blocking, grouped, kind_of, left_out},
};

/// Larger files can be downloaded, but nobody reads them in a browser.
const SHOWN: u64 = 8 << 20;
const PAGE: u32 = 200;

/// The data files of one device: how they come and what there is.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct DeviceData {
    /// `null` until somebody has set it up.
    pub way: Option<DataWay>,
    pub totals: DataTotals,
    /// The value of the option `panel` that fits the model, to begin with. `null`: this model
    /// is not known to hand out such files.
    pub panel: Option<&'static str>,
}

fn panel_of(model: &str) -> Option<&'static str> {
    let families = [
        ("weintek.", "weintek"),
        ("delta.dop-", "dop100"),
        ("mitsubishi.got", "got2000"),
    ];
    let found = families.iter().find(|(start, _)| model.starts_with(start));
    found.map(|(_, panel)| *panel)
}

pub async fn one(
    State(app): State<App>,
    _: Viewer,
    Path(id): Path<String>,
) -> ApiResult<Json<DeviceData>> {
    let find = move |c: &mut _| {
        Ok(DeviceData {
            panel: panel_of(&device(c, &id)?.model_id),
            way: data_way(c, &id)?,
            totals: data_totals(c, &id)?,
        })
    };
    Ok(Json(app.db.run(find).await?))
}

/// Looks at the settings without asking the panel.
fn validate(d: &Device, input: &DataWayInput) -> ApiResult<()> {
    if input.driver != DRIVER.info().id {
        return Err(ApiError::invalid("invalid_driver"));
    }
    if d.host.is_empty() {
        return Err(ApiError::conflict("data_no_address"));
    }
    let user = input.username.trim();
    let password = input.password.clone().unwrap_or_default();
    let ep = panel_data::endpoint(&d.host, input.port, &input.options, user, password);
    Haul::check(&ep).map_err(|e| {
        ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "data_settings",
            e.to_string(),
        )
    })
}

pub async fn set(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    Json(input): Json<DataWayInput>,
) -> ApiResult<Json<DataWay>> {
    let key = id.clone();
    let d = app.db.run(move |c| device(c, &key)).await?;
    validate(&d, &input)?;
    let (key, vault) = (id.clone(), app.vault.clone());
    let way = app
        .db
        .run(move |c| {
            let way = set_data_way(c, &vault, &key, &input)?;
            let detail = json!({
                "id": key, "on": way.enabled, "every_hours": way.every_hours, "keep_days": way.keep_days,
            });
            audit(c, &me.username, "data.settings", &d.name, detail)?;
            Ok(way)
        })
        .await?;
    app.publish(Live::Data(id));
    Ok(Json(way))
}

/// What a trial has found.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct DataTrial {
    /// Until the panel had listed its files.
    pub latency_ms: u32,
    pub recipes: u32,
    pub logs: u32,
    /// Size of all of them, as far as the panel tells it.
    pub bytes: u64,
    /// The first recipes, to see whether the words fit.
    pub first_recipes: Vec<String>,
    pub gaps: Vec<DataGap>,
}

/// Signs in with settings that are not saved yet and lists the files. Fetches none.
pub async fn test(
    State(app): State<App>,
    _: Engineer,
    Path(id): Path<String>,
    Json(input): Json<DataWayInput>,
) -> ApiResult<Json<DataTrial>> {
    let vault = app.vault.clone();
    let (key, port) = (id.clone(), input.port);
    let user = input.username.trim().to_string();
    let find = move |c: &mut _| {
        let d = device(c, &key)?;
        // The stored password goes only where it was entered for.
        let way = data_way(c, &key)?.filter(|w| w.port == port && w.username == user);
        let secret = way.and_then(|w| w.secret_id);
        Ok((d, secret.map(|s| vault.get(c, &s)).transpose()?))
    };
    let (d, stored) = app.db.run(find).await?;
    validate(&d, &input)?;
    let password = input.password.clone().or(stored).unwrap_or_default();
    let user = input.username.trim();
    let ep = panel_data::endpoint(&d.host, input.port, &input.options, user, password);

    let lock = app.monitor.lock(&id);
    let _guard = lock.lock().await;
    let _alone = panel_data::alone_at(&app, &d.host).await;
    DRIVER.try_again(&ep).await;
    let started = Instant::now();
    let haul = panel_data::open(&ep, LIMITS).await?;
    let latency_ms = started.elapsed().as_millis() as u32;
    let files = haul.files();
    let gaps = haul.close().await;
    let is_recipe = |path: &str| input.is_recipe(path);
    let (recipes, logs): (Vec<_>, Vec<_>) =
        (files.iter()).partition(|f| kind_of(is_recipe, f) == DataKind::Recipe);
    Ok(Json(DataTrial {
        latency_ms,
        recipes: recipes.len() as u32,
        logs: logs.len() as u32,
        bytes: files.iter().filter_map(|f| f.size).sum(),
        first_recipes: recipes.iter().take(5).map(|f| f.path.clone()).collect(),
        gaps: grouped(left_out(gaps)),
    }))
}

pub async fn fetch(
    State(app): State<App>,
    Operator(me): Operator,
    Path(id): Path<String>,
) -> ApiResult<Json<Job>> {
    let job = panel_data::start(&app, &id, Reason::Manual, &me.username).await?;
    app.db
        .run(move |c| {
            let name = device(c, &id)?.name;
            audit(c, &me.username, "data.fetch", &name, json!({}))
        })
        .await?;
    Ok(Json(job))
}

#[derive(Deserialize)]
pub struct FilesQuery {
    kind: Option<DataKind>,
    #[serde(default)]
    offset: u32,
    limit: Option<u32>,
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct DataFilePage {
    pub files: Vec<DataFile>,
    /// Of all pages.
    pub total: u32,
}

pub async fn files(
    State(app): State<App>,
    _: Viewer,
    Path(id): Path<String>,
    Query(q): Query<FilesQuery>,
) -> ApiResult<Json<DataFilePage>> {
    let limit = q.limit.unwrap_or(50).clamp(1, PAGE);
    let find = move |c: &mut _| {
        device(c, &id)?;
        data_files(c, &id, q.kind, q.offset, limit)
    };
    let (files, total) = app.db.run(find).await?;
    Ok(Json(DataFilePage { files, total }))
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct DataFileDetail {
    pub file: DataFile,
    /// The newest first.
    pub contents: Vec<DataContent>,
}

pub async fn file(
    State(app): State<App>,
    _: Viewer,
    Path(id): Path<String>,
) -> ApiResult<Json<DataFileDetail>> {
    let find = move |c: &mut _| {
        Ok(DataFileDetail {
            file: data_file(c, &id)?,
            contents: data_contents(c, &id)?,
        })
    };
    Ok(Json(app.db.run(find).await?))
}

#[derive(Deserialize)]
pub struct TextQuery {
    /// Compares with this content of the same file.
    older: Option<i64>,
    #[serde(default)]
    full: bool,
}

/// A content that is text, alone or compared with an older one.
pub async fn text(
    State(app): State<App>,
    _: Viewer,
    Path(id): Path<i64>,
    Query(q): Query<TextQuery>,
) -> ApiResult<Json<TextView>> {
    let find = move |c: &mut _| {
        let older = q.older.map(|o| data_content(c, o)).transpose()?;
        Ok((data_content(c, id)?, older))
    };
    let ((new, file), older) = app.db.run(find).await?;
    if older.as_ref().is_some_and(|(_, f)| f.id != file.id) {
        return Err(ApiError::invalid("data_other_file"));
    }
    let older = older.map(|(content, _)| content);
    let both = || std::iter::once(&new).chain(&older);
    if both().any(|d| !d.is_text) {
        return Err(ApiError::conflict("data_not_text"));
    }
    if both().any(|d| d.size > SHOWN) {
        return Err(ApiError::conflict("data_too_long"));
    }
    let archive = app.archive().await?;
    blocking(move || {
        let read = |d: &DataContent| -> StoreResult<String> {
            let bytes = archive.blobs.get(&d.sha256)?;
            Ok(otc_formats::as_text(&bytes)
                .unwrap_or_default()
                .into_owned())
        };
        let before = older.as_ref().map(read).transpose()?;
        // The name must not make a program out of it.
        let view = compare::text("data.txt", before.as_deref(), &read(&new)?, q.full);
        Ok(Json(view))
    })
    .await
}

/// The original, byte for byte.
pub async fn download(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<i64>,
) -> ApiResult<Response> {
    let find = move |c: &mut _| {
        let (content, file) = data_content(c, id)?;
        let name = device(c, &file.device_id)?.name;
        let shown = panel_data::shown(&file.path);
        let detail = json!({ "file": shown, "at": content.at, "sha256": content.sha256 });
        audit(c, &me.username, "data.download", &name, detail)?;
        Ok((content.sha256, file.path))
    };
    let (sha256, path) = app.db.run(find).await?;
    let archive = app.archive().await?;
    let stored = blocking(move || archive.blobs.verified(&sha256)).await?;
    let name = panel_data::file_name(&path);
    send(tokio::fs::File::open(stored).await?, &name).await
}
