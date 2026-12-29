use axum::{
    Json,
    body::Bytes,
    extract::{Path, Query, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use otc_core::sha256_hex;
use otc_store::{Area, area, areas, audit, create_area, delete_area, rename_area, set_area_plan};
use serde::Deserialize;
use serde_json::json;
use ts_rs::TS;

use crate::{
    App,
    auth::{Engineer, Viewer},
    error::{ApiError, ApiResult},
    live::Live,
};

pub async fn list(State(app): State<App>, _: Viewer) -> ApiResult<Json<Vec<Area>>> {
    Ok(Json(app.db.run(|c| areas(c)).await?))
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct AreaInput {
    pub parent_id: Option<String>,
    pub name: String,
}

pub async fn create(
    State(app): State<App>,
    Engineer(me): Engineer,
    Json(input): Json<AreaInput>,
) -> ApiResult<Json<Area>> {
    let a = app
        .db
        .run(move |c| {
            let a = create_area(c, input.parent_id.as_deref(), &input.name)?;
            audit(c, &me.username, "area.create", &a.name, json!({}))?;
            Ok(a)
        })
        .await?;
    app.publish(Live::Inventory);
    Ok(Json(a))
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct AreaName {
    pub name: String,
}

pub async fn rename(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    Json(input): Json<AreaName>,
) -> ApiResult<Json<Area>> {
    let a = app
        .db
        .run(move |c| {
            let old = area(c, &id)?.name;
            let a = rename_area(c, &id, &input.name)?;
            audit(
                c,
                &me.username,
                "area.rename",
                &a.name,
                json!({ "from": old }),
            )?;
            Ok(a)
        })
        .await?;
    app.publish(Live::Inventory);
    Ok(Json(a))
}

pub async fn remove(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
) -> ApiResult<StatusCode> {
    app.db
        .run(move |c| {
            let name = area(c, &id)?.name;
            delete_area(c, &id)?;
            audit(c, &me.username, "area.delete", &name, json!({}))
        })
        .await?;
    app.publish(Live::Inventory);
    Ok(StatusCode::NO_CONTENT)
}

/// Size of the drawing on the canvas. Devices are drawn at 1 unit per millimetre.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct PlanSize {
    pub width: f64,
    pub height: f64,
}

/// The type is taken from the content. SVG is refused because it can carry scripts.
fn image_type(data: &[u8]) -> Option<&'static str> {
    match data {
        [0x89, b'P', b'N', b'G', ..] => Some("image/png"),
        [0xFF, 0xD8, 0xFF, ..] => Some("image/jpeg"),
        [
            b'R',
            b'I',
            b'F',
            b'F',
            _,
            _,
            _,
            _,
            b'W',
            b'E',
            b'B',
            b'P',
            ..,
        ] => Some("image/webp"),
        _ => None,
    }
}

/// Stores a drawing under its hash, so the same file is kept once.
pub async fn keep_plan(app: &App, image: &[u8]) -> std::io::Result<String> {
    let hash = sha256_hex(image);
    let dir = app.dir.join("plans");
    tokio::fs::create_dir_all(&dir).await?;
    tokio::fs::write(dir.join(&hash), image).await?;
    Ok(hash)
}

pub async fn set_plan(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    Query(size): Query<PlanSize>,
    body: Bytes,
) -> ApiResult<Json<Area>> {
    image_type(&body).ok_or_else(|| ApiError::invalid("invalid_image"))?;
    let hash = keep_plan(&app, &body).await?;
    let a = app
        .db
        .run(move |c| {
            let a = set_area_plan(c, &id, Some((&hash, size.width, size.height)))?;
            audit(
                c,
                &me.username,
                "area.plan",
                &a.name,
                json!({ "sha256": hash }),
            )?;
            Ok(a)
        })
        .await?;
    app.publish(Live::Inventory);
    Ok(Json(a))
}

pub async fn resize_plan(
    State(app): State<App>,
    _: Engineer,
    Path(id): Path<String>,
    Json(size): Json<PlanSize>,
) -> ApiResult<Json<Area>> {
    let a = app
        .db
        .run(move |c| match area(c, &id)?.plan_image {
            Some(hash) => set_area_plan(c, &id, Some((&hash, size.width, size.height))),
            None => Err(otc_store::StoreError::NotFound("plan")),
        })
        .await?;
    app.publish(Live::Inventory);
    Ok(Json(a))
}

pub async fn remove_plan(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
) -> ApiResult<Json<Area>> {
    let a = app
        .db
        .run(move |c| {
            let a = set_area_plan(c, &id, None)?;
            audit(c, &me.username, "area.plan_remove", &a.name, json!({}))?;
            Ok(a)
        })
        .await?;
    app.publish(Live::Inventory);
    Ok(Json(a))
}

pub async fn plan(
    State(app): State<App>,
    _: Viewer,
    Path(hash): Path<String>,
) -> ApiResult<Response> {
    // Only a plain hash may become a file name.
    if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(ApiError::not_found("plan"));
    }
    let data = tokio::fs::read(app.dir.join("plans").join(&hash))
        .await
        .map_err(|_| ApiError::not_found("plan"))?;
    let kind = image_type(&data).ok_or_else(|| ApiError::not_found("plan"))?;
    Ok((
        [
            (header::CONTENT_TYPE, kind),
            (
                header::CACHE_CONTROL,
                "private, max-age=31536000, immutable",
            ),
        ],
        data,
    )
        .into_response())
}
