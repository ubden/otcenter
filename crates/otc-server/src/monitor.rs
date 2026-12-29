//! Asks every device for its health at its own pace.

use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use otc_core::{
    Condition, Contact, Diagnostic, DriverError, DriverResult, HealthReport, Identity, RunMode,
    Severity,
};
use otc_store::{
    Device, DeviceStatus, device, devices, now_ms, prune_samples, save_status, status,
};
use serde_json::{Value, json};
use tokio::sync::{Mutex as AsyncMutex, Semaphore};

use crate::{App, error::ApiResult, live::Live, load};

/// How many devices are contacted at the same time.
const PARALLEL: usize = 32;
const KEEP_SAMPLES_MS: i64 = 30 * 24 * 3600 * 1000;
const IDENTITY_AGE_MS: i64 = 3600 * 1000;

#[derive(Default)]
pub struct Monitor {
    /// One conversation per device at a time: many PLCs have few connections to give.
    locks: Mutex<HashMap<String, Arc<AsyncMutex<()>>>>,
    due: Mutex<HashMap<String, Instant>>,
    /// Devices that cannot be asked because an MQTT broker or the like is down, with its
    /// address.
    cut_off: Mutex<HashMap<String, String>>,
}

impl Monitor {
    /// Remembers whether the way to a device is down. Tells when a way fails for its first
    /// device or works again for its last one: one alarm for the way, not one per device.
    fn way(&self, device_id: &str, down: Option<String>) -> Option<(bool, String)> {
        let mut cut_off = self.cut_off.lock().unwrap();
        let before = match &down {
            Some(way) => cut_off.insert(device_id.into(), way.clone()),
            None => cut_off.remove(device_id),
        };
        let users = |way: &String| cut_off.values().filter(|w| *w == way).count();
        match (down, before) {
            (Some(way), before) if before.as_ref() != Some(&way) && users(&way) == 1 => {
                Some((true, way))
            }
            (None, Some(way)) if users(&way) == 0 => Some((false, way)),
            _ => None,
        }
    }

    /// A removed device keeps no alarm alive.
    pub fn forget(&self, device_id: &str) {
        self.due.lock().unwrap().remove(device_id);
        self.locks.lock().unwrap().remove(device_id);
        self.cut_off.lock().unwrap().remove(device_id);
    }

    pub fn lock(&self, device_id: &str) -> Arc<AsyncMutex<()>> {
        self.locks
            .lock()
            .unwrap()
            .entry(device_id.into())
            .or_default()
            .clone()
    }

    /// Checks the device at the next opportunity, for example after it was edited.
    pub fn soon(&self, device_id: &str) {
        self.due.lock().unwrap().remove(device_id);
    }
}

pub async fn run(app: App) {
    let slots = Arc::new(Semaphore::new(PARALLEL));
    let busy = Arc::new(Mutex::new(HashSet::<String>::new()));
    let mut tick = tokio::time::interval(Duration::from_secs(1));
    let mut cleaned = Instant::now();
    loop {
        tick.tick().await;
        let list = match app.db.run(|c| devices(c)).await {
            Ok(list) => list,
            Err(e) => {
                tracing::error!("cannot read the device list: {e}");
                continue;
            }
        };
        let now = Instant::now();
        for d in list
            .into_iter()
            .filter(|d| d.driver.is_some() && !d.host.is_empty())
        {
            {
                let mut due = app.monitor.due.lock().unwrap();
                if due.get(&d.id).is_some_and(|t| *t > now)
                    || !busy.lock().unwrap().insert(d.id.clone())
                {
                    continue;
                }
                due.insert(
                    d.id.clone(),
                    now + Duration::from_secs(d.poll_seconds.into()),
                );
            }
            let (app, busy, slots) = (app.clone(), busy.clone(), slots.clone());
            tokio::spawn(async move {
                let _slot = slots.acquire_owned().await;
                if let Err(e) = check(&app, &d.id).await {
                    tracing::warn!("check of {} failed: {} {}", d.name, e.code, e.detail);
                }
                busy.lock().unwrap().remove(&d.id);
            });
        }
        if cleaned.elapsed() > Duration::from_secs(3600) {
            cleaned = now;
            let _ = app
                .db
                .run(|c| prune_samples(c, now_ms() - KEEP_SAMPLES_MS))
                .await;
        }
    }
}

struct Outcome {
    health: DriverResult<HealthReport>,
    identity: Option<Identity>,
    latency_ms: u32,
}

/// Contacts the device once and stores what it said.
pub async fn check(app: &App, id: &str) -> ApiResult<DeviceStatus> {
    let lock = app.monitor.lock(id);
    let _guard = lock.lock().await;
    let key = id.to_string();
    let (d, before): (Device, Option<DeviceStatus>) = app
        .db
        .run(move |c| Ok((device(c, &key)?, status(c, &key)?)))
        .await?;
    let (driver, ep) = app.endpoint(&d).await?;

    let mut started = Instant::now();
    let mut health = driver.health(&ep).await;
    if health.as_ref().is_err_and(DriverError::is_transient) {
        // One lost packet is not an outage.
        tokio::time::sleep(Duration::from_millis(500)).await;
        started = Instant::now();
        health = driver.health(&ep).await;
    }
    let latency_ms = started.elapsed().as_millis().min(u32::MAX as u128) as u32;
    let fresh = before.as_ref().is_some_and(|b| {
        b.identity.is_some()
            && b.condition != Condition::Offline
            && now_ms() / IDENTITY_AGE_MS == b.checked_at / IDENTITY_AGE_MS
    });
    let heard = |h: &HealthReport| h.contact == Contact::Device;
    let identity = if health.as_ref().is_ok_and(heard) && !fresh {
        driver.identify(&ep).await.ok()
    } else {
        None
    };

    let answers = health.as_ref().is_ok_and(heard);
    let is_new = identity.is_some();
    let known = before.as_ref().and_then(|b| b.identity.as_ref());
    let serial = known.and_then(|i| i.serial.clone());

    let lost = health
        .as_ref()
        .ok()
        .filter(|h| h.contact == Contact::WayLost);
    let findings: Vec<_> = lost
        .iter()
        .flat_map(|h| &h.diagnostics)
        .map(finding)
        .collect();
    let port = ep.port.unwrap_or(driver.info().default_port);
    let way = lost.map(|_| format!("{}:{port}", d.host));
    let way = app.monitor.way(&d.id, way);

    let (next, events) = merge(
        &d.id,
        before.as_ref(),
        Outcome {
            health,
            identity,
            latency_ms,
        },
        now_ms(),
    );
    let stored = next.clone();
    app.db.run(move |c| save_status(c, &stored)).await?;
    app.publish(Live::Status(next.clone()));
    for (kind, severity, data) in events {
        app.event(Some(d.id.clone()), kind, severity, data).await?;
    }
    if answers && let Err(e) = load::seen(app, &d, &ep, serial, is_new).await {
        tracing::warn!("cannot note what {} runs: {} {}", d.name, e.code, e.detail);
    }
    if let Some((down, way)) = way {
        let (kind, severity) = match down {
            true => ("way.lost", Severity::Fault),
            false => ("way.back", Severity::Info),
        };
        let data = json!({ "way": way, "findings": findings });
        app.event(None, kind, severity, data).await?;
    }
    Ok(next)
}

type Change = (&'static str, Severity, Value);

fn finding(d: &Diagnostic) -> Value {
    json!({ "code": d.code, "text": d.text })
}

/// Combines the previous state with a new answer and names what changed.
fn merge(
    id: &str,
    before: Option<&DeviceStatus>,
    out: Outcome,
    now: i64,
) -> (DeviceStatus, Vec<Change>) {
    let mut next = DeviceStatus {
        device_id: id.into(),
        condition: Condition::Unknown,
        mode: RunMode::Unknown,
        latency_ms: None,
        error_kind: None,
        error_text: None,
        identity: out
            .identity
            .or_else(|| before.and_then(|b| b.identity.clone())),
        diagnostics: vec![],
        metrics: vec![],
        checked_at: now,
        last_seen: before.and_then(|b| b.last_seen),
        since: now,
    };
    let heard = !matches!(&out.health, Ok(h) if h.contact != Contact::Device);
    match out.health {
        Ok(h) if !heard => {
            next.diagnostics = h.diagnostics;
            next.metrics = h.metrics;
            // It was gone before, and nothing says that it came back.
            if let Some(b) = before.filter(|b| b.condition == Condition::Offline) {
                next.condition = Condition::Offline;
                next.error_kind = b.error_kind;
                next.error_text = b.error_text.clone();
            }
        }
        Ok(h) => {
            next.condition = h.condition;
            next.mode = h.mode;
            next.diagnostics = h.diagnostics;
            next.metrics = h.metrics;
            next.latency_ms = Some(out.latency_ms);
            next.last_seen = Some(now);
        }
        Err(e) => {
            // A device that answers "protected" is there; only silence means offline.
            if e.is_transient() {
                next.condition = Condition::Offline;
            } else {
                next.last_seen = Some(now);
            }
            next.error_kind = Some(e.kind());
            next.error_text = Some(e.to_string());
        }
    }
    let Some(before) = before else {
        return (next, vec![]);
    };
    let mut events = vec![];
    if before.condition == next.condition {
        next.since = before.since;
    } else {
        let codes: Vec<_> = next.diagnostics.iter().map(finding).collect();
        match (before.condition, next.condition) {
            (_, Condition::Offline) => events.push((
                "device.offline",
                Severity::Fault,
                json!({ "error": next.error_kind }),
            )),
            (Condition::Offline, _) => {
                events.push((
                    "device.online",
                    Severity::Info,
                    json!({ "after_ms": now - before.since }),
                ));
                if next.condition == Condition::Fault {
                    events.push((
                        "device.fault",
                        Severity::Fault,
                        json!({ "findings": codes }),
                    ));
                }
            }
            (_, Condition::Fault) => events.push((
                "device.fault",
                Severity::Fault,
                json!({ "findings": codes }),
            )),
            (Condition::Fault, _) if heard => events.push((
                "device.recovered",
                Severity::Info,
                json!({ "after_ms": now - before.since }),
            )),
            _ => {}
        }
    }
    if before.mode != next.mode && before.mode != RunMode::Unknown && next.mode != RunMode::Unknown
    {
        let severity = match next.mode {
            RunMode::Stop | RunMode::Program | RunMode::Pause => Severity::Warning,
            _ => Severity::Info,
        };
        events.push((
            "device.mode",
            severity,
            json!({ "from": before.mode, "to": next.mode }),
        ));
    }
    if let (Some(old), Some(new)) = (&before.identity, &next.identity) {
        let fields = [
            ("order_code", &old.order_code, &new.order_code),
            ("serial", &old.serial, &new.serial),
            ("firmware", &old.firmware, &new.firmware),
        ];
        for (field, a, b) in fields {
            if let (Some(a), Some(b)) = (a, b)
                && a != b
            {
                events.push((
                    "device.identity",
                    Severity::Warning,
                    json!({ "field": field, "from": a, "to": b }),
                ));
            }
        }
    }
    (next, events)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outcome(health: DriverResult<HealthReport>) -> Outcome {
        Outcome {
            health,
            identity: None,
            latency_ms: 3,
        }
    }

    fn running() -> HealthReport {
        HealthReport::assess(RunMode::Run, vec![], vec![])
    }

    fn kinds(events: &[Change]) -> Vec<&str> {
        events.iter().map(|e| e.0).collect()
    }

    #[test]
    fn transitions_become_events_once() {
        let (a, e) = merge("d", None, outcome(Ok(running())), 1000);
        assert!(e.is_empty());
        let (b, e) = merge("d", Some(&a), outcome(Err(DriverError::Timeout)), 2000);
        assert_eq!(
            (b.condition, b.since, b.last_seen),
            (Condition::Offline, 2000, Some(1000))
        );
        assert_eq!(kinds(&e), ["device.offline"]);
        let (c, e) = merge("d", Some(&b), outcome(Err(DriverError::Timeout)), 3000);
        assert_eq!((c.since, e.len()), (2000, 0));
        let stopped = HealthReport::assess(RunMode::Stop, vec![], vec![]);
        let (d, e) = merge("d", Some(&c), outcome(Ok(stopped)), 4000);
        assert_eq!(kinds(&e), ["device.online"]);
        assert_eq!(e[0].2["after_ms"], 2000);
        let (_, e) = merge("d", Some(&d), outcome(Ok(running())), 5000);
        assert_eq!(kinds(&e), ["device.mode"]);
    }

    #[test]
    fn a_device_that_was_not_heard_is_not_seen() {
        let lost = || {
            Ok(HealthReport::way_lost(Diagnostic {
                severity: Severity::Info,
                code: "mqtt.broker".into(),
                text: otc_core::Text::new("sunucu yok", "no broker"),
            }))
        };
        let (well, _) = merge("d", None, outcome(Ok(running())), 1000);
        let (s, e) = merge("d", Some(&well), outcome(lost()), 2000);
        assert_eq!((s.condition, s.last_seen), (Condition::Unknown, Some(1000)));
        assert_eq!((s.latency_ms, s.diagnostics.len(), e.len()), (None, 1, 0));

        let (gone, _) = merge("d", Some(&well), outcome(Err(DriverError::Timeout)), 2000);
        let (s, e) = merge("d", Some(&gone), outcome(lost()), 3000);
        assert_eq!((s.condition, s.since), (Condition::Offline, 2000));
        assert_eq!((s.last_seen, s.error_kind), (Some(1000), gone.error_kind));
        assert!(e.is_empty(), "a lost broker does not bring a device back");

        let ill = HealthReport {
            condition: Condition::Fault,
            ..running()
        };
        let (ill, _) = merge("d", None, outcome(Ok(ill)), 1000);
        let (_, e) = merge("d", Some(&ill), outcome(lost()), 2000);
        assert!(e.is_empty(), "nobody knows whether the fault is over");
    }

    #[test]
    fn a_lost_way_is_told_once_for_all_its_devices() {
        let m = Monitor::default();
        let way = || Some("10.0.0.9:1883".to_string());
        assert_eq!(m.way("a", way()), Some((true, way().unwrap())));
        assert_eq!(m.way("a", way()), None);
        assert_eq!(m.way("b", way()), None);
        assert_eq!(m.way("c", None), None);
        assert_eq!(m.way("a", None), None);
        assert_eq!(m.way("b", None), Some((false, way().unwrap())));
        m.way("a", way());
        m.forget("a");
        assert_eq!(m.way("b", way()), Some((true, way().unwrap())));
    }

    #[test]
    fn a_protected_device_is_not_offline() {
        let (s, _) = merge(
            "d",
            None,
            outcome(Err(DriverError::Protected("level 3".into()))),
            1000,
        );
        assert_eq!((s.condition, s.last_seen), (Condition::Unknown, Some(1000)));
    }

    #[test]
    fn a_replaced_device_is_noticed() {
        let id = |serial: &str| {
            Some(Identity {
                serial: Some(serial.into()),
                ..Identity::default()
            })
        };
        let (a, _) = merge(
            "d",
            None,
            Outcome {
                identity: id("1"),
                ..outcome(Ok(running()))
            },
            1,
        );
        let (b, e) = merge("d", Some(&a), outcome(Ok(running())), 2);
        assert_eq!((b.identity.clone(), e.len()), (a.identity.clone(), 0));
        let (_, e) = merge(
            "d",
            Some(&b),
            Outcome {
                identity: id("2"),
                ..outcome(Ok(running()))
            },
            3,
        );
        assert_eq!(kinds(&e), ["device.identity"]);
    }
}
