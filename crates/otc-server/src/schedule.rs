//! Backs up devices every day and whenever their program changes.

use std::{collections::HashSet, sync::Arc, time::Duration};

use jiff::{ToSpan, ZonedDateTime, civil::Time};
use otc_core::{Access, Condition, Driver, ErrorKind, Function};
use otc_store::{
    BackupPolicy, BackupState, Device, Reason, backup_state, backup_states, devices, note_check,
    now_ms, statuses,
};

use crate::{App, error::ApiResult, jobs};

const MINUTE_MS: i64 = 60 * 1000;
const DAY_MS: i64 = 24 * 60 * MINUTE_MS;

pub fn can(driver: &dyn Driver, function: Function) -> bool {
    driver
        .info()
        .capabilities
        .iter()
        .any(|c| c.function == function && c.access == Access::Automatic)
}

pub async fn run(app: App) {
    let mut tick = tokio::time::interval(Duration::from_secs(15));
    loop {
        tick.tick().await;
        if let Err(e) = round(&app).await {
            tracing::error!("automatic backup: {} {}", e.code, e.detail);
        }
    }
}

async fn round(app: &App) -> ApiResult<()> {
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
    let online: HashSet<_> = answers
        .into_iter()
        .filter(|s| s.condition != Condition::Offline && s.last_seen.is_some())
        .map(|s| s.device_id)
        .collect();
    let slot = last_daily(&ZonedDateTime::now(), policy.daily_at);
    for d in list.iter().filter(|d| online.contains(&d.id)) {
        let Some(driver) = d.driver.as_deref().and_then(otc_drivers::by_id) else {
            continue;
        };
        let Some(state) = states.iter().find(|s| s.device_id == d.id) else {
            continue;
        };
        if !state.automatic || !can(&*driver, Function::ProgramRead) || app.jobs.is_active(&d.id) {
            continue;
        }
        if backup_is_due(state, slot, now_ms()) {
            jobs::start_backup(app, &d.id, Reason::Schedule, "", "").await?;
        } else if state.fingerprint.is_some()
            && state
                .checked_at
                .is_none_or(|t| now_ms() - t >= i64::from(policy.check_minutes) * MINUTE_MS)
        {
            tokio::spawn(look(app.clone(), driver, d.clone()));
        }
    }
    Ok(())
}

/// The latest moment at which the daily backup was due, in milliseconds.
fn last_daily(now: &ZonedDateTime, minutes: u16) -> i64 {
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

/// Compares the device with the last backup without reading the whole program.
async fn look(app: App, driver: Arc<dyn Driver>, d: Device) {
    let lock = app.monitor.lock(&d.id);
    let Ok(guard) = lock.try_lock() else {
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
    let (Ok(Some(known)), Ok((_, ep))) = (known, app.endpoint(&d).await) else {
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
