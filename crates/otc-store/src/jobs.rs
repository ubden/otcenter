use otc_core::ErrorKind;
use rusqlite::{Connection, Row, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    StoreResult, now_ms,
    status::{enum_from, enum_text},
    versions::Reason,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum JobKind {
    Backup,
    /// Copies a memory card into an image.
    CardRead,
    /// Writes an image to a memory card.
    CardWrite,
    /// Receives an image that was made with another program.
    CardUpload,
    /// Loads a stored program into a board.
    Load,
    /// Brings a second copy up to date.
    Copy,
    /// Reads older files of a second copy again.
    CopyCheck,
    /// Fetches recipes and logs of a panel. Not a backup.
    Data,
    /// Writes a stored program back into its device.
    Restore,
    /// Has a program on another computer make an image of that computer.
    ComputerImage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum JobState {
    Queued,
    Running,
    Done,
    Failed,
}

/// Work that takes longer than a request.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Job {
    pub id: String,
    pub kind: JobKind,
    pub device_id: Option<String>,
    pub reason: Reason,
    /// Empty when OTCenter started it by itself.
    pub actor: String,
    pub state: JobState,
    /// Megabytes for a memory card and a second copy, bytes while a board fetches its program.
    pub done: u32,
    pub total: u32,
    /// What is being worked on, such as a block name. For a memory card one of `check_image`,
    /// `save_current`, `read`, `write` and `verify`; for a load one of `fetching`, `ready`,
    /// `restarting` and `confirming`; for a second copy one of `connect`, `look`, `programs`,
    /// `history`, `database`, `images`, `screens` and `check`. For the files of a panel its name.
    pub step: String,
    pub error_kind: Option<ErrorKind>,
    pub error_text: Option<String>,
    /// For a backup: `version` (id) and `number`, or `unchanged: true`. For a memory card:
    /// `CardWork`. For a load: `LoadWork`. For a second copy: `CopyWork`. For the files of a
    /// panel: `DataWork`.
    pub result: serde_json::Value,
    pub created_at: i64,
    pub finished_at: Option<i64>,
}

const KEEP: i64 = 2000;

pub fn save_job(c: &Connection, j: &Job) -> StoreResult<()> {
    c.execute(
        "INSERT INTO job (id, kind, device_id, reason, actor, state, done, total, step, error_kind, error_text, result,
                          created_at, finished_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
         ON CONFLICT (id) DO UPDATE SET state = excluded.state, done = excluded.done, total = excluded.total,
                step = excluded.step, error_kind = excluded.error_kind, error_text = excluded.error_text,
                result = excluded.result, finished_at = excluded.finished_at",
        params![
            j.id,
            enum_text(&j.kind)?,
            j.device_id,
            enum_text(&j.reason)?,
            j.actor,
            enum_text(&j.state)?,
            j.done,
            j.total,
            j.step,
            j.error_kind.as_ref().map(enum_text).transpose()?,
            j.error_text,
            j.result.to_string(),
            j.created_at,
            j.finished_at
        ],
    )?;
    Ok(())
}

fn row(r: &Row) -> rusqlite::Result<Job> {
    Ok(Job {
        id: r.get(0)?,
        kind: enum_from(r.get(1)?)?,
        device_id: r.get(2)?,
        reason: enum_from(r.get(3)?)?,
        actor: r.get(4)?,
        state: enum_from(r.get(5)?)?,
        done: r.get(6)?,
        total: r.get(7)?,
        step: r.get(8)?,
        error_kind: r.get::<_, Option<String>>(9)?.map(enum_from).transpose()?,
        error_text: r.get(10)?,
        result: serde_json::from_str(&r.get::<_, String>(11)?).unwrap_or_default(),
        created_at: r.get(12)?,
        finished_at: r.get(13)?,
    })
}

const COLUMNS: &str = "id, kind, device_id, reason, actor, state, done, total, step, error_kind, error_text, result, \
                       created_at, finished_at";

/// The newest backups, files of panels, second copies and other work. A copy that takes hours, or a card that
/// was left half written, must not disappear behind the nightly backups of a large plant.
pub fn jobs(c: &Connection, limit: u32) -> StoreResult<Vec<Job>> {
    let newest = |test: &str| {
        format!(
            "SELECT id FROM (SELECT id FROM job WHERE {test} ORDER BY created_at DESC, id DESC LIMIT ?1)"
        )
    };
    let mut q = c.prepare_cached(&format!(
        "SELECT {COLUMNS} FROM job WHERE id IN ({} UNION ALL {} UNION ALL {} UNION ALL {}) ORDER BY created_at DESC, id DESC",
        newest("kind = 'backup'"),
        newest("kind IN ('copy', 'copy_check')"),
        newest("kind = 'data'"),
        newest("kind NOT IN ('backup', 'copy', 'copy_check', 'data')"),
    ))?;
    Ok(q.query_map([limit], row)?.collect::<Result<_, _>>()?)
}

/// `error_text` of work that ended with the server.
pub const INTERRUPTED: &str = "interrupted";

/// Work of these kinds that ended with the server and not by itself.
pub fn interrupted_jobs(c: &Connection, kinds: &[JobKind]) -> StoreResult<Vec<Job>> {
    let mut q = c.prepare(&format!("SELECT {COLUMNS} FROM job WHERE error_text = ?1"))?;
    let mut jobs = q
        .query_map([INTERRUPTED], row)?
        .collect::<Result<Vec<_>, rusqlite::Error>>()?;
    jobs.retain(|j| kinds.contains(&j.kind));
    Ok(jobs)
}

/// Closes jobs that a stopped server left open, and forgets very old ones.
pub fn close_interrupted_jobs(c: &Connection) -> StoreResult<()> {
    c.execute(
        "UPDATE job SET state = 'failed', error_text = ?2, finished_at = ?1
         WHERE state IN ('queued', 'running')",
        params![now_ms(), INTERRUPTED],
    )?;
    c.execute(
        "DELETE FROM job WHERE id IN (SELECT id FROM job ORDER BY created_at DESC LIMIT -1 OFFSET ?1)",
        [KEEP],
    )?;
    Ok(())
}
