use otc_core::{Condition, Diagnostic, ErrorKind, Identity, Metric, RunMode, Severity, Text};
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use ts_rs::TS;

use crate::{StoreError, StoreResult};

/// A fault or a warning whose end nobody has seen yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Standing {
    pub code: String,
    pub text: Text,
    pub since: i64,
}

/// What was told about a device and has not ended as far as anybody knows. It outlasts the
/// time in which the device is not heard.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct Told {
    pub faults: Vec<Standing>,
    pub warnings: Vec<Standing>,
    /// The last one that was known.
    pub mode: RunMode,
}

impl Told {
    /// For a state that was stored before anybody kept this.
    fn of(condition: Condition, mode: RunMode, found: &[Diagnostic], since: i64) -> Self {
        let told = |wanted: Condition, severity: Severity| {
            let fits = |d: &&Diagnostic| condition == wanted && d.severity == severity;
            let standing = |d: &Diagnostic| Standing {
                code: d.code.clone(),
                text: d.text.clone(),
                since,
            };
            found.iter().filter(fits).map(standing).collect()
        };
        Self {
            faults: told(Condition::Fault, Severity::Fault),
            warnings: told(Condition::Warning, Severity::Warning),
            mode,
        }
    }
}

/// Latest known state of a device.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DeviceStatus {
    pub device_id: String,
    pub condition: Condition,
    pub mode: RunMode,
    pub latency_ms: Option<u32>,
    pub error_kind: Option<ErrorKind>,
    /// Technical detail in English, shown below the translated error.
    pub error_text: Option<String>,
    pub identity: Option<Identity>,
    pub diagnostics: Vec<Diagnostic>,
    pub metrics: Vec<Metric>,
    pub checked_at: i64,
    /// Last time the device answered.
    pub last_seen: Option<i64>,
    /// When the current condition began.
    pub since: i64,
    pub told: Told,
}

/// Unit enum variants as the plain text SQLite stores.
pub(crate) fn enum_text<T: Serialize>(v: &T) -> StoreResult<String> {
    match serde_json::to_value(v)? {
        serde_json::Value::String(s) => Ok(s),
        _ => Err(StoreError::Invalid("enum")),
    }
}

pub(crate) fn enum_from<T: DeserializeOwned>(s: String) -> rusqlite::Result<T> {
    serde_json::from_value(serde_json::Value::String(s)).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e))
    })
}

pub(crate) fn json<T: DeserializeOwned>(s: String) -> rusqlite::Result<T> {
    serde_json::from_str(&s).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e))
    })
}

const COLUMNS: &str = "device_id, condition, mode, latency_ms, error_kind, error_text, identity, diagnostics, metrics, \
                       checked_at, last_seen, since, told";

fn row(r: &Row) -> rusqlite::Result<DeviceStatus> {
    let condition = enum_from(r.get(1)?)?;
    let mode = enum_from(r.get(2)?)?;
    let diagnostics: Vec<_> = json(r.get(7)?)?;
    let since = r.get(11)?;
    let told: Option<String> = r.get(12)?;
    // One row in a form that nobody knows must not hide the state of all devices.
    let told = told.and_then(|told| json(told).ok());
    Ok(DeviceStatus {
        told: told.unwrap_or_else(|| Told::of(condition, mode, &diagnostics, since)),
        device_id: r.get(0)?,
        condition,
        mode,
        latency_ms: r.get(3)?,
        error_kind: r.get::<_, Option<String>>(4)?.map(enum_from).transpose()?,
        error_text: r.get(5)?,
        identity: r.get::<_, Option<String>>(6)?.map(json).transpose()?,
        diagnostics,
        metrics: json(r.get(8)?)?,
        checked_at: r.get(9)?,
        last_seen: r.get(10)?,
        since,
    })
}

pub fn statuses(c: &Connection) -> StoreResult<Vec<DeviceStatus>> {
    let mut q = c.prepare_cached(&format!("SELECT {COLUMNS} FROM device_status"))?;
    Ok(q.query_map([], row)?.collect::<Result<_, _>>()?)
}

pub fn status(c: &Connection, device_id: &str) -> StoreResult<Option<DeviceStatus>> {
    Ok(c.query_row(
        &format!("SELECT {COLUMNS} FROM device_status WHERE device_id = ?1"),
        [device_id],
        row,
    )
    .optional()?)
}

/// The device is asked again who it is at the next check. For a change that OTCenter made
/// itself, and that is therefore no news.
pub fn forget_identity(c: &Connection, device_id: &str) -> StoreResult<()> {
    c.execute(
        "UPDATE device_status SET identity = NULL WHERE device_id = ?1",
        [device_id],
    )?;
    Ok(())
}

/// From now on something else answers for this device, so nothing that was found before says
/// anything about it. The identity stays: it shows whether it is still the same device.
pub fn forget_findings(c: &Connection, device_id: &str) -> StoreResult<()> {
    c.execute(
        "UPDATE device_status SET condition = 'unknown', mode = 'unknown', latency_ms = NULL,
             error_kind = NULL, error_text = NULL, diagnostics = '[]', metrics = '[]',
             since = ?2, told = '{}' WHERE device_id = ?1",
        params![device_id, crate::now_ms()],
    )?;
    Ok(())
}

/// Stores the state and one history point. Call it in one transaction with the events that
/// tell about it: what is noted as told has to be told.
pub fn save_status(c: &Connection, s: &DeviceStatus) -> StoreResult<()> {
    c.execute(
        &format!("INSERT OR REPLACE INTO device_status ({COLUMNS}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)"),
        params![
            s.device_id,
            enum_text(&s.condition)?,
            enum_text(&s.mode)?,
            s.latency_ms,
            s.error_kind.map(|k| enum_text(&k)).transpose()?,
            s.error_text,
            s.identity.as_ref().map(serde_json::to_string).transpose()?,
            serde_json::to_string(&s.diagnostics)?,
            serde_json::to_string(&s.metrics)?,
            s.checked_at,
            s.last_seen,
            s.since,
            serde_json::to_string(&s.told)?
        ],
    )?;
    c.execute(
        "INSERT OR REPLACE INTO sample (device_id, at, condition, latency_ms) VALUES (?1, ?2, ?3, ?4)",
        params![s.device_id, s.checked_at, enum_text(&s.condition)?, s.latency_ms],
    )?;
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Sample {
    pub at: i64,
    pub condition: Condition,
    pub latency_ms: Option<u32>,
}

pub fn samples(c: &Connection, device_id: &str, from: i64) -> StoreResult<Vec<Sample>> {
    let mut q = c.prepare_cached("SELECT at, condition, latency_ms FROM sample WHERE device_id = ?1 AND at >= ?2 ORDER BY at")?;
    let rows = q.query_map(params![device_id, from], |r| {
        Ok(Sample {
            at: r.get(0)?,
            condition: enum_from(r.get(1)?)?,
            latency_ms: r.get(2)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn prune_samples(c: &Connection, before: i64) -> StoreResult<usize> {
    Ok(c.execute("DELETE FROM sample WHERE at < ?1", [before])?)
}
