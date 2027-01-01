use otc_core::bridge::{Purpose, ToolOffer};
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    StoreError, StoreResult,
    areas::clean_name,
    new_id, now_ms,
    status::{enum_from, enum_text},
    users::{new_token, token_hash},
    versions::check_path,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum WatchState {
    New,
    Ok,
    /// Files are still changing or open in another program.
    Waiting,
    Error,
}

/// A project folder or file whose changes become versions.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Watch {
    pub id: String,
    pub device_id: String,
    /// `null` when the server reaches the folder itself.
    pub bridge_id: Option<String>,
    pub path: String,
    /// Such as `*.L5X;*.ACD`; empty takes every file.
    pub pattern: String,
    /// The program on the computer of the bridge that turns the files into open formats.
    /// Empty for none.
    pub tool: String,
    /// First folder of its files inside a version.
    pub prefix: String,
    pub state: WatchState,
    pub detail: String,
    pub checked_at: Option<i64>,
    /// Last time a change was stored.
    pub changed_at: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct WatchInput {
    pub bridge_id: Option<String>,
    pub path: String,
    #[serde(default)]
    pub pattern: String,
    #[serde(default)]
    pub tool: String,
}

const COLUMNS: &str = "id, device_id, bridge_id, path, pattern, prefix, state, detail, \
                       checked_at, changed_at, tool";

fn row(r: &Row) -> rusqlite::Result<Watch> {
    Ok(Watch {
        id: r.get(0)?,
        device_id: r.get(1)?,
        bridge_id: r.get(2)?,
        path: r.get(3)?,
        pattern: r.get(4)?,
        prefix: r.get(5)?,
        state: enum_from(r.get(6)?)?,
        detail: r.get(7)?,
        checked_at: r.get(8)?,
        changed_at: r.get(9)?,
        tool: r.get(10)?,
    })
}

pub fn watches(c: &Connection) -> StoreResult<Vec<Watch>> {
    let mut q = c.prepare_cached(&format!("SELECT {COLUMNS} FROM watch ORDER BY created_at"))?;
    Ok(q.query_map([], row)?.collect::<Result<_, _>>()?)
}

pub fn watch(c: &Connection, id: &str) -> StoreResult<Watch> {
    c.query_row(
        &format!("SELECT {COLUMNS} FROM watch WHERE id = ?1"),
        [id],
        row,
    )
    .optional()?
    .ok_or(StoreError::NotFound("watch"))
}

/// The last part of a path in either notation, made safe as a folder name.
fn prefix_of(path: &str) -> String {
    let last = path
        .trim_end_matches(['/', '\\'])
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or_default();
    let name: String = last
        .chars()
        .filter(|c| !c.is_control() && !"\\/:*?\"<>|".contains(*c))
        .collect();
    let name = name.trim_matches([' ', '.']).to_string();
    if name.is_empty() {
        "project".into()
    } else {
        name
    }
}

pub fn create_watch(c: &Connection, device_id: &str, w: &WatchInput) -> StoreResult<Watch> {
    crate::device(c, device_id)?;
    let path = w.path.trim();
    if path.is_empty() || path.len() > 1000 {
        return Err(StoreError::Invalid("path"));
    }
    let bridge = match &w.bridge_id {
        Some(b) => Some(bridge(c, b)?),
        None => None,
    };
    let is_offered = |b: Bridge| {
        b.tools
            .iter()
            .any(|t| t.name == w.tool.trim() && t.purpose == Purpose::Export)
    };
    if !w.tool.trim().is_empty() && !bridge.is_some_and(is_offered) {
        return Err(StoreError::Invalid("tool"));
    }
    let base = prefix_of(path);
    let taken: Vec<String> = watches(c)?
        .into_iter()
        .filter(|x| x.device_id == device_id)
        .map(|x| x.prefix.to_lowercase())
        .collect();
    let prefix = (1..)
        .map(|n| {
            if n == 1 {
                base.clone()
            } else {
                format!("{base} {n}")
            }
        })
        .find(|p| !taken.contains(&p.to_lowercase()))
        .unwrap_or_default();
    check_path(&prefix)?;
    let id = new_id();
    c.execute(
        "INSERT INTO watch (id, device_id, bridge_id, path, pattern, prefix, created_at, tool)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            id,
            device_id,
            w.bridge_id,
            path,
            w.pattern.trim(),
            prefix,
            now_ms(),
            w.tool.trim()
        ],
    )?;
    watch(c, &id)
}

pub fn delete_watch(c: &Connection, id: &str) -> StoreResult<()> {
    match c.execute("DELETE FROM watch WHERE id = ?1", [id])? {
        0 => Err(StoreError::NotFound("watch")),
        _ => Ok(()),
    }
}

pub fn set_watch_state(
    c: &Connection,
    id: &str,
    state: WatchState,
    detail: &str,
    changed: bool,
) -> StoreResult<()> {
    let now = now_ms();
    c.execute(
        "UPDATE watch SET state = ?2, detail = ?3, checked_at = ?4, changed_at = coalesce(?5, changed_at) WHERE id = ?1",
        params![id, enum_text(&state)?, detail, now, changed.then_some(now)],
    )?;
    Ok(())
}

/// The helper program on an engineering computer.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Bridge {
    pub id: String,
    pub name: String,
    pub created_at: i64,
    pub last_seen: Option<i64>,
    /// Name of the computer it runs on.
    pub host: String,
    pub version: String,
    /// Programs that its owner lets OTCenter start.
    pub tools: Vec<ToolOffer>,
}

const BRIDGE: &str = "SELECT id, name, created_at, last_seen, host, version, tools FROM bridge";

fn bridge_row(r: &Row) -> rusqlite::Result<Bridge> {
    Ok(Bridge {
        id: r.get(0)?,
        name: r.get(1)?,
        created_at: r.get(2)?,
        last_seen: r.get(3)?,
        host: r.get(4)?,
        version: r.get(5)?,
        tools: serde_json::from_str(&r.get::<_, String>(6)?).unwrap_or_default(),
    })
}

pub fn bridges(c: &Connection) -> StoreResult<Vec<Bridge>> {
    let mut q = c.prepare_cached(&format!("{BRIDGE} ORDER BY name"))?;
    Ok(q.query_map([], bridge_row)?.collect::<Result<_, _>>()?)
}

pub fn bridge(c: &Connection, id: &str) -> StoreResult<Bridge> {
    c.query_row(&format!("{BRIDGE} WHERE id = ?1"), [id], bridge_row)
        .optional()?
        .ok_or(StoreError::NotFound("bridge"))
}

/// Returns the bridge and its access key, which is shown once.
pub fn create_bridge(c: &Connection, name: &str) -> StoreResult<(Bridge, String)> {
    let (id, key) = (new_id(), new_token()?);
    c.execute(
        "INSERT INTO bridge (id, name, token_hash, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![id, clean_name(name)?, token_hash(&key), now_ms()],
    )?;
    Ok((bridge(c, &id)?, key))
}

pub fn delete_bridge(c: &Connection, id: &str) -> StoreResult<()> {
    match c.execute("DELETE FROM bridge WHERE id = ?1", [id])? {
        0 => Err(StoreError::NotFound("bridge")),
        _ => Ok(()),
    }
}

pub fn set_bridge_tools(c: &Connection, id: &str, tools: &[ToolOffer]) -> StoreResult<()> {
    let tools = serde_json::to_string(tools).map_err(|_| StoreError::Invalid("tool"))?;
    c.execute(
        "UPDATE bridge SET tools = ?2 WHERE id = ?1",
        params![id, tools],
    )?;
    Ok(())
}

/// The bridge this key belongs to; also notes that it was seen.
pub fn bridge_by_key(
    c: &Connection,
    key: &str,
    host: &str,
    version: &str,
) -> StoreResult<Option<Bridge>> {
    let found = c
        .query_row(
            &format!("{BRIDGE} WHERE token_hash = ?1"),
            [token_hash(key)],
            bridge_row,
        )
        .optional()?;
    if let Some(b) = &found {
        c.execute(
            "UPDATE bridge SET last_seen = ?2, host = ?3, version = ?4 WHERE id = ?1",
            params![b.id, now_ms(), host, version],
        )?;
    }
    Ok(found)
}
