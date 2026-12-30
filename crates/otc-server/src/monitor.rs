//! Asks every device for its health at its own pace.

mod ways;

use std::{
    collections::{HashMap, HashSet},
    panic::AssertUnwindSafe,
    sync::{Arc, Mutex, PoisonError},
    time::{Duration, Instant},
};

use futures_util::FutureExt;
use otc_core::{
    Condition, Contact, Diagnostic, DriverError, DriverResult, HealthReport, Identity, LAST_HEARD,
    RunMode, Severity, Transport,
};
use otc_store::{
    Connection, Device, DeviceStatus, Event, Standing, StoreResult, Told, TransactionBehavior,
    add_event, device, devices, now_ms, prune_samples, save_status, status,
};
use serde_json::{Value, json};
use tokio::{
    sync::{Mutex as AsyncMutex, Semaphore},
    time::timeout_at,
};

use crate::{
    App,
    error::{ApiError, ApiResult},
    live::Live,
    load,
};
pub use ways::lost;
use ways::{News, Seen};

/// How many devices are contacted at the same time.
const PARALLEL: usize = 32;
const KEEP_SAMPLES_MS: i64 = 30 * 24 * 3600 * 1000;
const IDENTITY_AGE_MS: i64 = 3600 * 1000;
/// How often a check begins anew because the settings were changed meanwhile.
const TRIES: usize = 3;
/// For a driver that would wait for ever. A slow Raspberry Pi whose kept connection has just
/// broken may rightly need two and a half minutes. Only a Node-RED or a CPU that sends every
/// one of its answers drop by drop could need more.
const LONGEST: Duration = Duration::from_secs(180);

#[derive(Default)]
pub struct Monitor {
    /// One conversation per device at a time: many PLCs have few connections to give.
    locks: Mutex<HashMap<String, Arc<AsyncMutex<()>>>>,
    due: Mutex<HashMap<String, Instant>>,
}

impl Monitor {
    /// After the device was removed.
    pub fn forget(&self, device_id: &str) {
        self.due.lock().unwrap().remove(device_id);
        self.locks.lock().unwrap().remove(device_id);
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

/// The devices that are being asked now.
type Busy = Arc<Mutex<HashSet<String>>>;

/// Gives a device free again, also when its check breaks down. It would never be asked again.
struct Turn(Busy, String);

impl Drop for Turn {
    fn drop(&mut self) {
        let mut busy = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        busy.remove(&self.1);
    }
}

/// A driver that breaks down on a strange answer must not leave the last state standing, which
/// may be a good one.
async fn guarded<T>(work: impl Future<Output = DriverResult<T>>) -> DriverResult<T> {
    let done = AssertUnwindSafe(work).catch_unwind().await;
    done.unwrap_or_else(|_| Err(DriverError::protocol("the driver broke down on it")))
}

pub async fn run(app: App) {
    let slots = Arc::new(Semaphore::new(PARALLEL));
    let busy = Busy::default();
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
                    now + pause(d.driver.as_deref(), d.poll_seconds),
                );
            }
            let (app, busy, slots) = (app.clone(), busy.clone(), slots.clone());
            tokio::spawn(async move {
                let _turn = Turn(busy, d.id.clone());
                // Behind a long backup it waits here, and takes no place away from other devices.
                drop(app.monitor.lock(&d.id).lock_owned().await);
                let _slot = slots.acquire_owned().await;
                if let Err(e) = check(&app, &d.id).await
                    && e.code != "not_found"
                {
                    tracing::warn!("check of {} failed: {} {}", d.name, e.code, e.detail);
                }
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

/// A connection to a broker is given up when nobody asks for ten minutes, and what is heard on
/// it is lost. Asking costs the device nothing there.
const LONGEST_AT_A_BROKER: Duration = Duration::from_secs(300);

fn pause(driver: Option<&str>, poll_seconds: u32) -> Duration {
    let wanted = Duration::from_secs(poll_seconds.into());
    match driver.is_some_and(is_relayed) {
        true => wanted.min(LONGEST_AT_A_BROKER),
        false => wanted,
    }
}

/// Whether a broker answers and not the device itself.
fn is_relayed(driver: &str) -> bool {
    otc_drivers::by_id(driver).is_some_and(|d| d.info().transport == Transport::Mqtt)
}

struct Outcome {
    health: DriverResult<HealthReport>,
    identity: Option<Identity>,
    latency_ms: u32,
    is_relayed: bool,
}

/// Notes what became of the ways to devices: one alarm for the way, not one for each device.
fn tell(c: &Connection, news: Vec<News>, findings: &[Value]) -> StoreResult<Vec<Event>> {
    let tell = |news| {
        let (kind, severity, data) = match news {
            News::Lost(way) => (
                "way.lost",
                Severity::Fault,
                json!({ "way": way, "findings": findings }),
            ),
            News::Back(way, time) => (
                "way.back",
                Severity::Info,
                json!({ "way": way, "after_ms": time }),
            ),
            News::Unused(way, time) => (
                "way.unused",
                Severity::Info,
                json!({ "way": way, "after_ms": time }),
            ),
        };
        add_event(c, None, kind, severity, data)
    };
    news.into_iter().map(tell).collect()
}

/// To be called in the transaction that removes a device or changes how it is reached. It keeps
/// no alarm about its old way alive. The events are to be published afterwards.
pub fn settle(c: &Connection) -> StoreResult<Vec<Event>> {
    tell(c, ways::settle(c)?, &[])
}

/// Contacts the device once and stores what it said.
pub async fn check(app: &App, id: &str) -> ApiResult<DeviceStatus> {
    check_within(app, id, LONGEST).await
}

/// The time begins when it is the turn of the check: a backup before it may take an hour.
async fn check_within(app: &App, id: &str, limit: Duration) -> ApiResult<DeviceStatus> {
    let lock = app.monitor.lock(id);
    let _guard = lock.lock().await;
    for _ in 0..TRIES {
        if let Some(status) = ask(app, id, limit).await? {
            return Ok(status);
        }
    }
    Err(ApiError::conflict("device_changed"))
}

/// Whether both are reached in the same way with the same account.
fn same_way(a: &Device, b: &Device) -> bool {
    let way = |d: &Device| {
        let account = (d.username.clone(), d.secret_id.clone());
        (d.driver.clone(), d.host.clone(), d.port, account)
    };
    way(a) == way(b) && a.options == b.options
}

/// Nothing if the device was asked in a way that is not its way any more.
async fn ask(app: &App, id: &str, limit: Duration) -> ApiResult<Option<DeviceStatus>> {
    let key = id.to_string();
    let (d, before): (Device, Option<DeviceStatus>) = app
        .db
        .run(move |c| Ok((device(c, &key)?, status(c, &key)?)))
        .await?;
    let is_relayed = d.driver.as_deref().is_some_and(is_relayed);
    let (driver, ep) = match app.endpoint(&d).await {
        Ok(way) => way,
        // Without this the last state, which may be a good one, would stand for ever.
        Err(e) if d.secret_id.is_some() && e.code != "not_monitored" => {
            let why = "the stored password cannot be read; enter it again";
            let out = Outcome {
                health: Err(DriverError::Precondition(why.into())),
                identity: None,
                latency_ms: 0,
                is_relayed,
            };
            return note(app, d, out).await;
        }
        Err(e) => return Err(e),
    };

    let mut started = Instant::now();
    let until = started + limit;
    let asked = async {
        let health = guarded(driver.health(&ep)).await;
        if !health.as_ref().is_err_and(DriverError::is_transient) {
            return health;
        }
        // One lost packet is not an outage.
        tokio::time::sleep(Duration::from_millis(500)).await;
        started = Instant::now();
        guarded(driver.health(&ep)).await
    };
    let asked = timeout_at(until.into(), asked).await;
    // Nobody knows who kept silent then, so it is no word of the broker.
    let is_relayed = is_relayed && asked.is_ok();
    let health = asked.unwrap_or(Err(DriverError::Timeout));
    let latency_ms = started.elapsed().as_millis().min(u32::MAX as u128) as u32;
    let fresh = before.as_ref().is_some_and(|b| {
        b.identity.is_some()
            && b.condition != Condition::Offline
            && b.checked_at >= d.updated_at
            && now_ms() / IDENTITY_AGE_MS == b.checked_at / IDENTITY_AGE_MS
    });
    let heard = |h: &HealthReport| h.contact == Contact::Device;
    let identity = if health.as_ref().is_ok_and(heard) && !fresh {
        let identity = timeout_at(until.into(), guarded(driver.identify(&ep))).await;
        identity.ok().and_then(Result::ok)
    } else {
        None
    };

    let answers = health.as_ref().is_ok_and(heard);
    let is_new = identity.is_some();
    let known = before.as_ref().and_then(|b| b.identity.as_ref());
    let serial = known.and_then(|i| i.serial.clone());
    let out = Outcome {
        health,
        identity,
        latency_ms,
        is_relayed,
    };
    let next = note(app, d.clone(), out).await?;
    if next.is_some() && answers {
        let seen = load::seen(app, &d, &ep, serial, is_new);
        if let Ok(Err(e)) = timeout_at(until.into(), seen).await {
            tracing::warn!("cannot note what {} runs: {} {}", d.name, e.code, e.detail);
        }
    }
    Ok(next)
}

/// All of it at once: what the state calls told has been told, and nothing is noted about a
/// device that is gone.
async fn note(app: &App, asked: Device, out: Outcome) -> ApiResult<Option<DeviceStatus>> {
    let findings: Vec<_> = out
        .health
        .iter()
        .filter(|h| h.contact == Contact::WayLost)
        .flat_map(|h| &h.diagnostics)
        .map(finding)
        .collect();
    let seen = Seen::by(&out.health, out.is_relayed);
    let live = app.clone();
    let next = app
        .db
        .run(move |c| {
            // It reads first. SQLite would then refuse to write, without waiting, when another
            // program has written in between.
            let tx = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let id = &asked.id;
            if !same_way(&asked, &device(&tx, id)?) {
                return Ok(None);
            }
            let before = status(&tx, id)?;
            let (next, changes) = merge(id, before.as_ref(), out, now_ms());
            save_status(&tx, &next)?;
            let mut events = vec![];
            for (kind, severity, data) in changes {
                events.push(add_event(&tx, Some(id), kind, severity, data)?);
            }
            events.extend(tell(&tx, ways::see(&tx, id, seen)?, &findings)?);
            tx.commit()?;
            // Before anybody else writes, so that the windows learn it in the same order.
            live.publish(Live::Status(next.clone()));
            for event in events {
                live.publish(Live::Event(event));
            }
            Ok(Some(next))
        })
        .await?;
    Ok(next)
}

type Change = (&'static str, Severity, Value);

fn finding(d: &Diagnostic) -> Value {
    json!({ "code": d.code, "text": d.text })
}

/// Follows every trouble that was told until the device itself shows that it is over. Silence
/// ends nothing, what somebody else kept for the device does not, and neither does a report
/// that could not look for it.
fn follow(told: &mut Told, h: &HealthReport, now: i64) -> Vec<Change> {
    // The finding is about the way then, which has an alarm of its own.
    if h.contact == Contact::WayLost {
        return vec![];
    }
    let mut events = vec![];
    if h.contact == Contact::Device {
        let faults = (&mut told.faults, Severity::Fault, "device.recovered");
        let warnings = (&mut told.warnings, Severity::Info, "device.cleared");
        for (standing, least, kind) in [faults, warnings] {
            let is_found = |d: &Diagnostic, code: &str| d.severity >= least && d.code == code;
            let lasts = |s: &Standing| {
                h.leaves_open(&s.code) || h.diagnostics.iter().any(|d| is_found(d, &s.code))
            };
            let (stay, gone): (Vec<_>, Vec<_>) = standing.drain(..).partition(lasts);
            let mut left = stay.len() + gone.len();
            *standing = stay;
            // Each with the time of its own.
            for gone in gone.chunk_by(|a, b| a.since == b.since) {
                left -= gone.len();
                let words = |s: &Standing| json!({ "code": s.code, "text": s.text });
                let found: Vec<_> = gone.iter().map(words).collect();
                let time = now - gone[0].since;
                let data = json!({ "after_ms": time, "findings": found, "left": left });
                events.push((kind, Severity::Info, data));
            }
        }
    }
    let faults = (&mut told.faults, Severity::Fault, "device.fault");
    let warnings = (&mut told.warnings, Severity::Warning, "device.warning");
    for (standing, severity, kind) in [faults, warnings] {
        let is_known = |known: &[Standing], code: &str| known.iter().any(|s| s.code == code);
        let is_new = |d: &&Diagnostic| d.severity == severity && !is_known(standing, &d.code);
        let new: Vec<_> = h.diagnostics.iter().filter(is_new).collect();
        if new.is_empty() {
            continue;
        }
        let found: Vec<_> = new.iter().copied().map(finding).collect();
        events.push((kind, severity, json!({ "findings": found })));
        for d in new {
            if !is_known(standing, &d.code) {
                standing.push(Standing {
                    code: d.code.clone(),
                    text: d.text.clone(),
                    since: now,
                });
            }
        }
    }
    events
}

/// The verdict of a report that could not look for everything: the trouble it left open is
/// still there as far as anybody knows.
fn verdict(told: &Told, h: &HealthReport) -> Condition {
    let is_open = |list: &[Standing]| list.iter().any(|s| h.leaves_open(&s.code));
    if is_open(&told.faults) {
        h.condition.max(Condition::Fault)
    } else if is_open(&told.warnings) {
        h.condition.max(Condition::Warning)
    } else {
        h.condition
    }
}

/// When the device itself last spoke, if somebody else reports about it.
fn last_word(h: &HealthReport, now: i64) -> Option<i64> {
    let heard = h.metrics.iter().find(|m| m.id == LAST_HEARD)?;
    Some(now - (heard.value * 1000.0) as i64)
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
        told: before.map(|b| b.told.clone()).unwrap_or_default(),
    };
    let mut told = std::mem::take(&mut next.told);
    let troubles = match &out.health {
        Ok(h) => follow(&mut told, h, now),
        Err(_) => vec![],
    };
    // What the device had before nobody could tell for a while.
    let was_mode = told.mode;
    // It was gone before, and nothing says that it came back.
    let gone = before.filter(|b| b.condition == Condition::Offline);
    match out.health {
        Ok(h) if h.contact != Contact::Device => {
            next.last_seen = next.last_seen.max(last_word(&h, now));
            next.diagnostics = h.diagnostics;
            next.metrics = h.metrics;
            if let Some(b) = gone {
                next.condition = Condition::Offline;
                next.error_kind = b.error_kind;
                next.error_text = b.error_text.clone();
            }
        }
        Ok(h) => {
            next.last_seen = Some(last_word(&h, now).unwrap_or(now));
            next.condition = verdict(&told, &h);
            next.mode = h.mode;
            next.diagnostics = h.diagnostics;
            next.metrics = h.metrics;
            next.latency_ms = Some(out.latency_ms);
        }
        Err(e) => {
            // A device that answers "protected" is there; only silence means offline. Where
            // something is missing here, or a broker answers, nobody has heard the device.
            let is_heard = !out.is_relayed
                && !matches!(
                    e,
                    DriverError::Precondition(_) | DriverError::Unsupported(_)
                );
            if e.is_transient() || (gone.is_some() && !is_heard) {
                next.condition = Condition::Offline;
            } else if is_heard {
                next.last_seen = Some(now);
            }
            next.error_kind = Some(e.kind());
            next.error_text = Some(e.to_string());
        }
    }
    if next.mode != RunMode::Unknown {
        told.mode = next.mode;
    }
    next.told = told;
    let mut events = vec![];
    let is_gone = next.condition == Condition::Offline;
    // Also at the first look, like a fault: nobody would hear of a wrong address otherwise.
    if is_gone && gone.is_none() {
        let data = json!({ "error": next.error_kind });
        events.push(("device.offline", Severity::Fault, data));
    }
    let Some(before) = before else {
        events.extend(troubles);
        return (next, events);
    };
    if before.condition == next.condition {
        next.since = before.since;
    }
    if gone.is_some() && !is_gone {
        let data = json!({ "after_ms": now - before.since });
        events.push(("device.online", Severity::Info, data));
    }
    events.extend(troubles);
    if was_mode != next.mode && was_mode != RunMode::Unknown && next.mode != RunMode::Unknown {
        let severity = match next.mode {
            RunMode::Stop | RunMode::Program | RunMode::Pause => Severity::Warning,
            _ => Severity::Info,
        };
        events.push((
            "device.mode",
            severity,
            json!({ "from": was_mode, "to": next.mode }),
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
            is_relayed: false,
        }
    }

    fn running() -> HealthReport {
        HealthReport::assess(RunMode::Run, vec![], vec![])
    }

    fn found(severity: Severity, codes: &[&str]) -> Vec<Diagnostic> {
        let one = |code: &&str| Diagnostic {
            severity,
            code: (*code).into(),
            text: otc_core::Text::new("su", "water"),
        };
        codes.iter().map(one).collect()
    }

    fn with(found: Vec<Diagnostic>) -> HealthReport {
        HealthReport::assess(RunMode::Run, found, vec![])
    }

    fn silent() -> Outcome {
        outcome(Err(DriverError::Timeout))
    }

    /// The codes that an event names.
    fn codes(e: &Change) -> Vec<&str> {
        let found = e.2["findings"].as_array().unwrap();
        found.iter().map(|f| f["code"].as_str().unwrap()).collect()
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
        // It was running when it was last heard.
        assert_eq!(kinds(&e), ["device.online", "device.mode"]);
        assert_eq!(e[0].2["after_ms"], 2000);
        assert_eq!(e[1].2, json!({ "from": "run", "to": "stop" }));
        let (_, e) = merge("d", Some(&d), outcome(Ok(running())), 5000);
        assert_eq!(kinds(&e), ["device.mode"]);
    }

    #[test]
    fn a_new_device_that_does_not_answer_is_told_once() {
        let (a, e) = merge("d", None, silent(), 1000);
        assert_eq!(kinds(&e), ["device.offline"]);
        assert_eq!(e[0].2, json!({ "error": "timeout" }));
        let (b, e) = merge("d", Some(&a), silent(), 2000);
        assert_eq!((b.since, e.len()), (1000, 0));
        let (_, e) = merge("d", Some(&b), outcome(Ok(running())), 3000);
        assert_eq!(kinds(&e), ["device.online"]);

        // Behind a lost broker nobody knows, and the way has an alarm of its own.
        let lost = HealthReport::way_lost(found(Severity::Info, &["mqtt.broker"]).remove(0));
        let (s, e) = merge("d", None, outcome(Ok(lost)), 1000);
        assert_eq!((s.condition, e.len()), (Condition::Unknown, 0));
    }

    #[test]
    fn a_warning_is_told_when_it_comes_and_when_it_goes() {
        let warned = |codes: &[&str]| outcome(Ok(with(found(Severity::Warning, codes))));
        let (a, _) = merge("d", None, warned(&[]), 1000);
        let (b, e) = merge("d", Some(&a), warned(&["leak"]), 2000);
        assert_eq!(kinds(&e), ["device.warning"]);
        assert_eq!(e[0].2["findings"][0]["code"], "leak");
        let (c, e) = merge("d", Some(&b), warned(&["leak"]), 3000);
        assert!(e.is_empty(), "the same warning is told once");
        let (d, e) = merge("d", Some(&c), warned(&["battery", "leak"]), 4000);
        assert_eq!(e[0].2["findings"].as_array().unwrap().len(), 1);
        let (e1, e) = merge("d", Some(&d), warned(&["battery"]), 5000);
        assert_eq!(kinds(&e), ["device.cleared"]);
        assert_eq!(e[0].2["findings"][0]["code"], "leak");
        assert_eq!(
            (&e[0].2["after_ms"], &e[0].2["left"]),
            (&json!(3000), &json!(1))
        );
        let (_, e) = merge("d", Some(&e1), warned(&["battery"]), 6000);
        assert!(e.is_empty(), "one of two is left");
        // Each with the time of its own.
        let (_, e) = merge("d", Some(&d), warned(&[]), 5000);
        assert_eq!(kinds(&e), ["device.cleared", "device.cleared"]);
        assert_eq!(
            (&e[0].2["after_ms"], &e[1].2["after_ms"]),
            (&json!(3000), &json!(1000))
        );
        assert_eq!((&e[0].2["left"], &e[1].2["left"]), (&json!(1), &json!(0)));

        // Nobody knows whether it is over when the device does not answer.
        let (gone, e) = merge("d", Some(&b), outcome(Err(DriverError::Timeout)), 5000);
        assert_eq!(kinds(&e), ["device.offline"]);
        let (_, e) = merge("d", Some(&gone), warned(&["leak"]), 6000);
        assert_eq!(kinds(&e), ["device.online"], "it is still the same leak");
        let (_, e) = merge("d", Some(&gone), warned(&[]), 6000);
        assert_eq!(kinds(&e), ["device.online", "device.cleared"]);
        assert_eq!(e[1].2["after_ms"], 4000);
        let locked = || outcome(Err(DriverError::Protected("level 3".into())));
        let (quiet, e) = merge("d", Some(&b), locked(), 5000);
        assert_eq!((quiet.told.warnings.len(), e.len()), (1, 0));
        let kept = |codes: &[&str]| {
            let health = warned(codes).health.unwrap();
            let (contact, condition) = (Contact::Kept, Condition::Unknown);
            outcome(Ok(HealthReport {
                contact,
                condition,
                ..health
            }))
        };
        let (quiet, e) = merge("d", Some(&b), kept(&[]), 5000);
        assert_eq!((quiet.told.warnings.len(), e.len()), (1, 0));
        // Its last word counts, although it does not speak now.
        let (_, e) = merge("d", Some(&a), kept(&["silent"]), 5000);
        assert_eq!(kinds(&e), ["device.warning"]);

        // A machine that somebody has stopped is no warning of the device.
        let stopped = outcome(Ok(HealthReport::assess(RunMode::Stop, vec![], vec![])));
        let (_, e) = merge("d", Some(&a), stopped, 5000);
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

        let ill = with(found(Severity::Fault, &["E1"]));
        let (ill, e) = merge("d", None, outcome(Ok(ill)), 1000);
        assert_eq!(
            kinds(&e),
            ["device.fault"],
            "it was there from the first look"
        );
        let (dark, e) = merge("d", Some(&ill), outcome(lost()), 2000);
        assert!(e.is_empty(), "nobody knows whether the fault is over");
        let (_, e) = merge("d", Some(&dark), outcome(Ok(running())), 3000);
        assert_eq!(kinds(&e), ["device.recovered"]);
        assert_eq!(e[0].2["after_ms"], 2000);
    }

    #[test]
    fn every_fault_has_a_beginning_and_an_end_of_its_own() {
        let ill = |faults: &[&str], warnings: &[&str]| {
            let mut all = found(Severity::Fault, faults);
            all.extend(found(Severity::Warning, warnings));
            outcome(Ok(with(all)))
        };
        let (a, _) = merge("d", None, ill(&["E1"], &[]), 1000);
        let (b, e) = merge("d", Some(&a), ill(&["E1", "E2"], &["battery"]), 2000);
        assert_eq!(kinds(&e), ["device.fault", "device.warning"]);
        assert_eq!((codes(&e[0]), codes(&e[1])), (vec!["E2"], vec!["battery"]));
        let (c, e) = merge("d", Some(&b), ill(&["E2"], &["battery"]), 3000);
        assert_eq!(
            (kinds(&e), codes(&e[0])),
            (vec!["device.recovered"], vec!["E1"])
        );
        assert_eq!(
            (&e[0].2["after_ms"], &e[0].2["left"]),
            (&json!(2000), &json!(1))
        );
        // It has become less bad, and it is still a warning.
        let (d, e) = merge("d", Some(&c), ill(&[], &["E2", "battery"]), 4000);
        assert_eq!(kinds(&e), ["device.recovered", "device.warning"]);
        assert_eq!(
            (d.condition, e[0].2["left"].clone()),
            (Condition::Warning, json!(0))
        );

        // A warning that becomes a fault is not over, and neither is one that has become a hint.
        let (w, _) = merge("d", None, ill(&[], &["battery"]), 1000);
        let (w, e) = merge("d", Some(&w), ill(&["battery"], &[]), 2000);
        assert_eq!(kinds(&e), ["device.fault"]);
        let hint = outcome(Ok(with(found(Severity::Info, &["battery"]))));
        let (w, e) = merge("d", Some(&w), hint, 3000);
        assert_eq!(
            (kinds(&e), w.told.warnings.len()),
            (vec!["device.recovered"], 1)
        );
        let (_, e) = merge("d", Some(&w), ill(&[], &[]), 4000);
        assert_eq!(
            (kinds(&e), &e[0].2["after_ms"]),
            (vec!["device.cleared"], &json!(3000))
        );

        // The same code twice, as for two modules, is told completely and followed once.
        let (t, e) = merge("d", None, ill(&["module", "module"], &[]), 1000);
        assert_eq!((codes(&e[0]).len(), t.told.faults.len()), (2, 1));
    }

    /// After a broker was restarted, a sensor has not sent its value yet.
    #[test]
    fn what_nobody_could_look_for_is_not_over() {
        let leak = || with(found(Severity::Warning, &["leak"]));
        let (wet, _) = merge("d", None, outcome(Ok(leak())), 1000);
        let blind = || running().unjudged(["leak".to_string()]);
        let (s, e) = merge("d", Some(&wet), outcome(Ok(blind())), 2000);
        assert!(e.is_empty(), "{e:?}");
        assert_eq!((s.condition, s.diagnostics.len()), (Condition::Warning, 0));
        assert_eq!(s.since, 1000);
        let (_, e) = merge("d", Some(&s), outcome(Ok(running())), 3000);
        assert_eq!(
            (kinds(&e), &e[0].2["after_ms"]),
            (vec!["device.cleared"], &json!(2000))
        );
        // It says nothing about devices that had no trouble.
        let (well, _) = merge("d", None, outcome(Ok(running())), 1000);
        let (s, _) = merge("d", Some(&well), outcome(Ok(blind())), 2000);
        assert_eq!(s.condition, Condition::Ok);
    }

    /// Nothing was sent, or a broker has answered: nobody has heard the device.
    #[test]
    fn a_refusal_that_is_not_its_own_does_not_bring_a_device_back() {
        let (well, _) = merge("d", None, outcome(Ok(running())), 1000);
        let (gone, _) = merge("d", Some(&well), silent(), 2000);
        let precondition = || DriverError::Precondition("the address is missing".into());
        for (error, is_relayed) in [
            (precondition(), false),
            (
                DriverError::Unsupported("one message for each value".into()),
                false,
            ),
            (DriverError::Protected("the topic is closed".into()), true),
        ] {
            let kind = error.kind();
            let out = Outcome {
                is_relayed,
                ..outcome(Err(error))
            };
            let (s, e) = merge("d", Some(&gone), out, 3000);
            assert!(e.is_empty(), "{kind:?}: {e:?}");
            assert_eq!((s.condition, s.since), (Condition::Offline, 2000));
            assert_eq!((s.last_seen, s.error_kind), (Some(1000), Some(kind)));
        }
        let (s, _) = merge("d", Some(&well), outcome(Err(precondition())), 3000);
        assert_eq!((s.condition, s.last_seen), (Condition::Unknown, Some(1000)));
        let locked = outcome(Err(DriverError::Protected("level 3".into())));
        let (_, e) = merge("d", Some(&gone), locked, 3000);
        assert_eq!(kinds(&e), ["device.online"], "it has answered itself");
    }

    #[test]
    fn the_last_word_of_a_reported_device_counts() {
        let told = |contact, seconds| {
            let heard = otc_core::Metric {
                id: LAST_HEARD.into(),
                label: otc_core::Text::default(),
                value: seconds,
                unit: "s".into(),
            };
            outcome(Ok(HealthReport {
                contact,
                metrics: vec![heard],
                ..running()
            }))
        };
        let (a, _) = merge("d", None, told(Contact::Device, 40.0), 100_000);
        assert_eq!(a.last_seen, Some(60_000));
        let (b, _) = merge("d", Some(&a), told(Contact::Kept, 30.0), 110_000);
        assert_eq!(b.last_seen, Some(80_000));
        // After a restart nobody remembers more than was stored.
        let (c, _) = merge("d", Some(&b), told(Contact::Kept, 500.0), 120_000);
        assert_eq!(c.last_seen, Some(80_000));
    }

    #[test]
    fn devices_at_a_broker_are_asked_often_enough_to_keep_the_connection() {
        for (driver, wanted, seconds) in [
            ("zigbee-device", 86_400, 300),
            ("zigbee2mqtt", 20, 20),
            ("s7", 86_400, 86_400),
            ("gone", 86_400, 86_400),
        ] {
            let found = pause(Some(driver), wanted);
            assert_eq!(found, Duration::from_secs(seconds), "{driver}");
        }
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

    #[tokio::test]
    async fn a_check_that_breaks_down_is_no_reason_to_stop_asking() {
        let broken = guarded::<()>(async { panic!("on purpose") }).await;
        assert!(matches!(broken, Err(DriverError::Protocol(_))));
        let busy = Busy::default();
        busy.lock().unwrap().insert("d".into());
        let turn = Turn(busy.clone(), "d".into());
        let check = tokio::spawn(async move {
            let _turn = turn;
            panic!("on purpose");
        });
        assert!(check.await.is_err());
        assert!(busy.lock().unwrap().is_empty());
    }

    /// A server with one device that nobody asks by itself.
    async fn plant() -> (tempfile::TempDir, App, Device) {
        let dir = tempfile::tempdir().unwrap();
        let config = crate::Config {
            dir: dir.path().into(),
            loads: crate::LoadPace::default(),
        };
        let app = App::open_with(config, crate::CardAccess::default()).await;
        let app = app.unwrap();
        let added = app.db.run(|c| {
            let area = otc_store::create_area(c, None, "A")?;
            let input = json!({ "area_id": area.id, "model_id": "m", "name": "x",
                                "driver": "tcp", "host": "127.0.0.1", "username": "u" });
            otc_store::create_device(c, &serde_json::from_value(input)?)
        });
        let d = added.await.unwrap();
        (dir, app, d)
    }

    #[tokio::test]
    async fn an_answer_counts_only_for_the_settings_it_was_asked_with() {
        let (_dir, app, asked) = plant().await;
        let mut live = app.live.subscribe();
        let leak = || outcome(Ok(with(found(Severity::Warning, &["leak"]))));
        let known = note(&app, asked.clone(), leak()).await.unwrap();
        assert_eq!(known.unwrap().told.warnings.len(), 1);
        // A window that hears of the event looks at the state, which has to be there.
        assert!(matches!(live.try_recv(), Ok(Live::Status(_))));
        assert!(matches!(live.try_recv(), Ok(Live::Event(e)) if e.kind == "device.warning"));

        let id = asked.id.clone();
        let moved = app.db.run(move |c| {
            c.execute("UPDATE device SET host = '127.0.0.2' WHERE id = ?1", [id])?;
            Ok(())
        });
        moved.await.unwrap();
        let well = outcome(Ok(running()));
        assert!(note(&app, asked.clone(), well).await.unwrap().is_none());
        let kept = app.db.run(move |c| status(c, &asked.id)).await.unwrap();
        assert_eq!(kept.unwrap().told.warnings.len(), 1);
        assert!(live.try_recv().is_err());
    }

    /// As many backups as there are places for checks, and one device more.
    #[tokio::test]
    async fn devices_behind_a_backup_keep_no_other_waiting() {
        let (_dir, app, d) = plant().await;
        let mut backups = vec![app.monitor.lock(&d.id).lock_owned().await];
        let mut last = d.id.clone();
        for n in 0..PARALLEL {
            let mut input = serde_json::to_value(&d).unwrap();
            input["host"] = json!(format!("127.0.0.{}", n + 2));
            // They are asked in the order of their names.
            input["name"] = json!(format!("y{n:02}"));
            let added = app
                .db
                .run(move |c| otc_store::create_device(c, &serde_json::from_value(input)?));
            last = added.await.unwrap().id;
            if n + 1 < PARALLEL {
                backups.push(app.monitor.lock(&last).lock_owned().await);
            }
        }
        assert_eq!(backups.len(), PARALLEL);
        let loops = tokio::spawn(run(app.clone()));
        let begin = Instant::now();
        loop {
            let id = last.clone();
            if app.db.run(move |c| status(c, &id)).await.unwrap().is_some() {
                break;
            }
            assert!(
                begin.elapsed() < Duration::from_secs(20),
                "no place was left"
            );
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        loops.abort();
    }

    /// Somebody takes the connection and never says a word.
    #[tokio::test]
    async fn a_driver_that_waits_for_ever_gives_its_place_back() {
        let (_dir, app, d) = plant().await;
        let deaf = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = deaf.local_addr().unwrap().port();
        let set = async |driver: &'static str| {
            let id = d.id.clone();
            let stored = app.db.run(move |c| {
                let way = (driver, port, r#"{"device":"dolum-1"}"#, id);
                let set = "UPDATE device SET driver = ?1, port = ?2, options = ?3 WHERE id = ?4";
                Ok(c.execute(set, way)?)
            });
            assert_eq!(stored.await.unwrap(), 1);
        };
        let short = Duration::from_millis(200);
        set("s7").await;
        let (begin, well) = (Instant::now(), outcome(Ok(running())));
        let now = check_within(&app, &d.id, short).await.unwrap();
        assert!(
            begin.elapsed() < Duration::from_secs(2),
            "{:?}",
            begin.elapsed()
        );
        assert_eq!(now.condition, Condition::Offline);
        assert_eq!(now.error_kind, Some(otc_core::ErrorKind::Timeout));
        assert!(app.monitor.lock(&d.id).try_lock().is_ok());

        // It is no proof that the broker works, which has failed before.
        set("otc-node").await;
        let id = d.id.clone();
        let (well, _) = merge(&id, None, well, 1000);
        app.db.run(move |c| save_status(c, &well)).await.unwrap();
        check(&app, &id).await.unwrap();
        let ways = async || app.db.run(|c| lost(c)).await.unwrap();
        assert_eq!(ways().await, [format!("127.0.0.1:{port}")]);
        let now = check_within(&app, &id, short).await.unwrap();
        assert_eq!(now.condition, Condition::Offline);
        assert_eq!(ways().await.len(), 1);
    }

    /// The database was brought to another computer, or the key was lost.
    #[tokio::test]
    async fn a_device_whose_password_cannot_be_read_is_not_well() {
        let (_dir, app, d) = plant().await;
        let (vault, id) = (app.vault.clone(), d.id.clone());
        let stored = app.db.run(move |c| {
            let secret = vault.put(c, "test")?;
            otc_store::set_device_secret(c, &id, otc_store::Way::Device, Some(&secret))?;
            let (well, _) = merge(&id, None, outcome(Ok(running())), 1000);
            save_status(c, &well)?;
            c.execute("UPDATE secret SET ciphertext = x'00'", [])?;
            Ok(())
        });
        stored.await.unwrap();
        let now = check(&app, &d.id).await.unwrap();
        assert_eq!(now.condition, Condition::Unknown);
        assert_eq!(now.error_kind, Some(otc_core::ErrorKind::Precondition));
        assert_eq!(now.last_seen, Some(1000));
    }
}
