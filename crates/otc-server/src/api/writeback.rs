//! Writing a stored program back into its device. The rules are in [`crate::writeback`].

use axum::{
    Json,
    extract::{Path, State},
};
use otc_store::Job;

use crate::{
    App,
    auth::Engineer,
    error::ApiResult,
    writeback::{self, WriteBackInput, WriteBackLook},
};

/// What would be written, and every reason against it. Changes nothing.
pub async fn look(
    State(app): State<App>,
    _: Engineer,
    Path(id): Path<String>,
) -> ApiResult<Json<WriteBackLook>> {
    writeback::look(&app, &id).await.map(Json)
}

pub async fn start(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    Json(input): Json<WriteBackInput>,
) -> ApiResult<Json<Job>> {
    writeback::start(&app, &id, input, &me.username)
        .await
        .map(Json)
}
