//! When second copies are made.

use std::time::Duration;

use jiff::ZonedDateTime;
use otc_core::Severity;
use otc_store::{CopyTarget, copy_targets, now_ms, past, raise_copy_alarm};
use serde_json::json;

use super::{Task, key_of, start};
use crate::{App, error::ApiResult, schedule::last_daily};

const MINUTE_MS: i64 = 60 * 1000;
const HOUR_MS: i64 = 60 * MINUTE_MS;
const DAY_MS: i64 = 24 * HOUR_MS;
/// New versions are gathered for so long.
const GATHER_MS: i64 = 10 * MINUTE_MS;
/// Reading older files again belongs to the quiet hours after the daily copy, as long as the
/// server runs then.
const QUIET_MS: i64 = 4 * HOUR_MS;

pub async fn run(app: App) {
    super::work::sweep(&app);
    let mut tick = tokio::time::interval(Duration::from_secs(15));
    loop {
        tick.tick().await;
        if let Err(e) = round(&app).await {
            tracing::error!("second copies: {} {}", e.code, e.detail);
        }
    }
}

async fn round(app: &App) -> ApiResult<()> {
    let (now, clock) = (now_ms(), ZonedDateTime::now());
    for t in app.db.run(|c| copy_targets(c)).await? {
        // Also while one is being made: it may never end.
        if t.is_late(now) && t.alarm_at.is_none() {
            alarm(app, &t).await?;
        }
        // After an update this has its turn all the same.
        if app.jobs.is_closed() || app.jobs.is_active(&key_of(&t.id)) {
            continue;
        }
        let task = due(&t, last_daily(&clock, t.daily_at), now);
        if task == Some(Task::Check) && was_put_off(app, &t.id) {
            continue;
        }
        if let Some(task) = task {
            start(app, &t.id, task, "").await?;
        }
    }
    Ok(())
}

async fn alarm(app: &App, t: &CopyTarget) -> ApiResult<()> {
    let id = t.id.clone();
    if app.db.run(move |c| raise_copy_alarm(c, &id)).await? {
        let data = json!({ "way": t.name, "target": t.id, "error": t.error_code, "detail": t.error_text, "since": t.done_at });
        app.event(None, "copy.lost", Severity::Warning, data)
            .await?;
    }
    Ok(())
}

fn was_put_off(app: &App, id: &str) -> bool {
    let day = Duration::from_millis(DAY_MS as u64);
    let put_off = app.copies.put_off.lock().unwrap();
    put_off.get(id).is_some_and(|at| at.elapsed() < day)
}

/// `slot` is the latest moment at which the daily copy was due.
fn due(t: &CopyTarget, slot: i64, now: i64) -> Option<Task> {
    // No pause is longer than a day, unless the clock was ahead when it began.
    let is_pause = |until: i64| now < until && until - now <= DAY_MS;
    if !t.enabled || is_pause(t.wait_until) {
        return None;
    }
    let full = past(t.full_at, now).is_none_or(|at| at < slot);
    let rested = past(t.tried_at, now).is_none_or(|at| now - at >= GATHER_MS);
    if full || t.error_code.is_some() || (t.waits && rested) {
        return Some(Task::Copy { full });
    }
    if is_pause(t.check_wait_until) {
        return None;
    }
    let week = 7 * DAY_MS;
    // Before the first complete check the file that was not read for the longest time counts.
    let read = past(t.checked_at, now).or(t.oldest_check)?;
    let age = past(Some(read), now).map_or(week, |at| now - at);
    let is_quiet = now - slot < QUIET_MS;
    (age >= week + DAY_MS || age >= week && is_quiet).then_some(Task::Check)
}

/// After a failure the pauses grow from five minutes to nearly three hours. Whoever stops a
/// copy has a reason; it goes on with the next daily one, or when somebody starts it.
pub fn wait_until(t: &CopyTarget, stopped: bool, now: i64) -> i64 {
    match stopped {
        true => last_daily(&ZonedDateTime::now(), t.daily_at) + DAY_MS,
        false => now + ((5 * MINUTE_MS) << t.failures.min(5)),
    }
}

/// After a check that could not be completed the pauses grow from an hour to most of a day. It
/// reads a large part of the target, and may fail at the same file each time.
pub fn check_again(t: &CopyTarget, now: i64) -> i64 {
    now + (HOUR_MS << t.check_failures.min(4))
}

#[cfg(test)]
mod tests {
    use otc_store::{CopyKind, CopyTargetInput, Db, Vault, save_copy_target};

    use super::*;

    fn target() -> CopyTarget {
        let dir = tempfile::tempdir().unwrap();
        let (db, vault) = (Db::in_memory().unwrap(), Vault::open(dir.path()).unwrap());
        let input = CopyTargetInput {
            name: "NAS".into(),
            kind: CopyKind::Folder,
            path: r"\\nas\yedek".into(),
            username: String::new(),
            password: None,
            images: false,
            screens: false,
            daily_at: 180,
            enabled: true,
        };
        db.run_blocking(|c| save_copy_target(c, &vault, None, &input))
            .unwrap()
    }

    #[test]
    fn a_copy_is_made_daily_and_after_new_versions() {
        let slot = 1000 * DAY_MS;
        let now = slot + HOUR_MS;
        let mut t = target();
        assert_eq!(
            due(&t, slot, now),
            Some(Task::Copy { full: true }),
            "the first one at once"
        );
        t.full_at = Some(slot + 1);
        t.done_at = Some(slot + 2);
        t.tried_at = t.done_at;
        t.waits = false;
        assert_eq!(due(&t, slot, now), None);
        assert_eq!(
            due(&t, slot + DAY_MS, now + DAY_MS),
            Some(Task::Copy { full: true })
        );

        t.waits = true;
        assert_eq!(due(&t, slot, now), Some(Task::Copy { full: false }));
        t.tried_at = Some(now - GATHER_MS + 1);
        assert_eq!(due(&t, slot, now), None, "others may follow");
        t.enabled = false;
        assert_eq!(due(&t, slot, now + DAY_MS), None);
    }

    #[test]
    fn older_files_are_read_once_a_week_in_quiet_hours() {
        let slot = 1000 * DAY_MS;
        let mut t = target();
        t.waits = false;
        t.full_at = Some(slot + 1);
        t.done_at = Some(slot + 1);
        t.tried_at = t.done_at;
        t.checked_at = Some(slot - 7 * DAY_MS);
        assert_eq!(due(&t, slot, slot + HOUR_MS), Some(Task::Check));
        assert_eq!(due(&t, slot, slot + 5 * HOUR_MS), None);
        t.checked_at = Some(slot - 8 * DAY_MS);
        assert_eq!(due(&t, slot, slot + 5 * HOUR_MS), Some(Task::Check));

        // The first one comes by itself as well, although a copy is made every day.
        t.checked_at = None;
        assert_eq!(due(&t, slot, slot + HOUR_MS), None, "nothing lies there");
        t.oldest_check = Some(slot - 8 * DAY_MS);
        assert_eq!(due(&t, slot, slot + HOUR_MS), Some(Task::Check));
        t.oldest_check = Some(slot - DAY_MS);
        assert_eq!(due(&t, slot, slot + HOUR_MS), None);
    }

    #[test]
    fn a_check_that_fails_has_pauses_of_its_own() {
        let slot = 1000 * DAY_MS;
        let now = slot + HOUR_MS;
        let mut t = target();
        t.waits = false;
        t.full_at = Some(slot + 1);
        t.tried_at = t.full_at;
        t.checked_at = Some(slot - 8 * DAY_MS);
        t.check_error_code = Some("copy_denied".into());
        t.check_wait_until = now + 1;
        assert_eq!(due(&t, slot, now), None, "a copy would not help");
        assert_eq!(due(&t, slot, now + 1), Some(Task::Check));
        t.waits = true;
        t.tried_at = None;
        assert_eq!(due(&t, slot, now), Some(Task::Copy { full: false }));
        let mut pauses = vec![];
        for failures in 0..7 {
            t.check_failures = failures;
            pauses.push(check_again(&t, 0) / HOUR_MS);
        }
        assert_eq!(pauses, [1, 2, 4, 8, 16, 16, 16]);
    }

    #[test]
    fn a_clock_that_was_ahead_stops_nothing() {
        let slot = 1000 * DAY_MS;
        let now = slot + HOUR_MS;
        let ahead = Some(now + 365 * DAY_MS);
        let mut t = target();
        t.waits = false;
        (t.full_at, t.done_at, t.tried_at) = (ahead, ahead, ahead);
        (t.checked_at, t.oldest_check) = (ahead, ahead);
        assert_eq!(due(&t, slot, now), Some(Task::Copy { full: true }));
        // That copy has put its own times right.
        (t.full_at, t.done_at) = (Some(slot + 1), Some(slot + 1));
        assert_eq!(due(&t, slot, now), Some(Task::Check));
        (t.checked_at, t.waits) = (Some(slot), true);
        assert_eq!(due(&t, slot, now), Some(Task::Copy { full: false }));

        t.error_code = Some("copy_unreachable".into());
        t.wait_until = now + 365 * DAY_MS;
        assert_eq!(due(&t, slot, now), Some(Task::Copy { full: false }));
        t.wait_until = now + DAY_MS;
        assert_eq!(due(&t, slot, now), None, "somebody has stopped it");
    }

    #[test]
    fn a_silent_target_is_tried_with_growing_pauses() {
        let mut t = target();
        let pause = |t: &CopyTarget| wait_until(t, false, 0) / MINUTE_MS;
        let mut pauses = vec![];
        for failures in 0..8 {
            t.failures = failures;
            pauses.push(pause(&t));
        }
        assert_eq!(pauses, [5, 10, 20, 40, 80, 160, 160, 160]);
        let now = 1000 * DAY_MS;
        t.error_code = Some("copy_unreachable".into());
        t.full_at = Some(now);
        t.wait_until = now + 1;
        assert_eq!(due(&t, now - 1, now), None);
        assert_eq!(due(&t, now - 1, now + 1), Some(Task::Copy { full: false }));
    }

    #[test]
    fn the_alarm_waits_for_a_day_of_attempts() {
        let mut t = target();
        t.done_at = Some(0);
        t.since = 0;
        assert!(
            !t.is_late(3 * DAY_MS),
            "the server was off and has not tried yet"
        );
        t.trying_since = Some(2 * DAY_MS);
        assert!(!t.is_late(3 * DAY_MS - 1), "it has just begun to try");
        assert!(t.is_late(3 * DAY_MS), "also without an error");
        t.trying_since = Some(0);
        assert!(!t.is_late(DAY_MS - 1));
        assert!(t.is_late(DAY_MS));
        t.since = DAY_MS;
        assert!(!t.is_late(DAY_MS), "it was only switched on now");
    }
}
