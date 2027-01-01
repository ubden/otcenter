//! Backs up devices every day and whenever their program changes. Where the program cannot
//! be read over the network, it at least notices that the device holds another one.

use std::{
    collections::{BTreeMap, HashMap},
    sync::{Arc, Mutex},
    time::Duration,
};

use jiff::{ToSpan, ZonedDateTime, civil::Time};
use otc_core::{
    Access, Condition, Confidence, Driver, DriverError, DriverInfo, ErrorKind, Function, RunMode,
    Severity,
};
use otc_store::{
    BackupPolicy, BackupState, Device, Reason, backup_state, backup_states, devices, note_check,
    note_look, now_ms, statuses,
};
use serde_json::json;
use tokio::sync::OwnedMutexGuard;

use crate::{App, error::ApiResult, jobs, live::Live, tools};

const MINUTE_MS: i64 = 60 * 1000;
const DAY_MS: i64 = 24 * 60 * MINUTE_MS;
/// Shorter than a round, so that nobody waits twice.
const TURN: Duration = Duration::from_secs(10);

/// What a driver does while the machine runs and nobody is there. Reading a program that
/// needs the controller in STOP is left to a person, unless one has allowed it in RUN.
fn can(driver: &DriverInfo, function: Function, options: &BTreeMap<String, String>) -> bool {
    driver.capabilities.iter().any(|c| {
        c.function == function
            && matches!(c.access, Access::Automatic | Access::Bridge)
            && (c.requires_stop != Some(true) || driver.is_in_run(function, options))
    })
}

/// A backup keeps this controller in STOP while it is there, so the schedule waits.
fn waits(driver: &DriverInfo, mode: RunMode, options: &BTreeMap<String, String>) -> bool {
    let stands = matches!(
        mode,
        RunMode::Stop | RunMode::Program | RunMode::Pause | RunMode::Startup
    );
    stands && READS.iter().any(|f| driver.is_in_run(*f, options))
}

/// The complete backup of a CPU contains its program, too.
const READS: [Function; 2] = [Function::ProgramRead, Function::Image];

/// Devices that have no value to compare, and until when they are left alone. Some
/// controllers write every sign-in into their diagnostic buffer.
type Silent = Arc<Mutex<HashMap<String, i64>>>;

pub async fn run(app: App) {
    let mut tick = tokio::time::interval(Duration::from_secs(15));
    let silent = Silent::default();
    loop {
        tick.tick().await;
        if let Err(e) = round(&app, &silent).await {
            tracing::error!("automatic backup: {} {}", e.code, e.detail);
        }
    }
}

async fn round(app: &App, silent: &Silent) -> ApiResult<()> {
    // An update stops this server in a moment, and the next one has all this to do.
    if app.jobs.is_closed() {
        return Ok(());
    }
    let (policy, list, states, answers) = app
        .db
        .run(|c| {
            Ok((
                BackupPolicy::load(c)?,
                devices(c)?,
                backup_states(c)?,
                statuses(c)?,
            ))
        })
        .await?;
    if !policy.enabled {
        return Ok(());
    }
    let online: HashMap<_, _> = answers
        .into_iter()
        .filter(|s| s.condition != Condition::Offline && s.last_seen.is_some())
        .map(|s| (s.device_id, s.mode))
        .collect();
    let slot = last_daily(&ZonedDateTime::now(), policy.daily_at);
    let is_asked = |d: &&Device| online.contains_key(&d.id) && !d.host.is_empty();
    for d in list.iter().filter(is_asked) {
        let Some(driver) = d.program_driver().and_then(tools::driver) else {
            continue;
        };
        let Some(state) = states.iter().find(|s| s.device_id == d.id) else {
            continue;
        };
        if !state.automatic || app.jobs.is_active(&d.id) {
            continue;
        }
        let look_is_due = state
            .checked_at
            .is_none_or(|t| now_ms() - t >= i64::from(policy.check_minutes) * MINUTE_MS);
        let info = driver.info();
        if info.id == tools::DRIVER_ID && !tools::is_ready(app, d) {
            continue;
        }
        let options = d.program_options();
        if waits(&info, online[&d.id], options) {
            continue;
        }
        let held_back = info.is_held_back(Function::ProgramRead, options);
        if READS.iter().any(|f| can(&info, *f, options)) && !held_back {
            if backup_is_due(state, slot, now_ms()) {
                let started = jobs::start_backup(app, &d.id, Reason::Schedule, "", "").await;
                if let Err(e) = started {
                    // The next devices have their turn all the same.
                    tracing::warn!("no backup of {}: {} {}", d.name, e.code, e.detail);
                }
            } else if state.fingerprint.is_some() && look_is_due {
                tokio::spawn(look(app.clone(), driver, d.clone()));
            }
        } else if look_is_due
            && can(&info, Function::Fingerprint, options)
            && (state.checked_at.is_none()
                || silent
                    .lock()
                    .unwrap()
                    .get(&d.id)
                    .is_none_or(|t| *t < now_ms()))
        {
            tokio::spawn(notice(app.clone(), driver, d.clone(), silent.clone()));
        }
    }
    Ok(())
}

/// The latest moment at which the daily backup was due, in milliseconds.
pub fn last_daily(now: &ZonedDateTime, minutes: u16) -> i64 {
    let time = Time::midnight() + i64::from(minutes).minutes();
    let at = |day: jiff::civil::Date| {
        day.to_datetime(time)
            .to_zoned_datetime(now.time_zone().clone())
    };
    let today = at(now.date()).unwrap_or_else(|_| now.clone());
    if today <= *now {
        return today.timestamp().as_millisecond();
    }
    now.date()
        .yesterday()
        .and_then(at)
        .map_or(0, |z| z.timestamp().as_millisecond())
}

fn backup_is_due(s: &BackupState, slot: i64, now: i64) -> bool {
    if s.verified_at.is_some_and(|t| t >= slot) {
        return false;
    }
    let Some(tried) = s.tried_at.filter(|_| s.failures > 0) else {
        return true;
    };
    // Waiting does not open a protected device, so it is asked only once a day.
    let pause = match s.error_kind {
        Some(ErrorKind::Timeout | ErrorKind::Unreachable | ErrorKind::Io) => {
            (15 * MINUTE_MS) << (s.failures - 1).min(5)
        }
        _ => DAY_MS,
    };
    now - tried >= pause.min(DAY_MS)
}

/// Waits for a health check, which often starts in the same second, but not for a backup.
async fn turn(app: &App, device_id: &str) -> Option<OwnedMutexGuard<()>> {
    let lock = app.monitor.lock(device_id).lock_owned();
    tokio::time::timeout(TURN, lock).await.ok()
}

/// Compares the device with the last backup without reading the whole program.
async fn look(app: App, driver: Arc<dyn Driver>, d: Device) {
    let Some(guard) = turn(&app, &d.id).await else {
        return;
    };
    let id = d.id.clone();
    let known = app
        .db
        .run(move |c| {
            note_check(c, &id)?;
            Ok(backup_state(c, &id)?.fingerprint)
        })
        .await;
    // Where the maker's program does the reading, the device itself says that it changed.
    let way = match driver.info().id == tools::DRIVER_ID {
        true => app.endpoint(&d).await,
        false => app.program_endpoint(&d).await,
    };
    let (Ok(Some(known)), Ok((driver, ep))) = (known, way) else {
        return;
    };
    // A failure here is a matter for monitoring, which reports it.
    let changed = matches!(driver.fingerprint(&ep).await, Ok(now) if now != known);
    drop(guard);
    if changed && let Err(e) = jobs::start_backup(&app, &d.id, Reason::Change, "", "").await {
        tracing::warn!(
            "backup of {} did not start: {} {}",
            d.name,
            e.code,
            e.detail
        );
    }
}

/// Looks at a device whose program OTCenter cannot read by itself and tells when it holds
/// another one, for example after somebody loaded it with the software of the vendor.
async fn notice(app: App, driver: Arc<dyn Driver>, d: Device, silent: Silent) {
    let Some(guard) = turn(&app, &d.id).await else {
        return;
    };
    let Ok((_, ep)) = app.program_endpoint(&d).await else {
        return;
    };
    let print = driver.fingerprint(&ep).await;
    drop(guard);
    if matches!(print, Err(DriverError::Unsupported(_))) {
        silent
            .lock()
            .unwrap()
            .insert(d.id.clone(), now_ms() + DAY_MS);
    }
    let id = d.id.clone();
    let noted = app
        .db
        .run(move |c| {
            let Ok(print) = print else {
                note_check(c, &id)?;
                return Ok(None);
            };
            let was_open = backup_state(c, &id)?.changed_at.is_some();
            Ok(note_look(c, &id, &print)?.map(|before| (before, print, was_open)))
        })
        .await;
    let (before, print, was_open) = match noted {
        Ok(Some(change)) => change,
        Ok(None) => return,
        Err(e) => {
            tracing::warn!("cannot note the program of {}: {e}", d.name);
            return;
        }
    };
    app.publish(Live::History(d.id.clone()));
    let sure = print.confidence == Confidence::Exact;
    // A value that also moves for other reasons is told once, until somebody has looked.
    if was_open && !sure {
        return;
    }
    let parts: Vec<_> = print
        .parts
        .iter()
        .filter(|(name, value)| before.parts.get(*name) != Some(value))
        .map(|(name, _)| name)
        .collect();
    let (kind, severity) = if sure {
        ("program.replaced", Severity::Warning)
    } else {
        ("program.maybe_replaced", Severity::Info)
    };
    let detail = json!({ "method": print.method, "parts": parts });
    if let Err(e) = app.event(Some(d.id.clone()), kind, severity, detail).await {
        tracing::warn!(
            "cannot report the change of {}: {} {}",
            d.name,
            e.code,
            e.detail
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_daily_moment_follows_local_time() {
        let zone = |s: &str| s.parse::<ZonedDateTime>().unwrap();
        let ms = |s: &str| zone(s).timestamp().as_millisecond();
        let two = 2 * 60;
        let now = zone("2026-12-29T09:00:00+03:00[Europe/Istanbul]");
        assert_eq!(
            last_daily(&now, two),
            ms("2026-12-29T02:00:00+03:00[Europe/Istanbul]")
        );
        let night = zone("2026-12-29T01:59:59+03:00[Europe/Istanbul]");
        assert_eq!(
            last_daily(&night, two),
            ms("2026-12-28T02:00:00+03:00[Europe/Istanbul]")
        );
    }

    #[test]
    fn failures_are_retried_with_patience() {
        let state = |verified_at, tried_at, failures, error_kind| BackupState {
            verified_at,
            tried_at,
            failures,
            error_kind,
            ..BackupState::default()
        };
        let slot = 100 * DAY_MS;
        let now = slot + 60 * MINUTE_MS;
        assert!(backup_is_due(&state(None, None, 0, None), slot, now));
        assert!(!backup_is_due(
            &state(Some(slot), Some(slot), 0, None),
            slot,
            now
        ));
        assert!(backup_is_due(
            &state(Some(slot - 1), Some(slot - 1), 0, None),
            slot,
            now
        ));
        let silent = Some(ErrorKind::Timeout);
        assert!(!backup_is_due(
            &state(None, Some(now - 14 * MINUTE_MS), 1, silent),
            slot,
            now
        ));
        assert!(backup_is_due(
            &state(None, Some(now - 15 * MINUTE_MS), 1, silent),
            slot,
            now
        ));
        assert!(!backup_is_due(
            &state(None, Some(now - 29 * MINUTE_MS), 2, silent),
            slot,
            now
        ));
        let locked = Some(ErrorKind::Protected);
        assert!(!backup_is_due(
            &state(None, Some(now - 10 * 60 * MINUTE_MS), 1, locked),
            slot,
            now
        ));
        assert!(backup_is_due(
            &state(None, Some(now - DAY_MS), 40, silent),
            slot,
            now
        ));
    }
}
