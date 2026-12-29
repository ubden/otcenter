//! Asks every device for its health at its own pace.

use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use otc_core::{Condition, DriverError, DriverResult, HealthReport, Identity, RunMode, Severity};
use otc_store::{
    Device, DeviceStatus, device, devices, now_ms, prune_samples, save_status, status,
};
use serde_json::{Value, json};
use tokio::sync::{Mutex as AsyncMutex, Semaphore};

use crate::{App, error::ApiResult, live::Live};

/// How many devices are contacted at the same time.
const PARALLEL: usize = 32;
const KEEP_SAMPLES_MS: i64 = 30 * 24 * 3600 * 1000;
const IDENTITY_AGE_MS: i64 = 3600 * 1000;

#[derive(Default)]
pub struct Monitor {
    /// One conversation per device at a time: many PLCs have few connections to give.
    locks: Mutex<HashMap<String, Arc<AsyncMutex<()>>>>,
    due: Mutex<HashMap<String, Instant>>,
}

impl Monitor {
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
    let identity = if health.is_ok() && !fresh {
        driver.identify(&ep).await.ok()
    } else {
        None
    };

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
    Ok(next)
}

type Change = (&'static str, Severity, Value);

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
    match out.health {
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
        let codes: Vec<_> = next
            .diagnostics
            .iter()
            .map(|d| json!({ "code": d.code, "text": d.text }))
            .collect();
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
            (Condition::Fault, _) => events.push((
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
