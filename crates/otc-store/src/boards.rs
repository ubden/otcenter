//! What has to be remembered about a board so that the right program reaches the right one.

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{StoreError, StoreResult, now_ms};

/// What a board ran when OTCenter last looked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RunningProgram {
    /// Version of the history that holds this program; `null` when none does.
    pub version: Option<String>,
    pub number: Option<u32>,
    /// What the board calls its program: a SHA-256. `null` when nobody knows what it runs,
    /// as after a load whose end was not seen.
    pub elf: Option<String>,
    pub at: i64,
}

/// Remembers the MAC address of the board of a device. The first one stays, and the answer is
/// the one that counts.
pub fn note_board(c: &Connection, device_id: &str, mac: &str) -> StoreResult<String> {
    c.execute(
        "INSERT INTO board (device_id, mac, seen_at) VALUES (?1, ?2, ?3) ON CONFLICT (device_id) DO NOTHING",
        params![device_id, mac, now_ms()],
    )?;
    board_mac(c, device_id)?.ok_or(StoreError::NotFound("board"))
}

pub fn board_mac(c: &Connection, device_id: &str) -> StoreResult<Option<String>> {
    let mut q = c.prepare_cached("SELECT mac FROM board WHERE device_id = ?1")?;
    Ok(q.query_row([device_id], |r| r.get(0)).optional()?)
}

pub fn running_program(c: &Connection, device_id: &str) -> StoreResult<Option<RunningProgram>> {
    let mut q = c.prepare_cached(
        "SELECT v.id, v.number, b.elf, b.seen_at FROM board b LEFT JOIN version v ON v.id = b.version_id
         WHERE b.device_id = ?1",
    )?;
    let row = q.query_row([device_id], |r| {
        Ok(RunningProgram {
            version: r.get(0)?,
            number: r.get(1)?,
            elf: r.get(2)?,
            at: r.get(3)?,
        })
    });
    Ok(row.optional()?)
}

/// After a load of our own the device holds another program on purpose. The next look is due at
/// once and takes note of it, and an earlier change that was still open is answered.
pub fn expect_new_program(c: &Connection, device_id: &str) -> StoreResult<()> {
    c.execute(
        "UPDATE device_backup SET fingerprint = NULL, changed_at = NULL, checked_at = NULL
         WHERE device_id = ?1",
        [device_id],
    )?;
    Ok(())
}

/// Notes what a known board runs now, with the version that holds it. `true` when that is news.
pub fn note_program(
    c: &Connection,
    device_id: &str,
    elf: Option<&str>,
    version: Option<&str>,
) -> StoreResult<bool> {
    let before = running_program(c, device_id)?.ok_or(StoreError::NotFound("board"))?;
    c.execute(
        "UPDATE board SET elf = ?2, version_id = ?3, seen_at = ?4 WHERE device_id = ?1",
        params![device_id, elf, version, now_ms()],
    )?;
    Ok((before.elf.as_deref(), before.version.as_deref()) != (elf, version))
}

/// The number for the next job of a board. It is higher than every one before, also when the
/// device was added anew or the database comes from an old backup: then the clock is ahead.
pub fn next_load_number(c: &Connection, device_id: &str) -> StoreResult<u64> {
    let number: Option<i64> = c
        .query_row(
            "UPDATE board SET load_number = max(load_number + 1, ?2) WHERE device_id = ?1 RETURNING load_number",
            params![device_id, now_ms() / 1000],
            |r| r.get(0),
        )
        .optional()?;
    let number = number.ok_or(StoreError::NotFound("board"))?;
    // Larger numbers do not survive every JSON reader, and no board takes them.
    let number = u64::try_from(number).ok().filter(|n| *n < 1 << 53);
    number.ok_or(StoreError::Invalid("load_number"))
}
