//! How screens are reached, who looked at them and what a check found.

use otc_core::ScreenMethod;
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    StoreError, StoreResult, Vault, device, new_id, now_ms, setting,
    status::{enum_from, enum_text},
};

/// Rules for all screens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ScreenPolicy {
    /// A controller who does nothing for this long loses the session.
    pub idle_minutes: u32,
    /// Keep a recording of every session with control.
    pub record: bool,
    /// Days after which recordings are deleted.
    pub keep_days: u32,
}

impl Default for ScreenPolicy {
    fn default() -> Self {
        Self {
            idle_minutes: 10,
            record: true,
            keep_days: 30,
        }
    }
}

impl ScreenPolicy {
    pub const KEY: &str = "screen_policy";

    pub fn load(c: &Connection) -> StoreResult<Self> {
        Ok(setting(c, Self::KEY)?.unwrap_or_default())
    }

    pub fn validate(&self) -> StoreResult<()> {
        if !(1..=240).contains(&self.idle_minutes) {
            return Err(StoreError::Invalid("idle_minutes"));
        }
        if !(1..=3650).contains(&self.keep_days) {
            return Err(StoreError::Invalid("keep_days"));
        }
        Ok(())
    }
}

/// How to reach the screen of one device.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct ScreenSettings {
    pub method: ScreenMethod,
    /// Empty means the address of the device.
    pub host: String,
    pub port: Option<u16>,
    /// Page on which the panel shows its screen itself.
    pub url: String,
    /// Connections the panel accepts at the same time.
    pub seats: u32,
    pub has_view_password: bool,
    pub has_control_password: bool,
    #[serde(skip)]
    #[ts(skip)]
    pub view_secret: Option<String>,
    #[serde(skip)]
    #[ts(skip)]
    pub control_secret: Option<String>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct ScreenInput {
    pub method: ScreenMethod,
    #[serde(default)]
    pub host: String,
    pub port: Option<u16>,
    #[serde(default)]
    pub url: String,
    pub seats: u32,
    /// `null` keeps the stored password, an empty text removes it.
    pub view_password: Option<String>,
    pub control_password: Option<String>,
}

pub fn screen_settings(c: &Connection, device_id: &str) -> StoreResult<Option<ScreenSettings>> {
    Ok(c.query_row(
        "SELECT method, host, port, url, seats, view_secret, control_secret FROM screen WHERE device_id = ?1",
        [device_id],
        |r| {
            let (view, control): (Option<String>, Option<String>) = (r.get(5)?, r.get(6)?);
            Ok(ScreenSettings {
                method: enum_from(r.get(0)?)?,
                host: r.get(1)?,
                port: r.get(2)?,
                url: r.get(3)?,
                seats: r.get(4)?,
                has_view_password: view.is_some(),
                has_control_password: control.is_some(),
                view_secret: view,
                control_secret: control,
            })
        },
    )
    .optional()?)
}

pub fn set_screen(
    c: &mut Connection,
    vault: &Vault,
    device_id: &str,
    s: &ScreenInput,
) -> StoreResult<()> {
    let host = s.host.trim();
    if !host
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || ".-:_".contains(c))
        || host.len() > 253
    {
        return Err(StoreError::Invalid("host"));
    }
    let url = s.url.trim();
    // It becomes a link, so nothing but a web address may stand there.
    if !url.is_empty()
        && (!(url.starts_with("http://") || url.starts_with("https://"))
            || url.chars().any(|c| c.is_whitespace() || c.is_control()))
    {
        return Err(StoreError::Invalid("url"));
    }
    if s.port == Some(0) {
        return Err(StoreError::Invalid("screen_port"));
    }
    if !(1..=32).contains(&s.seats) {
        return Err(StoreError::Invalid("seats"));
    }
    let tx = c.transaction()?;
    device(&tx, device_id)?;
    let old = screen_settings(&tx, device_id)?;
    let (old_view, old_control) = old
        .map(|o| (o.view_secret, o.control_secret))
        .unwrap_or_default();
    let keep = |new: &Option<String>, old: &Option<String>| match new.as_deref() {
        None => Ok(old.clone()),
        Some("") => Ok(None),
        Some(p) => vault.put(&tx, p).map(Some),
    };
    let view = keep(&s.view_password, &old_view)?;
    let control = keep(&s.control_password, &old_control)?;
    tx.execute(
        "INSERT INTO screen (device_id, method, host, port, url, seats, view_secret, control_secret)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT (device_id) DO UPDATE SET method = excluded.method, host = excluded.host, port = excluded.port,
                url = excluded.url, seats = excluded.seats, view_secret = excluded.view_secret,
                control_secret = excluded.control_secret",
        params![device_id, enum_text(&s.method)?, host, s.port, url, s.seats, view, control],
    )?;
    for (old, new) in [(old_view, view), (old_control, control)] {
        if old != new
            && let Some(old) = old
        {
            tx.execute("DELETE FROM secret WHERE id = ?1", [old])?;
        }
    }
    // What was found under the old settings says nothing about the new ones.
    tx.execute("DELETE FROM screen_check WHERE device_id = ?1", [device_id])?;
    tx.commit()?;
    Ok(())
}

/// Back to the values of the library.
pub fn reset_screen(c: &Connection, device_id: &str) -> StoreResult<()> {
    device(c, device_id)?;
    c.execute("DELETE FROM screen WHERE device_id = ?1", [device_id])?;
    c.execute("DELETE FROM screen_check WHERE device_id = ?1", [device_id])?;
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ScreenFinding {
    /// The login worked.
    Ready,
    /// It worked without a password, so everybody in the network can do the same.
    Open,
    /// The device has no address.
    NoAddress,
    /// The device does not answer in any way.
    Offline,
    /// The device is there and refuses the port: the server on the panel is switched off.
    Off,
    /// The device is there but the port stays silent, as behind a firewall.
    Blocked,
    /// Nothing on this port, but a VNC server on the one in `port`.
    OtherPort,
    /// The port is open but nobody speaks, as when the only place is taken.
    Silent,
    NotVnc,
    PasswordNeeded,
    WrongPassword,
    /// The panel insists on a kind of encryption that OTCenter does not speak.
    Encrypted,
    /// The panel turned the connection down, usually because the place is taken.
    Refused,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct ScreenCheck {
    pub at: i64,
    pub finding: ScreenFinding,
    /// Technical, in English.
    pub detail: String,
    pub port: u16,
}

pub fn screen_check(c: &Connection, device_id: &str) -> StoreResult<Option<ScreenCheck>> {
    Ok(c.query_row(
        "SELECT at, finding, detail, port FROM screen_check WHERE device_id = ?1",
        [device_id],
        |r| {
            Ok(ScreenCheck {
                at: r.get(0)?,
                finding: enum_from(r.get(1)?)?,
                detail: r.get(2)?,
                port: r.get(3)?,
            })
        },
    )
    .optional()?)
}

pub fn save_screen_check(c: &Connection, device_id: &str, k: &ScreenCheck) -> StoreResult<()> {
    c.execute(
        "INSERT INTO screen_check (device_id, at, finding, detail, port) VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT (device_id) DO UPDATE SET at = excluded.at, finding = excluded.finding,
                detail = excluded.detail, port = excluded.port",
        params![device_id, k.at, enum_text(&k.finding)?, k.detail, k.port],
    )?;
    Ok(())
}

/// Why a session ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ScreenEnding {
    /// The user closed the window.
    Left,
    /// The panel closed the connection.
    Panel,
    Idle,
    /// Another user ended it.
    Stopped,
    /// The user signed out or lost the right.
    SignedOut,
    /// The browser sent something it may not send.
    Misuse,
    /// The server was stopped.
    Interrupted,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct ScreenSession {
    pub id: String,
    pub device_id: String,
    pub user: String,
    pub control: bool,
    pub reason: String,
    pub started_at: i64,
    pub ended_at: Option<i64>,
    pub ending: Option<ScreenEnding>,
    /// Size of the recording in bytes.
    pub recording: Option<i64>,
}

const COLUMNS: &str =
    "id, device_id, user, control, reason, started_at, ended_at, ending, recording";

fn row(r: &Row) -> rusqlite::Result<ScreenSession> {
    Ok(ScreenSession {
        id: r.get(0)?,
        device_id: r.get(1)?,
        user: r.get(2)?,
        control: r.get(3)?,
        reason: r.get(4)?,
        started_at: r.get(5)?,
        ended_at: r.get(6)?,
        ending: r.get::<_, Option<String>>(7)?.map(enum_from).transpose()?,
        recording: r.get(8)?,
    })
}

pub fn screen_sessions(
    c: &Connection,
    device_id: &str,
    limit: u32,
) -> StoreResult<Vec<ScreenSession>> {
    let mut q = c.prepare_cached(&format!(
        "SELECT {COLUMNS} FROM screen_session WHERE device_id = ?1 ORDER BY started_at DESC, id DESC LIMIT ?2"
    ))?;
    Ok(q.query_map(params![device_id, limit], row)?
        .collect::<Result<_, _>>()?)
}

pub fn screen_session(c: &Connection, id: &str) -> StoreResult<ScreenSession> {
    c.query_row(
        &format!("SELECT {COLUMNS} FROM screen_session WHERE id = ?1"),
        [id],
        row,
    )
    .optional()?
    .ok_or(StoreError::NotFound("screen_session"))
}

pub fn start_screen_session(
    c: &Connection,
    device_id: &str,
    user: &str,
    control: bool,
    reason: &str,
) -> StoreResult<ScreenSession> {
    let id = new_id();
    c.execute(
        "INSERT INTO screen_session (id, device_id, user, control, reason, started_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![id, device_id, user, control, reason, now_ms()],
    )?;
    screen_session(c, &id)
}

/// Size and SHA-256 of a finished recording. No hash when it could not be read just then.
pub type Recorded = (u64, Option<String>);

pub fn end_screen_session(
    c: &Connection,
    id: &str,
    ending: ScreenEnding,
    recorded: Option<&Recorded>,
) -> StoreResult<()> {
    c.execute(
        "UPDATE screen_session SET ended_at = ?2, ending = ?3, recording = ?4, recording_sha256 = ?5
         WHERE id = ?1",
        params![
            id,
            now_ms(),
            enum_text(&ending)?,
            recorded.map(|r| r.0 as i64),
            recorded.and_then(|r| r.1.as_deref())
        ],
    )?;
    Ok(())
}

/// Ids of the sessions that have not ended, such as those that a stopped server left open.
pub fn open_screens(c: &Connection) -> StoreResult<Vec<String>> {
    let mut q = c.prepare("SELECT id FROM screen_session WHERE ended_at IS NULL")?;
    Ok(q.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?)
}

/// Ids whose recording is still wanted; the others are forgotten in the same step.
pub fn expire_recordings(c: &Connection, before: i64) -> StoreResult<Vec<String>> {
    c.execute(
        "UPDATE screen_session SET recording = NULL WHERE recording IS NOT NULL AND started_at < ?1",
        [before],
    )?;
    let mut q =
        c.prepare("SELECT id FROM screen_session WHERE recording IS NOT NULL OR ended_at IS NULL")?;
    Ok(q.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?)
}
