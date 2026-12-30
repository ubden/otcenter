//! Loading a stored program into a board. The rules are in [`crate::load`].

use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::{StatusCode, header},
    response::IntoResponse,
};
use otc_store::{Job, RunningProgram, device};
use serde::Deserialize;
use ts_rs::TS;

use super::history::attachment;
use crate::{
    App,
    auth::{Engineer, Viewer},
    error::{ApiError, ApiResult},
    load::{self, LoadInput, LoadLook, LoadTrust, Parcel},
    web::Encrypted,
};

#[derive(Deserialize)]
pub struct Chosen {
    /// Id of the version.
    version: String,
}

/// What would be loaded, and every reason against it. Changes nothing.
pub async fn look(
    State(app): State<App>,
    _: Engineer,
    Path(id): Path<String>,
    Query(chosen): Query<Chosen>,
) -> ApiResult<Json<LoadLook>> {
    load::look(&app, &id, &chosen.version).await.map(Json)
}

pub async fn start(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    Json(input): Json<LoadInput>,
) -> ApiResult<Json<Job>> {
    load::start(&app, &id, input, &me.username).await.map(Json)
}

/// Names the load that is meant, so that a window that was left open does not speak to a
/// later one.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct LoadWord {
    /// Id of the job.
    pub job: String,
}

pub async fn restart(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    Json(word): Json<LoadWord>,
) -> ApiResult<StatusCode> {
    load::restart(&app, &id, &word.job, &me.username)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn stop(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    Json(word): Json<LoadWord>,
) -> ApiResult<StatusCode> {
    load::stop(&app, &id, &word.job, &me.username)?;
    Ok(StatusCode::NO_CONTENT)
}

/// The version that the board runs, as far as it is known.
pub async fn running(
    State(app): State<App>,
    _: Viewer,
    Path(id): Path<String>,
) -> ApiResult<Json<Option<RunningProgram>>> {
    let key = id.clone();
    app.db.run(move |c| device(c, &key)).await?;
    load::running(&app, &id).await.map(Json)
}

/// What a board has to know before it takes programs from this server. Nothing of it is
/// secret.
pub async fn trust(State(app): State<App>, _: Engineer) -> ApiResult<Json<LoadTrust>> {
    load::trust(&app).await.map(Json)
}

#[derive(Deserialize)]
pub struct Clock {
    /// Address of the time server; empty stands for one on the internet.
    #[serde(default)]
    time_server: String,
}

/// The settings file for the program of this board. It holds no password.
pub async fn settings(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    Query(clock): Query<Clock>,
) -> ApiResult<impl IntoResponse> {
    let text = load::settings(&app, &id, &clock.time_server, &me.username).await?;
    let head = [
        (header::CONTENT_TYPE, "text/plain; charset=utf-8".into()),
        (header::CACHE_CONTROL, "no-store".into()),
        (header::CONTENT_DISPOSITION, attachment(load::SETTINGS_FILE)),
    ];
    Ok((head, text))
}

/// The library that a program needs before OTCenter can see and load its board.
pub async fn library(_: Engineer) -> ApiResult<impl IntoResponse> {
    let (name, zip) = load::library()?;
    let head = [
        (header::CONTENT_TYPE, "application/zip".into()),
        (header::CONTENT_DISPOSITION, attachment(&name)),
    ];
    Ok((head, zip))
}

/// The file for a board, without a sign-in: the address itself is the secret. It goes only
/// over the encrypted listener, and a wrong address is told nothing.
pub async fn file(
    State(app): State<App>,
    encrypted: Option<Extension<Encrypted>>,
    Path(token): Path<String>,
) -> ApiResult<Parcel> {
    encrypted
        .and_then(|_| app.loads.take(&token))
        .ok_or_else(|| ApiError::not_found("file"))
}
