use std::time::Instant;

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use otc_core::{Credentials, Endpoint, HealthReport, Identity};
use otc_store::{
    Device, DeviceInput, DeviceStatus, Placement, Sample, Way, audit, create_device, delete_device,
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
    load, monitor,
    pins::{self, LiveIo},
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
    let drivers = [d.driver.as_deref(), d.program.as_ref().map(|p| &*p.driver)];
    if drivers
        .into_iter()
        .flatten()
        .any(|id| otc_drivers::by_id(id).is_none())
    {
        return Err(ApiError::invalid("invalid_driver"));
    }
    if let Some(io) = d.options.get(pins::OPTION).filter(|s| !s.trim().is_empty()) {
        pins::parse(io)?;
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
    let before = app.connections(&id).await;
    let loads = app.clone();
    let d = app
        .db
        .run(move |c| {
            load::idle(&loads, &id)?;
            let old = device(c, &id)?;
            let d = update_device(c, &id, &input)?;
            let mut detail = json!({ "id": d.id, "host": [old.host, d.host], "driver": [old.driver, d.driver], "name": [old.name, d.name] });
            let [was, is] = [&old, &d].map(|d| d.program.as_ref().map(|p| &p.driver));
            if was != is {
                detail["program"] = json!([was, is]);
            }
            audit(c, &me.username, "device.update", &d.name, detail)?;
            Ok(d)
        })
        .await?;
    app.leave(before, &d.id).await;
    app.monitor.soon(&d.id);
    app.publish(Live::Inventory);
    Ok(Json(d))
}

pub async fn remove(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
) -> ApiResult<StatusCode> {
    // What becomes of a card that is being written has to be stored somewhere.
    if app.jobs.has_card_work(&id) {
        return Err(ApiError::conflict("card_device_busy"));
    }
    let (gone, loads) = (id.clone(), app.clone());
    let before = app.connections(&id).await;
    app.db
        .run(move |c| {
            load::idle(&loads, &id)?;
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
    app.leave(before, &gone).await;
    app.monitor.forget(&gone);
    app.publish(Live::Inventory);
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DevicePassword {
    /// `null` removes the stored password, unless there is a device to take it `from`.
    pub password: Option<String>,
    /// Another device that is reached at the same address with the same account, such as
    /// the next board of a broker.
    #[serde(default)]
    pub from: Option<String>,
    /// The password belongs to the way to the program.
    #[serde(default)]
    pub program: bool,
}

/// The stored password of a device, but only for the address and the account it was entered for.
async fn stored_password(
    app: &App,
    from: String,
    way: Way,
    host: &str,
    port: Option<u16>,
    username: &str,
) -> ApiResult<Option<String>> {
    let d = app.db.run(move |c| device(c, &from)).await?;
    let (its_port, its_user, secret) = match (way, d.program) {
        (Way::Device, _) => (d.port, d.username, d.secret_id),
        (Way::Program, Some(p)) => (p.port, p.username, p.secret_id),
        (Way::Program, None) => return Ok(None),
    };
    let same = d.host.eq_ignore_ascii_case(host) && its_port == port && its_user == username;
    let Some(secret) = secret.filter(|_| same) else {
        return Ok(None);
    };
    let vault = app.vault.clone();
    Ok(Some(app.db.run(move |c| vault.get(c, &secret)).await?))
}

pub async fn set_password(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    Json(mut input): Json<DevicePassword>,
) -> ApiResult<Json<Device>> {
    let way = if input.program {
        Way::Program
    } else {
        Way::Device
    };
    if let Some(from) = input.from.take() {
        if way == Way::Program {
            return Err(ApiError::invalid("invalid_password"));
        }
        let key = id.clone();
        let d = app.db.run(move |c| device(c, &key)).await?;
        let key = from.clone();
        let lender = app.db.run(move |c| device(c, &key)).await?;
        let sealed = |d: &Device| d.options.get("tls").is_some_and(|v| v == "on");
        // What was only ever sent encrypted does not go over the wire in the open.
        let known = if sealed(&lender) && !sealed(&d) {
            None
        } else {
            stored_password(&app, from, way, &d.host, d.port, &d.username).await?
        };
        input.password = Some(known.ok_or_else(|| ApiError::conflict("password_elsewhere"))?);
    }
    let (vault, loads) = (app.vault.clone(), app.clone());
    let before = app.connections(&id).await;
    let d = app
        .db
        .run(move |c| {
            load::idle(&loads, &id)?;
            let secret = input
                .password
                .filter(|p| !p.is_empty())
                .map(|p| vault.put(c, &p))
                .transpose()?;
            if way == Way::Program && device(c, &id)?.program.is_none() {
                return Err(otc_store::StoreError::Invalid("program"));
            }
            set_device_secret(c, &id, way, secret.as_deref())?;
            let d = device(c, &id)?;
            let stored = match way {
                Way::Device => d.has_password,
                Way::Program => d.program.as_ref().is_some_and(|p| p.has_password),
            };
            audit(
                c,
                &me.username,
                "device.password",
                &d.name,
                json!({ "id": id, "stored": stored }),
            )?;
            Ok(d)
        })
        .await?;
    app.leave(before, &d.id).await;
    app.monitor.soon(&d.id);
    app.publish(Live::Inventory);
    Ok(Json(d))
}

pub async fn check(
    State(app): State<App>,
    _: Operator,
    Path(id): Path<String>,
) -> ApiResult<Json<DeviceStatus>> {
    let d = app.db.run(move |c| device(c, &id)).await?;
    for (driver, ep) in app.connections(&d.id).await {
        driver.try_again(&ep).await;
    }
    monitor::check(&app, &d.id).await.map(Json)
}

/// What the terminals show right now.
pub async fn io(
    State(app): State<App>,
    _: Viewer,
    Path(id): Path<String>,
) -> ApiResult<Json<LiveIo>> {
    pins::read(&app, &id).await.map(Json)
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

/// Where to connect, before anything is saved.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct Address {
    pub host: String,
    pub port: Option<u16>,
    #[serde(default)]
    pub options: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    pub username: String,
    /// Empty if the stored password of `device_id` is meant.
    #[serde(default)]
    pub password: String,
    #[serde(default)]
    pub device_id: Option<String>,
    /// The way to the program of that device is meant.
    #[serde(default)]
    pub program: bool,
}

pub async fn endpoint(app: &App, mut a: Address) -> ApiResult<Endpoint> {
    let host = a.host.trim();
    if host.is_empty() {
        return Err(ApiError::invalid("invalid_host"));
    }
    if a.password.is_empty()
        && let Some(id) = a.device_id
    {
        let way = if a.program { Way::Program } else { Way::Device };
        let known = stored_password(app, id, way, host, a.port, &a.username).await?;
        a.password = known.unwrap_or_default();
    }
    let mut ep = Endpoint::new(host);
    ep.port = a.port;
    ep.options = a.options;
    if !a.username.is_empty() || !a.password.is_empty() {
        ep.credentials = Some(Credentials {
            username: a.username,
            password: a.password,
        });
    }
    Ok(ep)
}

/// Connection data to try before saving a device.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct ConnectionTest {
    pub driver: String,
    #[serde(flatten)]
    pub address: Address,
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
    let ep = endpoint(&app, t.address).await?;
    let lock = app.monitor.lock(&format!("test:{}", ep.host));
    let _guard = lock.lock().await;
    driver.try_again(&ep).await;
    let started = Instant::now();
    let health = driver.health(&ep).await?;
    let latency_ms = started.elapsed().as_millis() as u32;
    Ok(Json(ConnectionResult {
        latency_ms,
        health,
        identity: driver.identify(&ep).await.ok(),
    }))
}
