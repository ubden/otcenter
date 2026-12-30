//! New versions: what is known about them, the settings, and the orders of people.

use axum::{Json, extract::State};
use serde::Deserialize;
use ts_rs::TS;

use crate::{
    App,
    auth::{Admin, Engineer},
    error::ApiResult,
    update::{self, Update, UpdateSettings},
};

pub async fn look(State(app): State<App>, _: Engineer) -> ApiResult<Json<Update>> {
    update::look(&app).await.map(Json)
}

pub async fn set(
    State(app): State<App>,
    Admin(me): Admin,
    Json(settings): Json<UpdateSettings>,
) -> ApiResult<Json<Update>> {
    update::set(&app, settings, &me.username).await?;
    update::look(&app).await.map(Json)
}

/// Answers at once; the end is told over the live connection.
pub async fn check(State(app): State<App>, Engineer(me): Engineer) -> ApiResult<Json<Update>> {
    update::check(&app, Some(&me.username)).await?;
    update::look(&app).await.map(Json)
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct UpdateOrder {
    /// The one that the person has seen. Meanwhile there may be another one.
    pub version: String,
}

/// Answers at once, like [`check`].
pub async fn install(
    State(app): State<App>,
    Admin(me): Admin,
    Json(order): Json<UpdateOrder>,
) -> ApiResult<Json<Update>> {
    update::install(&app, &order.version, Some(&me.username), None).await?;
    update::look(&app).await.map(Json)
}

pub async fn stop(State(app): State<App>, Admin(me): Admin) -> ApiResult<Json<Update>> {
    update::stop(&app, &me.username).await?;
    update::look(&app).await.map(Json)
}
