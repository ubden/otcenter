use otc_core::Severity;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    StoreResult, now_ms,
    status::{enum_from, enum_text},
};

/// Something worth telling the operator. `kind` is a stable code the UI translates.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Event {
    pub id: i64,
    pub at: i64,
    pub device_id: Option<String>,
    pub kind: String,
    pub severity: Severity,
    pub data: serde_json::Value,
    pub acknowledged_by: Option<String>,
    pub acknowledged_at: Option<i64>,
}

pub fn add_event(
    c: &Connection,
    device_id: Option<&str>,
    kind: &str,
    severity: Severity,
    data: serde_json::Value,
) -> StoreResult<Event> {
    let at = now_ms();
    c.execute(
        "INSERT INTO event (at, device_id, kind, severity, data) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![at, device_id, kind, enum_text(&severity)?, data.to_string()],
    )?;
    Ok(Event {
        id: c.last_insert_rowid(),
        at,
        device_id: device_id.map(Into::into),
        kind: kind.into(),
        severity,
        data,
        acknowledged_by: None,
        acknowledged_at: None,
    })
}

/// The most that the first page brings along of what waits.
pub const MOST_WAITING: usize = 2000;

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct EventPage {
    /// Newest first. The next page continues before the last of them.
    pub events: Vec<Event>,
    /// Older than those and still waiting for a person, newest first. Only on the first page.
    pub waiting: Vec<Event>,
    /// Even older ones wait, but these are too many to send.
    pub cut: bool,
}

/// `before` continues a previous page.
pub fn event_page(
    c: &Connection,
    device_id: Option<&str>,
    before: Option<i64>,
    limit: u32,
) -> StoreResult<EventPage> {
    let events = events(c, device_id, before, limit)?;
    let mut waiting = vec![];
    if before.is_none() {
        let oldest = events.last().map(|e| e.id);
        waiting = select(c, WAITS, device_id, oldest, MOST_WAITING as u32 + 1)?;
    }
    let cut = waiting.len() > MOST_WAITING;
    waiting.truncate(MOST_WAITING);
    Ok(EventPage {
        events,
        waiting,
        cut,
    })
}

/// Newest first. `before` continues a previous page.
pub fn events(
    c: &Connection,
    device_id: Option<&str>,
    before: Option<i64>,
    limit: u32,
) -> StoreResult<Vec<Event>> {
    select(c, "TRUE", device_id, before, limit.min(500))
}

/// Nobody has said yet that they saw it. In the words of the index, which serves nothing else.
const WAITS: &str = "acknowledged_at IS NULL AND severity <> 'info'";

fn select(
    c: &Connection,
    which: &str,
    device_id: Option<&str>,
    before: Option<i64>,
    limit: u32,
) -> StoreResult<Vec<Event>> {
    let mut q = c.prepare_cached(&format!(
        "SELECT id, at, device_id, kind, severity, data, acknowledged_by, acknowledged_at FROM event
         WHERE {which} AND (?1 IS NULL OR device_id = ?1) AND (?2 IS NULL OR id < ?2)
         ORDER BY id DESC LIMIT ?3"
    ))?;
    let rows = q.query_map(params![device_id, before, limit], |r| {
        Ok(Event {
            id: r.get(0)?,
            at: r.get(1)?,
            device_id: r.get(2)?,
            kind: r.get(3)?,
            severity: enum_from(r.get(4)?)?,
            data: serde_json::from_str(&r.get::<_, String>(5)?).unwrap_or_default(),
            acknowledged_by: r.get(6)?,
            acknowledged_at: r.get(7)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Those that somebody else has acknowledged before keep that name. Answers how many were left.
pub fn acknowledge_events(c: &mut Connection, ids: &[i64], by: &str) -> StoreResult<usize> {
    let (tx, now) = (c.transaction()?, now_ms());
    let mut done = 0;
    {
        let mut one = tx.prepare(
            "UPDATE event SET acknowledged_by = ?2, acknowledged_at = ?3 WHERE id = ?1 AND acknowledged_at IS NULL",
        )?;
        for id in ids {
            done += one.execute(params![id, by, now])?;
        }
    }
    tx.commit()?;
    Ok(done)
}
