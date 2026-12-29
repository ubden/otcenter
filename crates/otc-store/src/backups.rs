use otc_core::{ErrorKind, Fingerprint};
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    StoreError, StoreResult, now_ms, setting,
    status::{enum_from, enum_text},
};

/// When devices are backed up without being asked. Applies to every device that has not
/// switched it off.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BackupPolicy {
    pub enabled: bool,
    /// Minutes after local midnight of the daily backup.
    pub daily_at: u16,
    /// Minutes between two looks for a changed program.
    pub check_minutes: u32,
}

impl Default for BackupPolicy {
    fn default() -> Self {
        Self {
            enabled: true,
            daily_at: 2 * 60,
            check_minutes: 10,
        }
    }
}

impl BackupPolicy {
    pub const KEY: &str = "backup_policy";

    pub fn load(c: &Connection) -> StoreResult<Self> {
        Ok(setting(c, Self::KEY)?.unwrap_or_default())
    }

    pub fn validate(&self) -> StoreResult<()> {
        if self.daily_at >= 24 * 60 {
            return Err(StoreError::Invalid("daily_at"));
        }
        if !(1..=24 * 60).contains(&self.check_minutes) {
            return Err(StoreError::Invalid("check_minutes"));
        }
        Ok(())
    }
}

/// How well a device is backed up.
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BackupState {
    pub device_id: String,
    pub automatic: bool,
    /// Last look for a changed program.
    pub checked_at: Option<i64>,
    /// Last time the whole program was read and stored or found unchanged.
    pub verified_at: Option<i64>,
    pub tried_at: Option<i64>,
    /// Failed attempts since the last success.
    pub failures: u32,
    pub error_kind: Option<ErrorKind>,
    pub error_text: Option<String>,
    pub device_version: Option<u32>,
    pub device_version_at: Option<i64>,
    pub project_version: Option<u32>,
    pub project_version_at: Option<i64>,
    pub watches: u32,
    #[serde(skip)]
    #[ts(skip)]
    pub fingerprint: Option<Fingerprint>,
}

const SELECT: &str = "SELECT d.id, coalesce(b.automatic, 1), b.checked_at, b.verified_at, b.tried_at, coalesce(b.failures, 0),
        b.error_kind, b.error_text, b.fingerprint, v.number, v.at, p.number, p.at,
        (SELECT count(*) FROM watch w WHERE w.device_id = d.id)
    FROM device d
    LEFT JOIN device_backup b ON b.device_id = d.id
    LEFT JOIN version v ON v.device_id = d.id AND v.number =
        (SELECT max(number) FROM version WHERE device_id = d.id AND stream = 'device')
    LEFT JOIN version p ON p.device_id = d.id AND p.number =
        (SELECT max(number) FROM version WHERE device_id = d.id AND stream = 'project')";

fn row(r: &Row) -> rusqlite::Result<BackupState> {
    Ok(BackupState {
        device_id: r.get(0)?,
        automatic: r.get(1)?,
        checked_at: r.get(2)?,
        verified_at: r.get(3)?,
        tried_at: r.get(4)?,
        failures: r.get(5)?,
        error_kind: r.get::<_, Option<String>>(6)?.map(enum_from).transpose()?,
        error_text: r.get(7)?,
        fingerprint: r
            .get::<_, Option<String>>(8)?
            .and_then(|s| serde_json::from_str(&s).ok()),
        device_version: r.get(9)?,
        device_version_at: r.get(10)?,
        project_version: r.get(11)?,
        project_version_at: r.get(12)?,
        watches: r.get(13)?,
    })
}

pub fn backup_states(c: &Connection) -> StoreResult<Vec<BackupState>> {
    let mut q = c.prepare_cached(SELECT)?;
    Ok(q.query_map([], row)?.collect::<Result<_, _>>()?)
}

pub fn backup_state(c: &Connection, device_id: &str) -> StoreResult<BackupState> {
    c.query_row(&format!("{SELECT} WHERE d.id = ?1"), [device_id], row)
        .optional()?
        .ok_or(StoreError::NotFound("device"))
}

fn ensure(c: &Connection, device_id: &str) -> StoreResult<()> {
    c.execute(
        "INSERT INTO device_backup (device_id) VALUES (?1) ON CONFLICT DO NOTHING",
        [device_id],
    )?;
    Ok(())
}

pub fn set_automatic(c: &Connection, device_id: &str, on: bool) -> StoreResult<()> {
    ensure(c, device_id)?;
    c.execute(
        "UPDATE device_backup SET automatic = ?2 WHERE device_id = ?1",
        params![device_id, on],
    )?;
    Ok(())
}

pub fn note_check(c: &Connection, device_id: &str) -> StoreResult<()> {
    ensure(c, device_id)?;
    c.execute(
        "UPDATE device_backup SET checked_at = ?2 WHERE device_id = ?1",
        params![device_id, now_ms()],
    )?;
    Ok(())
}

/// Makes the next round look at the device whatever the usual pause is.
pub fn check_soon(c: &Connection, device_id: &str) -> StoreResult<()> {
    ensure(c, device_id)?;
    c.execute(
        "UPDATE device_backup SET checked_at = NULL WHERE device_id = ?1",
        [device_id],
    )?;
    Ok(())
}

/// A complete reading succeeded; later looks compare with this fingerprint.
pub fn note_success(c: &Connection, device: &str, print: Option<&Fingerprint>) -> StoreResult<()> {
    ensure(c, device)?;
    c.execute(
        "UPDATE device_backup SET verified_at = ?2, tried_at = ?2, checked_at = ?2, failures = 0, fingerprint = ?3,
                error_kind = NULL, error_text = NULL
         WHERE device_id = ?1",
        params![device, now_ms(), print.map(serde_json::to_string).transpose()?],
    )?;
    Ok(())
}

/// Returns whether this failure is news: the first one, or another kind than before.
pub fn note_failure(
    c: &Connection,
    device: &str,
    kind: ErrorKind,
    text: &str,
) -> StoreResult<bool> {
    ensure(c, device)?;
    let before = backup_state(c, device)?.error_kind;
    c.execute(
        "UPDATE device_backup SET tried_at = ?2, failures = failures + 1, error_kind = ?3, error_text = ?4
         WHERE device_id = ?1",
        params![device, now_ms(), enum_text(&kind)?, text],
    )?;
    Ok(before != Some(kind))
}
