use std::time::Instant;

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use otc_core::{Credentials, Endpoint, HealthReport, Identity};
use otc_store::{
    Device, DeviceInput, DeviceStatus, Placement, Sample, audit, create_device, delete_device,
    device, devices, now_ms, place_devices, set_device_secret, update_device,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use crate::{
    App,
    auth::{Engineer, Operator, Viewer},
    error::{ApiError, ApiResult},
    live::Live,
    monitor,
};

pub async fn list(State(app): State<App>, _: Viewer) -> ApiResult<Json<Vec<Device>>> {
    Ok(Json(app.db.run(|c| devices(c)).await?))
}

pub async fn one(
    State(app): State<App>,
    _: Viewer,
    Path(id): Path<String>,
) -> ApiResult<Json<Device>> {
    Ok(Json(app.db.run(move |c| device(c, &id)).await?))
}

pub async fn statuses(State(app): State<App>, _: Viewer) -> ApiResult<Json<Vec<DeviceStatus>>> {
    Ok(Json(app.db.run(|c| otc_store::statuses(c)).await?))
}

fn validate(app: &App, d: &DeviceInput) -> ApiResult<()> {
    if app.library.find(&d.model_id).is_none() {
        return Err(ApiError::invalid("invalid_model"));
    }
    if d.driver
        .as_deref()
        .is_some_and(|id| otc_drivers::by_id(id).is_none())
    {
        return Err(ApiError::invalid("invalid_driver"));
    }
    Ok(())
}

pub async fn create(
    State(app): State<App>,
    Engineer(me): Engineer,
    Json(input): Json<DeviceInput>,
) -> ApiResult<Json<Device>> {
    validate(&app, &input)?;
    let d = app
        .db
        .run(move |c| {
            let d = create_device(c, &input)?;
            audit(
                c,
                &me.username,
                "device.create",
                &d.name,
                json!({ "id": d.id, "model": d.model_id, "host": d.host }),
            )?;
            Ok(d)
        })
        .await?;
    app.publish(Live::Inventory);
    Ok(Json(d))
}

pub async fn update(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    Json(input): Json<DeviceInput>,
) -> ApiResult<Json<Device>> {
    validate(&app, &input)?;
    let d = app
        .db
        .run(move |c| {
            let old = device(c, &id)?;
            let d = update_device(c, &id, &input)?;
            let detail = json!({ "id": d.id, "host": [old.host, d.host], "driver": [old.driver, d.driver], "name": [old.name, d.name] });
            audit(c, &me.username, "device.update", &d.name, detail)?;
            Ok(d)
        })
        .await?;
    app.monitor.soon(&d.id);
    app.publish(Live::Inventory);
    Ok(Json(d))
}

pub async fn remove(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
) -> ApiResult<StatusCode> {
    app.db
        .run(move |c| {
            let d = device(c, &id)?;
            delete_device(c, &id)?;
            audit(
                c,
                &me.username,
                "device.delete",
                &d.name,
                json!({ "id": id, "model": d.model_id, "host": d.host }),
            )
        })
        .await?;
    app.publish(Live::Inventory);
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DevicePassword {
    /// `null` removes the stored password.
    pub password: Option<String>,
}

pub async fn set_password(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    Json(input): Json<DevicePassword>,
) -> ApiResult<Json<Device>> {
    let vault = app.vault.clone();
    let d = app
        .db
        .run(move |c| {
            let secret = input
                .password
                .filter(|p| !p.is_empty())
                .map(|p| vault.put(c, &p))
                .transpose()?;
            set_device_secret(c, &id, secret.as_deref())?;
            let d = device(c, &id)?;
            audit(
                c,
                &me.username,
                "device.password",
                &d.name,
                json!({ "id": id, "stored": d.has_password }),
            )?;
            Ok(d)
        })
        .await?;
    app.monitor.soon(&d.id);
    app.publish(Live::Inventory);
    Ok(Json(d))
}

pub async fn check(
    State(app): State<App>,
    _: Operator,
    Path(id): Path<String>,
) -> ApiResult<Json<DeviceStatus>> {
    monitor::check(&app, &id).await.map(Json)
}

pub async fn placements(State(app): State<App>, _: Viewer) -> ApiResult<Json<Vec<Placement>>> {
    Ok(Json(app.db.run(|c| otc_store::placements(c)).await?))
}

pub async fn place(
    State(app): State<App>,
    _: Engineer,
    Json(list): Json<Vec<Placement>>,
) -> ApiResult<StatusCode> {
    app.db.run(move |c| place_devices(c, &list)).await?;
    app.publish(Live::Inventory);
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct Period {
    hours: Option<u32>,
}

pub async fn samples(
    State(app): State<App>,
    _: Viewer,
    Path(id): Path<String>,
    Query(p): Query<Period>,
) -> ApiResult<Json<Vec<Sample>>> {
    let from = now_ms() - i64::from(p.hours.unwrap_or(24).min(24 * 31)) * 3_600_000;
    Ok(Json(
        app.db
            .run(move |c| otc_store::samples(c, &id, from))
            .await?,
    ))
}

/// Connection data to try before saving a device.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct ConnectionTest {
    pub driver: String,
    pub host: String,
    pub port: Option<u16>,
    #[serde(default)]
    pub options: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct ConnectionResult {
    pub latency_ms: u32,
    pub health: HealthReport,
    pub identity: Option<Identity>,
}

pub async fn test(
    State(app): State<App>,
    _: Engineer,
    Json(t): Json<ConnectionTest>,
) -> ApiResult<Json<ConnectionResult>> {
    let driver =
        otc_drivers::by_id(&t.driver).ok_or_else(|| ApiError::invalid("invalid_driver"))?;
    if t.host.trim().is_empty() {
        return Err(ApiError::invalid("invalid_host"));
    }
    let mut ep = Endpoint::new(t.host.trim());
    ep.port = t.port;
    ep.options = t.options;
    if !t.username.is_empty() || !t.password.is_empty() {
        ep.credentials = Some(Credentials {
            username: t.username,
            password: t.password,
        });
    }
    let lock = app.monitor.lock(&format!("test:{}", ep.host));
    let _guard = lock.lock().await;
    let started = Instant::now();
    let health = driver.health(&ep).await?;
    let latency_ms = started.elapsed().as_millis() as u32;
    Ok(Json(ConnectionResult {
        latency_ms,
        health,
        identity: driver.identify(&ep).await.ok(),
    }))
}
