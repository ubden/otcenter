//! Second copies: where they lie, what has arrived there, and how the last ones went.

use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    StoreError, StoreResult, Vault, new_id, note_recovery, now_ms, set_setting, setting,
    status::{enum_from, enum_text},
    versions::Stream,
};

const HOUR_MS: i64 = 3_600_000;
/// Being without a good copy for so long is worth an alarm.
pub const COPY_ALARM_MS: i64 = 24 * HOUR_MS;

/// A stored moment, unless it lies ahead: then the clock was wrong when it was stored, and
/// nobody knows when that was.
pub fn past(at: Option<i64>, now: i64) -> Option<i64> {
    at.filter(|at| *at <= now)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CopyKind {
    /// Another disk, a USB disk, or a shared folder as `\\server\share\folder`.
    Folder,
    /// The same kind of folder. A person said what it stands for, which only the pictures and
    /// the advice depend on.
    Disk,
    Nas,
    Computer,
}

/// How a target stands, in one word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CopyState {
    /// Switched off, also after a restore on another computer.
    Off,
    /// No copy was completed yet, and none failed.
    New,
    /// Everything is there.
    Ok,
    /// There are newer versions, which follow within minutes.
    Waiting,
    /// The last attempt failed. The copy before is less than a day old.
    Failing,
    /// There has been no good copy for more than a day.
    Late,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CopyTarget {
    pub id: String,
    pub name: String,
    pub kind: CopyKind,
    pub path: String,
    /// Account on the other computer; empty for a disk of this one.
    pub username: String,
    pub has_password: bool,
    #[serde(skip)]
    #[ts(skip)]
    pub secret_id: Option<String>,
    /// Images of memory cards go along.
    pub images: bool,
    /// Recordings of screens go along.
    pub screens: bool,
    /// Minutes after local midnight.
    pub daily_at: u16,
    pub enabled: bool,
    pub state: CopyState,
    /// Something here has not reached it yet.
    #[serde(skip)]
    #[ts(skip)]
    pub waits: bool,
    #[serde(skip)]
    #[ts(skip)]
    pub since: i64,
    /// Last time that a person switched it on, and whether nothing was written there since.
    #[serde(skip)]
    #[ts(skip)]
    pub switched_on: i64,
    #[serde(skip)]
    #[ts(skip)]
    pub takes_over: bool,
    /// On the same physical disk as the backups, so it dies with them. `null` when nobody can tell.
    pub same_disk: Option<bool>,
    /// Bytes, as of the last attempt.
    pub free: Option<u64>,
    pub total: Option<u64>,
    pub tried_at: Option<i64>,
    /// Last complete copy.
    pub done_at: Option<i64>,
    #[serde(skip)]
    #[ts(skip)]
    pub shows_at: Option<i64>,
    #[serde(skip)]
    #[ts(skip)]
    pub full_at: Option<i64>,
    /// First attempt since the last complete copy.
    #[serde(skip)]
    #[ts(skip)]
    pub trying_since: Option<i64>,
    #[serde(skip)]
    #[ts(skip)]
    pub wanted_at: Option<i64>,
    /// After a failure or a stop it is not tried by itself before.
    pub wait_until: i64,
    /// Failed attempts since the last good copy.
    pub failures: u32,
    /// Translated like the code of an error of the API.
    pub error_code: Option<String>,
    pub error_text: Option<String>,
    #[serde(skip)]
    #[ts(skip)]
    pub alarm_at: Option<i64>,
    /// What lies there and was read back.
    pub files: u32,
    pub bytes: u64,
    /// Last time that older files were read again.
    pub checked_at: Option<i64>,
    /// The file that was not read for the longest time was read then.
    pub oldest_check: Option<i64>,
    /// Why the last look at older files could not be completed, apart from the copies.
    pub check_error_code: Option<String>,
    pub check_error_text: Option<String>,
    #[serde(skip)]
    #[ts(skip)]
    pub check_failures: u32,
    /// It does not begin by itself before.
    pub check_wait_until: i64,
    /// All damaged files that were ever found there, and how many of them were replaced.
    pub damaged: u32,
    pub repaired: u32,
    /// Files that are missing or damaged here and that no second copy has either.
    pub lost: u32,
    /// Versions that lie there completely, and those that have not arrived yet. Only counted
    /// by [`count_copied`].
    pub versions: u32,
    pub versions_open: u32,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct CopyTargetInput {
    pub name: String,
    pub kind: CopyKind,
    pub path: String,
    #[serde(default)]
    pub username: String,
    /// `null` keeps the stored password, an empty one removes it.
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub images: bool,
    #[serde(default)]
    pub screens: bool,
    pub daily_at: u16,
    pub enabled: bool,
}

impl CopyTargetInput {
    fn validate(&self) -> StoreResult<()> {
        if !(1..=100).contains(&self.name.trim().chars().count()) {
            return Err(StoreError::Invalid("name"));
        }
        if self.daily_at >= 24 * 60 {
            return Err(StoreError::Invalid("daily_at"));
        }
        Ok(())
    }
}

/// A file that was written to a target and read back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyFile {
    /// Below the folder of this installation, with `/`. The same as below the backup folder,
    /// or below the data folder for plans and recordings.
    pub path: String,
    pub size: u64,
    pub sha256: String,
}

/// A file that belongs to a copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyItem {
    pub path: String,
    pub size: u64,
    /// `None` when the database does not know it.
    pub sha256: Option<String>,
}

/// The newest version of a line, and the one whose history has reached the target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyHead {
    pub device_id: String,
    pub stream: Stream,
    pub number: u32,
    pub commit_id: String,
    pub there: Option<String>,
}

/// Which second copies hold a version or the image of a card completely.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Copied {
    /// A version or an image of a card.
    pub id: String,
    /// Ids of the targets; empty when there is no second copy yet.
    pub targets: Vec<String>,
}

pub fn object_path(sha256: &str) -> String {
    format!("objects/{}/{}/{sha256}", &sha256[..2], &sha256[2..4])
}

const OBJECT: &str =
    "'objects/' || substr(f.sha256, 1, 2) || '/' || substr(f.sha256, 3, 2) || '/' || f.sha256";

const SELECT: &str = "SELECT t.id, t.name, t.kind, t.path, t.username, t.secret_id, t.images, t.screens, t.daily_at,
        t.enabled, t.since, t.same_disk, t.free, t.total, t.tried_at, t.done_at, t.shows_at, t.full_at, t.wanted_at,
        t.wait_until, t.failures, t.error_code, t.error_text, t.alarm_at, t.checked_at, t.damaged, t.repaired, t.lost,
        (SELECT count(*) FROM copy_file f WHERE f.target_id = t.id),
        (SELECT coalesce(sum(size), 0) FROM copy_file f WHERE f.target_id = t.id),
        (SELECT min(checked_at) FROM copy_file f WHERE f.target_id = t.id),
        t.shows_at IS NULL OR coalesce(t.wanted_at > t.shows_at, 0)
            -- One with a time that is still to come would be new until then.
            OR EXISTS (SELECT 1 FROM version v WHERE v.at > t.shows_at - 1000 AND v.at <= unixepoch('subsec') * 1000)
            -- With lost files the rest is left to the daily copy, or it would be tried for ever.
            -- A version with a large history is stored long after it got its time.
            OR t.lost = 0 AND EXISTS (SELECT 1 FROM version v WHERE NOT EXISTS (SELECT 1 FROM copy_history h
                WHERE h.target_id = t.id AND h.device_id = v.device_id AND h.stream = v.stream AND h.number >= v.number))
            OR t.images AND t.lost = 0 AND EXISTS (SELECT 1 FROM card_image i WHERE NOT EXISTS (SELECT 1 FROM copy_file f
                WHERE f.target_id = t.id AND f.path = 'images/' || i.device_id || '/' || i.id || '.img'))
            -- A changed recipe goes at once, like a program. Logs wait for the daily copy.
            OR t.lost = 0 AND EXISTS (SELECT 1 FROM data_content d WHERE d.kind = 'recipe' AND NOT EXISTS (SELECT 1
                FROM copy_file f WHERE f.target_id = t.id AND f.path = 'objects/' || substr(d.sha256, 1, 2) || '/' ||
                    substr(d.sha256, 3, 2) || '/' || d.sha256)),
        t.switched_on, t.takes_over, t.trying_since,
        t.check_error_code, t.check_error_text, t.check_failures, t.check_wait_until
    FROM copy_target t";

fn row(r: &Row) -> rusqlite::Result<CopyTarget> {
    let bytes = |i| r.get::<_, Option<i64>>(i).map(|n| n.map(i64::unsigned_abs));
    let secret_id: Option<String> = r.get(5)?;
    let mut t = CopyTarget {
        id: r.get(0)?,
        name: r.get(1)?,
        kind: enum_from(r.get(2)?)?,
        path: r.get(3)?,
        username: r.get(4)?,
        has_password: secret_id.is_some(),
        secret_id,
        images: r.get(6)?,
        screens: r.get(7)?,
        daily_at: r.get(8)?,
        enabled: r.get(9)?,
        state: CopyState::Off,
        waits: r.get(31)?,
        since: r.get(10)?,
        switched_on: r.get(32)?,
        takes_over: r.get(33)?,
        same_disk: r.get(11)?,
        free: bytes(12)?,
        total: bytes(13)?,
        tried_at: r.get(14)?,
        done_at: r.get(15)?,
        shows_at: r.get(16)?,
        full_at: r.get(17)?,
        trying_since: r.get(34)?,
        wanted_at: r.get(18)?,
        wait_until: r.get(19)?,
        failures: r.get(20)?,
        error_code: r.get(21)?,
        error_text: r.get(22)?,
        alarm_at: r.get(23)?,
        checked_at: r.get(24)?,
        damaged: r.get(25)?,
        repaired: r.get(26)?,
        lost: r.get(27)?,
        files: r.get(28)?,
        bytes: bytes(29)?.unwrap_or_default(),
        oldest_check: r.get(30)?,
        check_error_code: r.get(35)?,
        check_error_text: r.get(36)?,
        check_failures: r.get(37)?,
        check_wait_until: r.get(38)?,
        versions: 0,
        versions_open: 0,
    };
    t.state = t.judge(now_ms());
    Ok(t)
}

impl CopyTarget {
    fn judge(&self, now: i64) -> CopyState {
        if !self.enabled {
            CopyState::Off
        } else if self.is_late(now) {
            CopyState::Late
        } else if self.error_code.is_some() {
            CopyState::Failing
        } else if self.done_at.is_none() {
            CopyState::New
        } else if self.waits {
            CopyState::Waiting
        } else {
            CopyState::Ok
        }
    }

    /// Nothing was completed for a day although it was tried all the time, whether the attempts
    /// failed, were cut off or never ended. A server that was switched off for a week first gets
    /// the chance to make a copy.
    pub fn is_late(&self, now: i64) -> bool {
        let good = past(self.done_at, now).max(past(Some(self.since), now));
        let is_old = |at: i64| now - at >= COPY_ALARM_MS;
        self.enabled
            && is_old(good.unwrap_or_default())
            && past(self.trying_since, now).is_some_and(is_old)
    }
}

pub fn copy_targets(c: &Connection) -> StoreResult<Vec<CopyTarget>> {
    let mut q = c.prepare_cached(&format!("{SELECT} ORDER BY t.name, t.id"))?;
    Ok(q.query_map([], row)?.collect::<Result<_, _>>()?)
}

pub fn copy_target(c: &Connection, id: &str) -> StoreResult<CopyTarget> {
    c.query_row(&format!("{SELECT} WHERE t.id = ?1"), [id], row)
        .optional()?
        .ok_or(StoreError::NotFound("copy target"))
}

/// Setting with the id of this one running installation.
const INSTANCE: &str = "instance";

/// An id that is made at its first use.
fn lasting_id(c: &Connection, key: &str) -> StoreResult<String> {
    if let Some(id) = setting(c, key)? {
        return Ok(id);
    }
    let id = new_id();
    set_setting(c, key, &id)?;
    Ok(id)
}

/// Name of the folder of this installation at every target.
pub fn installation_id(c: &Connection) -> StoreResult<String> {
    lasting_id(c, "installation")
}

/// Tells this running installation from others with the same [`installation_id`]: a restore keeps
/// that one and gets a new one of these.
pub fn instance_id(c: &Connection) -> StoreResult<String> {
    lasting_id(c, INSTANCE)
}

/// Creates a target, or changes the one with this id.
pub fn save_copy_target(
    c: &mut Connection,
    vault: &Vault,
    id: Option<&str>,
    input: &CopyTargetInput,
) -> StoreResult<CopyTarget> {
    input.validate()?;
    let tx = c.transaction()?;
    let old = id.map(|id| copy_target(&tx, id)).transpose()?;
    let old_secret = old.as_ref().and_then(|o| o.secret_id.clone());
    let secret = match input.password.as_deref() {
        None => old_secret.clone(),
        Some("") => None,
        Some(plain) => Some(vault.put(&tx, plain)?),
    };
    let (path, username) = (input.path.trim(), input.username.trim());
    let key = match &old {
        Some(o) => o.id.clone(),
        None => new_id(),
    };
    tx.execute(
        "INSERT INTO copy_target (id, name, kind, path, username, secret_id, images, screens, daily_at, enabled, since,
                switched_on, takes_over)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11, 1)
         ON CONFLICT (id) DO UPDATE SET name = excluded.name, kind = excluded.kind, path = excluded.path,
                username = excluded.username, secret_id = excluded.secret_id, images = excluded.images,
                screens = excluded.screens, daily_at = excluded.daily_at, enabled = excluded.enabled,
                since = CASE WHEN enabled < excluded.enabled THEN excluded.since ELSE since END,
                switched_on = CASE WHEN enabled < excluded.enabled THEN excluded.since ELSE switched_on END,
                takes_over = CASE WHEN enabled < excluded.enabled THEN 1 ELSE takes_over END,
                -- What was wrong may be put right by this change.
                wait_until = 0, check_wait_until = 0, wanted_at = excluded.since",
        params![
            key,
            input.name.trim(),
            enum_text(&input.kind)?,
            path,
            username,
            secret,
            input.images,
            input.screens,
            input.daily_at,
            input.enabled,
            now_ms()
        ],
    )?;
    if let Some(gone) = old_secret.filter(|s| secret.as_ref() != Some(s)) {
        tx.execute("DELETE FROM secret WHERE id = ?1", [gone])?;
    }
    if old.is_some_and(|o| o.path != path) {
        start_copy_over(&tx, &key)?;
    }
    let saved = copy_target(&tx, &key)?;
    tx.commit()?;
    Ok(saved)
}

/// Forgets a target. Its files stay where they are.
pub fn delete_copy_target(c: &Connection, id: &str) -> StoreResult<()> {
    match c.execute("DELETE FROM copy_target WHERE id = ?1", [id])? {
        0 => Err(StoreError::NotFound("copy target")),
        _ => Ok(()),
    }
}

/// Nothing is known any more about what lies at a target.
pub fn start_copy_over(c: &Connection, id: &str) -> StoreResult<()> {
    c.execute("DELETE FROM copy_file WHERE target_id = ?1", [id])?;
    c.execute("DELETE FROM copy_history WHERE target_id = ?1", [id])?;
    c.execute(
        "UPDATE copy_target SET done_at = NULL, shows_at = NULL, full_at = NULL, checked_at = NULL,
                error_code = NULL, error_text = NULL, failures = 0, since = ?2, trying_since = NULL,
                check_error_code = NULL, check_error_text = NULL, check_failures = 0, check_wait_until = 0
         WHERE id = ?1",
        params![id, now_ms()],
    )?;
    Ok(())
}

/// Every target gets a new copy soon, such as after a new recovery code.
pub fn want_copies(c: &Connection) -> StoreResult<()> {
    c.execute("UPDATE copy_target SET wanted_at = ?1", [now_ms()])?;
    Ok(())
}

/// The same for one target.
pub fn want_copy(c: &Connection, id: &str) -> StoreResult<()> {
    c.execute(
        "UPDATE copy_target SET wanted_at = ?2 WHERE id = ?1",
        params![id, now_ms()],
    )?;
    Ok(())
}

/// The restored installation may still be running on its old computer. Two of them must not
/// write into the same copy, so a person switches the targets on again.
pub fn pause_copies(c: &Connection) -> StoreResult<usize> {
    Ok(c.execute("UPDATE copy_target SET enabled = 0 WHERE enabled = 1", [])?)
}

pub fn note_copy_place(
    c: &Connection,
    id: &str,
    same_disk: Option<bool>,
    room: Option<(u64, u64)>,
) -> StoreResult<()> {
    c.execute(
        "UPDATE copy_target SET same_disk = ?2, free = coalesce(?3, free), total = coalesce(?4, total) WHERE id = ?1",
        params![
            id,
            same_disk,
            room.map(|r| r.0 as i64),
            room.map(|r| r.1 as i64)
        ],
    )?;
    Ok(())
}

/// A copy begins. Its end may never be noted.
pub fn note_copy_attempt(c: &Connection, id: &str) -> StoreResult<()> {
    c.execute(
        "UPDATE copy_target SET trying_since = ?2 WHERE id = ?1 AND (trying_since IS NULL OR trying_since > ?2)",
        params![id, now_ms()],
    )?;
    Ok(())
}

/// The target says now that this installation writes there. From here on another one that is
/// found there has come later.
pub fn note_copy_taken(c: &Connection, id: &str) -> StoreResult<()> {
    c.execute("UPDATE copy_target SET takes_over = 0 WHERE id = ?1", [id])?;
    Ok(())
}

/// A complete copy that shows everything up to `shows_at`. Returns whether an alarm ends.
pub fn note_copy_done(c: &Connection, id: &str, shows_at: i64, full: bool) -> StoreResult<bool> {
    let alarm = copy_target(c, id)?.alarm_at.is_some();
    c.execute(
        "UPDATE copy_target SET tried_at = ?2, done_at = ?2, shows_at = ?3, full_at = CASE WHEN ?4 THEN ?3 ELSE full_at END,
                failures = 0, wait_until = 0, error_code = NULL, error_text = NULL, alarm_at = NULL,
                trying_since = NULL, wanted_at = CASE WHEN wanted_at > ?2 THEN NULL ELSE wanted_at END
         WHERE id = ?1",
        params![id, now_ms(), shows_at, full],
    )?;
    Ok(alarm)
}

/// `stopped` by a person is not a failure of the target. `wait_until` is when it is tried again.
pub fn note_copy_failed(
    c: &Connection,
    id: &str,
    (code, text): (&str, &str),
    stopped: bool,
    wait_until: i64,
) -> StoreResult<()> {
    c.execute(
        "UPDATE copy_target SET tried_at = ?2, failures = failures + ?3, error_code = ?4, error_text = ?5, wait_until = ?6
         WHERE id = ?1",
        params![id, now_ms(), i64::from(!stopped), code, text, wait_until],
    )?;
    Ok(())
}

/// Marks that everybody is told now. `false` when they were told already.
pub fn raise_copy_alarm(c: &Connection, id: &str) -> StoreResult<bool> {
    let changed = c.execute(
        "UPDATE copy_target SET alarm_at = ?2 WHERE id = ?1 AND alarm_at IS NULL",
        params![id, now_ms()],
    )?;
    Ok(changed > 0)
}

/// What a look at older files has found. One that was not `complete` counts as well, but the
/// next one is due as before.
pub fn note_copy_check(
    c: &Connection,
    id: &str,
    complete: bool,
    damaged: u32,
    repaired: u32,
) -> StoreResult<()> {
    c.execute(
        "UPDATE copy_target SET damaged = damaged + ?2, repaired = repaired + ?3 WHERE id = ?1",
        params![id, damaged, repaired],
    )?;
    if complete {
        c.execute(
            "UPDATE copy_target SET checked_at = ?2, check_error_code = NULL, check_error_text = NULL,
                    check_failures = 0, check_wait_until = 0 WHERE id = ?1",
            params![id, now_ms()],
        )?;
    }
    Ok(())
}

/// The look at older files could not be completed. It has pauses of its own, up to `wait_until`.
pub fn note_check_failed(
    c: &Connection,
    id: &str,
    (code, text): (&str, &str),
    wait_until: i64,
) -> StoreResult<()> {
    c.execute(
        "UPDATE copy_target SET check_failures = check_failures + 1, check_error_code = ?2, check_error_text = ?3,
                check_wait_until = ?4 WHERE id = ?1",
        params![id, code, text, wait_until],
    )?;
    Ok(())
}

/// Files that are gone here and there. Returns how many were known before.
pub fn note_copy_lost(c: &Connection, id: &str, lost: u32) -> StoreResult<u32> {
    let before = copy_target(c, id)?.lost;
    c.execute(
        "UPDATE copy_target SET lost = ?2 WHERE id = ?1",
        params![id, lost],
    )?;
    Ok(before)
}

/// Files that were written, or read again, and found equal just now.
pub fn note_copy_files(c: &mut Connection, id: &str, files: &[CopyFile]) -> StoreResult<()> {
    let tx = c.transaction()?;
    // The target may have been deleted meanwhile.
    if copy_target(&tx, id).is_err() {
        return Ok(());
    }
    for f in files {
        tx.prepare_cached(
            "INSERT INTO copy_file (target_id, path, size, sha256, checked_at) VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (target_id, path) DO UPDATE SET size = excluded.size, sha256 = excluded.sha256,
                    checked_at = excluded.checked_at",
        )?
        .execute(params![id, f.path, f.size as i64, f.sha256, now_ms()])?;
    }
    tx.commit()?;
    Ok(())
}

/// Files that are no longer there. A history that lost one is sent again from its beginning.
pub fn forget_copy_files(c: &mut Connection, id: &str, paths: &[String]) -> StoreResult<()> {
    let tx = c.transaction()?;
    for path in paths {
        tx.prepare_cached("DELETE FROM copy_file WHERE target_id = ?1 AND path = ?2")?
            .execute([id, path])?;
        let device = path.strip_prefix("history/");
        if let Some((device, _)) = device.and_then(|d| d.split_once(".git/")) {
            tx.execute(
                "DELETE FROM copy_history WHERE target_id = ?1 AND device_id = ?2",
                [id, device],
            )?;
        }
    }
    tx.commit()?;
    Ok(())
}

pub fn copy_file(c: &Connection, id: &str, path: &str) -> StoreResult<Option<CopyFile>> {
    let mut q = c.prepare_cached(
        "SELECT path, size, sha256 FROM copy_file WHERE target_id = ?1 AND path = ?2",
    )?;
    Ok(q.query_row([id, path], file_row).optional()?)
}

fn file_row(r: &Row) -> rusqlite::Result<CopyFile> {
    Ok(CopyFile {
        path: r.get(0)?,
        size: r.get::<_, i64>(1)?.unsigned_abs(),
        sha256: r.get(2)?,
    })
}

/// The files at a target and when they were read, those first that were not read for the longest
/// time.
pub fn oldest_copy_files(c: &Connection, id: &str) -> StoreResult<Vec<(CopyFile, i64)>> {
    // Those read at a time that is still to come would otherwise wait for it.
    let mut q = c.prepare(
        "SELECT path, size, sha256, CASE WHEN checked_at > ?2 THEN 0 ELSE checked_at END AS read
         FROM copy_file WHERE target_id = ?1 ORDER BY read, path",
    )?;
    let rows = q.query_map(params![id, now_ms()], |r| Ok((file_row(r)?, r.get(3)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Everything that belongs to a copy, or only what did not reach this target yet. The programs
/// come first, the large images and recordings last.
pub fn copy_items(
    c: &Connection,
    missing_at: Option<&str>,
    images: bool,
    screens: bool,
) -> StoreResult<Vec<CopyItem>> {
    let mut list = vec![];
    let mut add = |select: &str| -> StoreResult<()> {
        let mut q = c.prepare(&format!(
            "SELECT path, size, sha256 FROM ({select}) s
             WHERE NOT EXISTS (SELECT 1 FROM copy_file c WHERE c.target_id = ?1 AND c.path = s.path)"
        ))?;
        let rows = q.query_map([missing_at.unwrap_or_default()], |r| {
            Ok(CopyItem {
                path: r.get(0)?,
                size: r.get::<_, i64>(1)?.unsigned_abs(),
                sha256: r.get(2)?,
            })
        })?;
        for item in rows {
            list.push(item?);
        }
        Ok(())
    };
    add(&format!(
        "SELECT DISTINCT {OBJECT} AS path, f.size AS size, f.sha256 AS sha256 FROM version_file f"
    ))?;
    // Recipes and logs of panels, unless a program holds the same content.
    add(&format!(
        "SELECT DISTINCT {OBJECT} AS path, f.size AS size, f.sha256 AS sha256 FROM data_content f
         WHERE NOT EXISTS (SELECT 1 FROM version_file v WHERE v.sha256 = f.sha256)"
    ))?;
    add(
        "SELECT DISTINCT 'plans/' || plan_image AS path, 0 AS size, plan_image AS sha256 FROM area
         WHERE plan_image IS NOT NULL",
    )?;
    if images {
        add(
            "SELECT 'images/' || device_id || '/' || id || '.img.json' AS path, 0 AS size, NULL AS sha256
             FROM card_image",
        )?;
        add(
            "SELECT 'images/' || device_id || '/' || id || '.img' AS path, size, sha256 FROM card_image",
        )?;
    }
    if screens {
        add(
            "SELECT 'screens/' || id || '.vnc' AS path, recording AS size, recording_sha256 AS sha256
             FROM screen_session WHERE recording IS NOT NULL AND ended_at IS NOT NULL",
        )?;
    }
    Ok(list)
}

/// Hash of a file as it reached the targets. `None` when it never did, or when they do not agree.
pub fn copied_sha256(c: &Connection, path: &str) -> StoreResult<Option<String>> {
    let mut q = c.prepare_cached(
        "SELECT min(sha256) FROM copy_file WHERE path = ?1 HAVING count(DISTINCT sha256) = 1",
    )?;
    Ok(q.query_row([path], |r| r.get(0)).optional()?)
}

/// The newest version of each line of each device.
pub fn copy_heads(c: &Connection, target_id: &str) -> StoreResult<Vec<CopyHead>> {
    let mut q = c.prepare(
        "SELECT v.device_id, v.stream, v.number, v.commit_id, h.commit_id FROM version v
         LEFT JOIN copy_history h ON h.target_id = ?1 AND h.device_id = v.device_id AND h.stream = v.stream
         WHERE v.number = (SELECT max(number) FROM version WHERE device_id = v.device_id AND stream = v.stream)
         ORDER BY v.device_id, v.stream",
    )?;
    let rows = q.query_map([target_id], |r| {
        Ok(CopyHead {
            device_id: r.get(0)?,
            stream: enum_from(r.get(1)?)?,
            number: r.get(2)?,
            commit_id: r.get(3)?,
            there: r.get(4)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn note_copy_heads(c: &mut Connection, id: &str, heads: &[CopyHead]) -> StoreResult<()> {
    let tx = c.transaction()?;
    for h in heads {
        // The device or the target may have been deleted meanwhile.
        tx.execute(
            "INSERT INTO copy_history (target_id, device_id, stream, number, commit_id)
             SELECT ?1, ?2, ?3, ?4, ?5 WHERE EXISTS (SELECT 1 FROM device WHERE id = ?2)
                AND EXISTS (SELECT 1 FROM copy_target WHERE id = ?1)
             ON CONFLICT (target_id, device_id, stream) DO UPDATE SET number = excluded.number,
                    commit_id = excluded.commit_id",
            params![
                id,
                h.device_id,
                enum_text(&h.stream)?,
                h.number,
                h.commit_id
            ],
        )?;
    }
    tx.commit()?;
    Ok(())
}

/// Whether a target `t` holds a version `v`: every file, and the history up to this version.
fn holds() -> String {
    format!(
        "EXISTS (SELECT 1 FROM copy_history h WHERE h.target_id = t.id AND h.device_id = v.device_id
            AND h.stream = v.stream AND h.number >= v.number)
         AND NOT EXISTS (SELECT 1 FROM version_file f WHERE f.version_id = v.id AND NOT EXISTS
            (SELECT 1 FROM copy_file c WHERE c.target_id = t.id AND c.path = {OBJECT}))"
    )
}

/// Fills in how many versions lie at a target. It looks at all of them, so it is only done
/// for somebody who wants to see it.
pub fn count_copied(c: &Connection, t: &mut CopyTarget) -> StoreResult<()> {
    let mut q = c.prepare_cached(&format!(
        "SELECT count(*) FILTER (WHERE there), count(*) FILTER (WHERE NOT there)
         FROM (SELECT {} AS there FROM version v, copy_target t WHERE t.id = ?1)",
        holds()
    ))?;
    (t.versions, t.versions_open) = q.query_row([&t.id], |r| Ok((r.get(0)?, r.get(1)?)))?;
    Ok(())
}

/// The versions and card images of a device with the targets that hold them.
pub fn copied(c: &Connection, device_id: &str) -> StoreResult<Vec<Copied>> {
    let mut q = c.prepare_cached(&format!(
        "SELECT v.id, t.id FROM version v LEFT JOIN copy_target t ON {}
         WHERE v.device_id = ?1
         UNION ALL
         SELECT i.id, t.id FROM card_image i LEFT JOIN copy_target t ON EXISTS (SELECT 1 FROM copy_file c
            WHERE c.target_id = t.id AND c.path = 'images/' || i.device_id || '/' || i.id || '.img')
         WHERE i.device_id = ?1",
        holds()
    ))?;
    let mut rows = q.query([device_id])?;
    let mut list: Vec<Copied> = vec![];
    while let Some(r) = rows.next()? {
        let (id, target): (String, Option<String>) = (r.get(0)?, r.get(1)?);
        match list.last_mut().filter(|l| l.id == id) {
            Some(l) => l.targets.extend(target),
            None => list.push(Copied {
                id,
                targets: target.into_iter().collect(),
            }),
        }
    }
    Ok(list)
}

/// What a copy says about itself, for whoever finds it.
pub fn copy_counts(c: &Connection) -> StoreResult<(u32, u32, u64)> {
    Ok(c.query_row(
        "SELECT (SELECT count(*) FROM device), (SELECT count(*) FROM version),
                (SELECT coalesce(sum(size), 0) FROM (SELECT DISTINCT sha256, size FROM version_file))",
        [],
        |r| Ok((r.get(0)?, r.get(1)?, r.get::<_, i64>(2)?.unsigned_abs())),
    )?)
}

/// Ids of the recordings that are still kept.
pub fn kept_recordings(c: &Connection) -> StoreResult<Vec<String>> {
    let mut q = c.prepare("SELECT id FROM screen_session WHERE recording IS NOT NULL")?;
    Ok(q.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?)
}

/// Makes a restored database fit its new computer: other folder, nobody signed in, and an
/// installation of its own although the old one may still run. `recovery` is the recovery file
/// that comes with it, which can be another one than on the day of this database.
pub fn settle_restored(c: &mut Connection, storage: &str, recovery: &[u8]) -> StoreResult<usize> {
    let tx = c.transaction()?;
    set_setting(&tx, "storage", &storage)?;
    set_setting(&tx, INSTANCE, &new_id())?;
    note_recovery(&tx, recovery)?;
    tx.execute("DELETE FROM session", [])?;
    let paused = pause_copies(&tx)?;
    tx.commit()?;
    Ok(paused)
}
