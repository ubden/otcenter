use std::time::Instant;

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use otc_core::{Ask, Credentials, Driver, Endpoint, HealthReport, Identity};
use otc_store::{
    Device, DeviceInput, DeviceStatus, Placement, Sample, Way, audit, create_device, delete_device,
    device, devices, forget_findings, now_ms, place_devices, set_device_secret, status,
    update_device,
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
    tools,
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

async fn validate(app: &App, d: &DeviceInput) -> ApiResult<()> {
    if app.library.find(&d.model_id).is_none() {
        return Err(ApiError::invalid("invalid_model"));
    }
    // A maker's program only fetches and loads programs, it cannot tell how a device is.
    let is_known = match (d.driver.as_deref(), d.program.as_ref().map(|p| &*p.driver)) {
        (Some(id), _) if otc_drivers::by_id(id).is_none() => false,
        (_, Some(id)) => tools::driver(id).is_some(),
        _ => true,
    };
    if !is_known {
        return Err(ApiError::invalid("invalid_driver"));
    }
    if let Some(p) = d.program.as_ref().filter(|p| p.driver == tools::DRIVER_ID) {
        tools::validate(app, &p.options).await?;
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
    validate(&app, &input).await?;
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

/// By which certificate the broker or the device is known. It is renewed every few years.
const CERTIFICATE: [&str; 2] = ["tls_sha256", "tls_ca"];

/// Whether both have the same port. An empty one means the usual port of the driver, which may
/// be another one with encryption.
fn is_same_port(driver: &dyn Driver, a: &Device, b: &Device) -> bool {
    let means = |d: &Device, port, other| {
        let [port, other] = [port, other].map(|port| {
            let mut ep = Endpoint::new(&d.host);
            (ep.port, ep.options) = (port, d.options.clone());
            driver.route(&ep).address
        });
        // There is no address when the settings are wrong.
        !port.is_empty() && port == other
    };
    let is_usual = |d: &Device| means(d, d.port, None);
    (is_usual(a) && is_usual(b)) || [a, b].iter().any(|d| means(d, a.port, b.port))
}

/// The device with its port where every port belongs. Drivers without a usual one ask for it among
/// their options, and earlier forms left it there.
fn with_own_port(d: &Device) -> Device {
    let mut d = d.clone();
    let asked = d.options.remove("port").and_then(|p| p.trim().parse().ok());
    d.port = d.port.or(asked);
    d
}

/// Whether the settings still mean the same device. Switches and certificates only say how it
/// is reached.
fn is_same_source(a: &Device, b: &Device) -> bool {
    let (a, b) = (&with_own_port(a), &with_own_port(b));
    let host = |d: &Device| d.host.trim().to_lowercase();
    if a.driver != b.driver || host(a) != host(b) {
        return false;
    }
    let driver = a.driver.as_deref().and_then(otc_drivers::by_id);
    if a.port != b.port && !driver.as_ref().is_some_and(|d| is_same_port(&**d, a, b)) {
        return false;
    }
    let specs = driver.map(|d| d.info().options).unwrap_or_default();
    let mut keys = a.options.keys().chain(b.options.keys());
    keys.all(|key| {
        let spec = specs.iter().find(|o| o.key == *key);
        // The form also stores what was not typed.
        let value = |d: &Device| match d.options.get(key).map(|v| v.trim()) {
            None | Some("") => spec.map(|o| o.default.clone()).unwrap_or_default(),
            Some(v) => v.to_string(),
        };
        let is_switch = spec.is_some_and(|o| o.ask == Ask::Switch);
        let is_way = is_switch || CERTIFICATE.contains(&key.as_str());
        key == pins::OPTION || is_way || value(a) == value(b)
    })
}

pub async fn update(
    State(app): State<App>,
    Engineer(me): Engineer,
    Path(id): Path<String>,
    Json(input): Json<DeviceInput>,
) -> ApiResult<Json<Device>> {
    validate(&app, &input).await?;
    let before = app.connections(&id).await;
    let live = app.clone();
    let d = app
        .db
        .run(move |c| {
            load::idle(&live, &id)?;
            let c = c.transaction()?;
            let old = device(&c, &id)?;
            let d = update_device(&c, &id, &input)?;
            let mut detail = json!({ "id": d.id, "host": [old.host, d.host], "driver": [old.driver, d.driver], "name": [old.name, d.name] });
            let [was, is] = [&old, &d].map(|d| d.program.as_ref().map(|p| &p.driver));
            if was != is {
                detail["program"] = json!([was, is]);
            }
            audit(&c, &me.username, "device.update", &d.name, detail)?;
            let is_new = !is_same_source(&old, &d);
            if is_new {
                forget_findings(&c, &id)?;
            }
            let events = monitor::settle(&c)?;
            let state = status(&c, &id)?.filter(|_| is_new);
            c.commit()?;
            live.publish(Live::Inventory);
            state.into_iter().for_each(|s| live.publish(Live::Status(s)));
            events.into_iter().for_each(|e| live.publish(Live::Event(e)));
            Ok(d)
        })
        .await?;
    app.leave(before, &d.id).await;
    app.monitor.soon(&d.id);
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
    let (gone, live) = (id.clone(), app.clone());
    let before = app.connections(&id).await;
    app.db
        .run(move |c| {
            load::idle(&live, &id)?;
            let c = c.transaction()?;
            let d = device(&c, &id)?;
            delete_device(&c, &id)?;
            audit(
                &c,
                &me.username,
                "device.delete",
                &d.name,
                json!({ "id": id, "model": d.model_id, "host": d.host }),
            )?;
            let events = monitor::settle(&c)?;
            c.commit()?;
            live.publish(Live::Inventory);
            events
                .into_iter()
                .for_each(|e| live.publish(Live::Event(e)));
            Ok(())
        })
        .await?;
    app.leave(before, &gone).await;
    app.monitor.forget(&gone);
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

/// Whether somebody only typed the usual port into the empty field.
fn is_usual_port(d: &Device, port: Option<u16>) -> bool {
    let driver = d.driver.as_deref().and_then(otc_drivers::by_id);
    let typed = Device { port, ..d.clone() };
    port.is_some() && driver.is_some_and(|driver| is_same_port(&*driver, d, &typed))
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
    let (its_port, its_user, secret) = match (way, &d.program) {
        (Way::Device, _) => (d.port, &d.username, &d.secret_id),
        (Way::Program, Some(p)) => (p.port, &p.username, &p.secret_id),
        (Way::Program, None) => return Ok(None),
    };
    let same_port = its_port == port || (way == Way::Device && is_usual_port(&d, port));
    let same = d.host.eq_ignore_ascii_case(host) && same_port && its_user == username;
    let Some(secret) = secret.clone().filter(|_| same) else {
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
    let (vault, live) = (app.vault.clone(), app.clone());
    let before = app.connections(&id).await;
    let d = app
        .db
        .run(move |c| {
            load::idle(&live, &id)?;
            let c = c.transaction()?;
            let secret = input
                .password
                .filter(|p| !p.is_empty())
                .map(|p| vault.put(&c, &p))
                .transpose()?;
            if way == Way::Program && device(&c, &id)?.program.is_none() {
                return Err(otc_store::StoreError::Invalid("program"));
            }
            set_device_secret(&c, &id, way, secret.as_deref())?;
            let d = device(&c, &id)?;
            let stored = match way {
                Way::Device => d.has_password,
                Way::Program => d.program.as_ref().is_some_and(|p| p.has_password),
            };
            audit(
                &c,
                &me.username,
                "device.password",
                &d.name,
                json!({ "id": id, "stored": stored }),
            )?;
            // An account is part of the way.
            let events = monitor::settle(&c)?;
            c.commit()?;
            events
                .into_iter()
                .for_each(|e| live.publish(Live::Event(e)));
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
    // It goes on when the person closes the page: whoever asked, the answer is noted.
    let check = tokio::spawn(async move { monitor::check(&app, &d.id).await });
    check.await.map_err(ApiError::internal)?.map(Json)
}

/// The ways to devices that are lost now, named as in the events about them.
pub async fn lost_ways(State(app): State<App>, _: Viewer) -> ApiResult<Json<Vec<String>>> {
    Ok(Json(app.db.run(|c| monitor::lost(c)).await?))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_usual_port_may_be_typed_or_left_empty() {
        let broker = |port: Option<u16>, tls: &str| -> Device {
            serde_json::from_value(json!({
                "id": "d", "area_id": "a", "model_id": "m", "name": "Su", "asset_tag": "",
                "note": "", "driver": "zigbee-device", "host": "10.0.0.9", "port": port,
                "options": { "device": "0x01", "tls": tls }, "username": "", "has_password": true,
                "poll_seconds": 60, "program": null, "created_at": 0, "updated_at": 0
            }))
            .unwrap()
        };
        assert!(is_usual_port(&broker(None, "off"), Some(1883)));
        assert!(is_usual_port(&broker(None, "on"), Some(8883)));
        // The password was not entered for these.
        assert!(!is_usual_port(&broker(None, "off"), Some(8883)));
        assert!(!is_usual_port(&broker(Some(1884), "off"), Some(1883)));
        assert!(!is_usual_port(&broker(Some(1883), "off"), None));
    }

    #[test]
    fn only_what_means_another_device_makes_old_findings_void() {
        let sensor = |options: serde_json::Value| -> Device {
            serde_json::from_value(json!({
                "id": "d", "area_id": "a", "model_id": "m", "name": "Su", "asset_tag": "",
                "note": "", "driver": "zigbee-device", "host": "10.0.0.9", "port": null,
                "options": options, "username": "", "has_password": false, "poll_seconds": 60,
                "program": null, "created_at": 0, "updated_at": 0
            }))
            .unwrap()
        };
        let old = sensor(json!({ "device": "0x01" }));
        for (options, same) in [
            // Stored by the form, although nobody typed it.
            (
                json!({ "device": "0x01", "base_topic": "zigbee2mqtt" }),
                true,
            ),
            (json!({ "device": "0x01", "tls": "on", "io": "" }), true),
            // The certificate of the broker was renewed.
            (
                json!({ "device": "0x01", "tls_sha256": "ab".repeat(32) }),
                true,
            ),
            (json!({ "device": "0x02" }), false),
            (json!({ "device": "0x01", "base_topic": "depo" }), false),
        ] {
            let new = sensor(options.clone());
            assert_eq!(is_same_source(&old, &new), same, "{options}");
            assert_eq!(is_same_source(&new, &old), same, "{options}");
        }
        let moved = Device {
            host: "10.0.0.8".into(),
            ..old.clone()
        };
        assert!(!is_same_source(&old, &moved));
    }

    #[test]
    fn a_port_among_the_options_is_the_port() {
        let plc = |port: Option<u16>, options: serde_json::Value| -> Device {
            serde_json::from_value(json!({
                "id": "d", "area_id": "a", "model_id": "m", "name": "x", "asset_tag": "",
                "note": "", "driver": "slmp", "host": "q", "port": port, "options": options,
                "username": "", "has_password": false, "poll_seconds": 60, "program": null,
                "created_at": 0, "updated_at": 0
            }))
            .unwrap()
        };
        let old = plc(None, json!({ "port": " 5007" }));
        assert!(is_same_source(&old, &plc(Some(5007), json!({}))));
        assert!(!is_same_source(&old, &plc(Some(5008), json!({}))));
        assert!(!is_same_source(&old, &plc(None, json!({ "port": "5008" }))));
        // The driver takes the port of the device before the one among the options.
        let both = plc(Some(5007), json!({ "port": "4096" }));
        assert!(is_same_source(&old, &both));
    }

    /// Correcting the form must not end an alarm without a word.
    #[test]
    fn the_same_address_in_other_letters_is_the_same_device() {
        let at = |driver: &str, host: &str, port: Option<u16>, tls: &str| -> Device {
            serde_json::from_value(json!({
                "id": "d", "area_id": "a", "model_id": "m", "name": "x", "asset_tag": "",
                "note": "", "driver": driver, "host": host, "port": port,
                "options": { "tls": tls }, "username": "", "has_password": false,
                "poll_seconds": 60, "program": null, "created_at": 0, "updated_at": 0
            }))
            .unwrap()
        };
        let plain = |port| at("zigbee2mqtt", "Broker.local", port, "off");
        let sealed = |port| at("zigbee2mqtt", "Broker.local", port, "on");
        for (a, b, same) in [
            (
                at("s7", "PLC-1", None, ""),
                at("s7", " plc-1 ", Some(102), ""),
                true,
            ),
            (
                at("s7", "plc-1", None, ""),
                at("s7", "plc-1", Some(1102), ""),
                false,
            ),
            (plain(None), plain(Some(1883)), true),
            (sealed(None), sealed(Some(8883)), true),
            (plain(Some(1883)), sealed(Some(8883)), true),
            (plain(None), sealed(Some(1883)), true),
            (plain(Some(1884)), sealed(Some(1884)), true),
            (plain(None), plain(Some(8883)), false),
            // Here somebody has to give the port, so there is no usual one.
            (
                at("slmp", "q", None, ""),
                at("slmp", "q", Some(5007), ""),
                false,
            ),
        ] {
            assert_eq!(is_same_source(&a, &b), same, "{:?} {:?}", a.port, b.port);
            assert_eq!(is_same_source(&b, &a), same, "{:?} {:?}", b.port, a.port);
        }
    }
}
