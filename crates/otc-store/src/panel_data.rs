//! Data files of panels: recipes, alarms and history. Not a backup of the panel, so nothing
//! here touches versions or the state of backups.

use std::collections::{BTreeMap, BTreeSet};

use otc_core::Severity;
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    ChangeKind, Event, StoreError, StoreResult, Vault, add_event, device, new_id, now_ms,
    set_setting, setting,
    status::{enum_from, enum_text, json},
};

const HOUR_MS: i64 = 3_600_000;
/// After the first failure; it doubles with each one up to the usual pace.
const FIRST_PAUSE_MS: i64 = HOUR_MS / 2;
/// Setting with the devices whose recipes have not been listed yet with the present folder
/// and words.
const BEGINS: &str = "data_begins";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum DataKind {
    /// Every changed content is kept for good.
    Recipe,
    /// Alarms, history and pictures; deleted here after a while.
    Log,
}

/// Why files stayed out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum DataGapReason {
    /// Not there, or the account has no right to it.
    Refused,
    /// A kind of file that is not read.
    Unknown,
    /// Lines of the file list that nobody understands.
    Unread,
    /// The panel does not tell the size.
    NoSize,
    /// Written while it was being read.
    Changing,
    TooLarge,
    /// The transfer broke off, for example at a damaged place of the card. The next round
    /// leaves it for the end, so that it does not keep the others away.
    Broken,
    /// It came so slowly that it was given up. The next round leaves it for the end, too.
    Slow,
    /// No room left in this round; the next one goes on with them.
    Later,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DataGap {
    pub reason: DataGapReason,
    pub count: u32,
    /// The first of them.
    pub files: Vec<String>,
}

/// The way to the data files of one device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct DataWay {
    pub driver: String,
    pub port: Option<u16>,
    pub options: BTreeMap<String, String>,
    pub username: String,
    pub has_password: bool,
    pub enabled: bool,
    pub every_hours: u32,
    /// `null` keeps the logs for good.
    pub keep_days: Option<u32>,
    /// A file is a recipe when its folder or its name holds one of these words.
    pub recipe_words: Vec<String>,
    /// New logs become events, too.
    pub log_events: bool,
    /// When it is fetched by itself again. `null`: only when a person asks for it, for example
    /// after a refused password.
    pub due_at: Option<i64>,
    pub tried_at: Option<i64>,
    /// Last time that everything came.
    pub done_at: Option<i64>,
    /// Failed attempts since then.
    pub failures: u32,
    /// Translated like the code of an error of the API.
    pub error_code: Option<String>,
    /// Technical, in English.
    pub error_text: Option<String>,
    /// What stayed out the last time.
    pub gaps: Vec<DataGap>,
    #[serde(skip)]
    #[ts(skip)]
    pub secret_id: Option<String>,
    /// The next round is the first one with this folder and these words. What it finds is how
    /// things are, and no change.
    #[serde(skip)]
    #[ts(skip)]
    pub begins: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct DataWayInput {
    pub driver: String,
    #[serde(default)]
    pub port: Option<u16>,
    #[serde(default)]
    pub options: BTreeMap<String, String>,
    #[serde(default)]
    pub username: String,
    /// `null` keeps the stored password, an empty text removes it. A stored one does not move
    /// to another port or user.
    #[serde(default)]
    pub password: Option<String>,
    pub enabled: bool,
    pub every_hours: u32,
    pub keep_days: Option<u32>,
    pub recipe_words: Vec<String>,
    pub log_events: bool,
}

impl DataWayInput {
    pub fn usual(driver: &str) -> Self {
        Self {
            driver: driver.into(),
            port: None,
            options: BTreeMap::new(),
            username: String::new(),
            password: None,
            enabled: true,
            every_hours: 24,
            keep_days: Some(365),
            recipe_words: ["recipe", "reçete", "recete"].map(String::from).into(),
            log_events: false,
        }
    }

    pub fn is_recipe(&self, path: &str) -> bool {
        holds_word(&self.recipe_words, path)
    }

    fn validate(&self) -> StoreResult<Vec<String>> {
        if self.port == Some(0) {
            return Err(StoreError::Invalid("data_port"));
        }
        if !(1..=168).contains(&self.every_hours) {
            return Err(StoreError::Invalid("every_hours"));
        }
        if self.keep_days.is_some_and(|d| !(1..=3650).contains(&d)) {
            return Err(StoreError::Invalid("keep_days"));
        }
        let words = self.recipe_words.iter().map(|w| w.trim());
        let mut words: Vec<String> = words.filter(|w| !w.is_empty()).map(String::from).collect();
        words.dedup();
        if words.len() > 20 || words.iter().any(|w| w.chars().count() > 60) {
            return Err(StoreError::Invalid("recipe_words"));
        }
        Ok(words)
    }
}

impl DataWay {
    pub fn is_recipe(&self, path: &str) -> bool {
        holds_word(&self.recipe_words, path)
    }

    fn look(&self) -> Look {
        look(&self.driver, &self.options, &self.recipe_words)
    }
}

/// What decides which files are found and which of them are recipes.
type Look = ([String; 3], BTreeSet<String>);

fn look(driver: &str, options: &BTreeMap<String, String>, words: &[String]) -> Look {
    let option = |key| options.get(key).map_or("", |v| v.trim()).to_owned();
    let words = words.iter().map(|w| plain(w.trim()));
    (
        [driver.into(), option("panel"), option("folder")],
        words.filter(|w| !w.is_empty()).collect(),
    )
}

/// Whether one of the words stands in the path, in capital letters or not.
fn holds_word(words: &[String], path: &str) -> bool {
    let path = plain(path);
    (words.iter()).any(|w| !w.trim().is_empty() && path.contains(&plain(w.trim())))
}

/// İ becomes two characters and I stays without its dot, so all of them are one here.
fn plain(s: &str) -> String {
    let lower = s.to_lowercase().replace('\u{307}', "");
    lower.replace('ı', "i")
}

/// Notes that a device begins anew, or that it has begun.
fn set_begins(c: &Connection, device_id: &str, begins: bool) -> StoreResult<()> {
    let mut list: BTreeSet<String> = setting(c, BEGINS)?.unwrap_or_default();
    let is_new = match begins {
        true => list.insert(device_id.into()),
        false => list.remove(device_id),
    };
    if is_new {
        set_setting(c, BEGINS, &list)?;
    }
    Ok(())
}

const WAY: &str = "device_id, driver, port, options, username, secret_id, enabled, every_hours, keep_days, \
                   recipe_words, log_events, due_at, tried_at, done_at, failures, error_code, error_text, gaps";

fn way_row(r: &Row) -> rusqlite::Result<(String, DataWay)> {
    let secret_id: Option<String> = r.get(5)?;
    let way = DataWay {
        driver: r.get(1)?,
        port: r.get(2)?,
        options: json(r.get(3)?)?,
        username: r.get(4)?,
        has_password: secret_id.is_some(),
        secret_id,
        enabled: r.get(6)?,
        every_hours: r.get(7)?,
        keep_days: r.get(8)?,
        recipe_words: json(r.get(9)?)?,
        log_events: r.get(10)?,
        due_at: r.get(11)?,
        tried_at: r.get(12)?,
        done_at: r.get(13)?,
        failures: r.get(14)?,
        error_code: r.get(15)?,
        error_text: r.get(16)?,
        gaps: json(r.get(17)?)?,
        begins: false,
    };
    Ok((r.get(0)?, way))
}

pub fn data_way(c: &Connection, device_id: &str) -> StoreResult<Option<DataWay>> {
    let mut q = c.prepare_cached(&format!("SELECT {WAY} FROM data_way WHERE device_id = ?1"))?;
    let Some((id, mut way)) = q.query_row([device_id], way_row).optional()? else {
        return Ok(None);
    };
    let begins: Option<BTreeSet<String>> = setting(c, BEGINS)?;
    way.begins = begins.is_some_and(|list| list.contains(&id));
    Ok(Some(way))
}

/// The devices whose data files are due by now.
pub fn due_data(c: &Connection, now: i64) -> StoreResult<Vec<String>> {
    let mut q = c.prepare_cached(
        "SELECT device_id FROM data_way WHERE enabled AND due_at <= ?1 ORDER BY due_at, device_id",
    )?;
    Ok(q.query_map([now], |r| r.get(0))?
        .collect::<Result<_, _>>()?)
}

/// Creates the way or changes it. What went wrong before is forgotten once the connection is
/// another one, and then it is tried at once. With another folder or other words for recipes
/// it begins anew: see [`DataWay::begins`].
pub fn set_data_way(
    c: &mut Connection,
    vault: &Vault,
    device_id: &str,
    input: &DataWayInput,
) -> StoreResult<DataWay> {
    let words = input.validate()?;
    let username = input.username.trim();
    let tx = c.transaction()?;
    device(&tx, device_id)?;
    let old = data_way(&tx, device_id)?;
    let old_secret = old.as_ref().and_then(|o| o.secret_id.clone());
    let has_moved = (old.as_ref()).is_some_and(|o| o.port != input.port || o.username != username);
    let secret = match input.password.as_deref() {
        None if has_moved && old_secret.is_some() => {
            return Err(StoreError::Conflict("password_elsewhere"));
        }
        None => old_secret.clone(),
        Some("") => None,
        Some(plain) => Some(vault.put(&tx, plain)?),
    };
    let is_same = old.as_ref().is_some_and(|o| {
        !has_moved
            && o.enabled
            && o.secret_id == secret
            && (&o.driver, &o.options) == (&input.driver, &input.options)
    });
    let new_look = look(&input.driver, &input.options, &words);
    let begins = old.as_ref().is_none_or(|o| o.look() != new_look);
    let every = i64::from(input.every_hours) * HOUR_MS;
    let due = match old.as_ref().filter(|_| is_same) {
        _ if !input.enabled => None,
        // Nobody is told of a change until then, so it should not take long.
        Some(o) if begins && o.error_code.is_none() => Some(now_ms()),
        Some(o) if o.error_code.is_none() && o.done_at.is_some() => o.done_at.map(|t| t + every),
        Some(o) => o.due_at,
        None => Some(now_ms()),
    };
    tx.execute(
        "INSERT INTO data_way (device_id, driver, port, options, username, secret_id, enabled, every_hours,
                               keep_days, recipe_words, log_events, due_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
         ON CONFLICT (device_id) DO UPDATE SET driver = excluded.driver, port = excluded.port,
                options = excluded.options, username = excluded.username, secret_id = excluded.secret_id,
                enabled = excluded.enabled, every_hours = excluded.every_hours, keep_days = excluded.keep_days,
                recipe_words = excluded.recipe_words, log_events = excluded.log_events, due_at = excluded.due_at",
        params![
            device_id,
            input.driver,
            input.port,
            serde_json::to_string(&input.options)?,
            username,
            secret,
            input.enabled,
            input.every_hours,
            input.keep_days,
            serde_json::to_string(&words)?,
            input.log_events,
            due
        ],
    )?;
    if !is_same {
        tx.execute(
            "UPDATE data_way SET failures = 0, error_code = NULL, error_text = NULL WHERE device_id = ?1",
            [device_id],
        )?;
    }
    if begins {
        set_begins(&tx, device_id, true)?;
        tx.execute(
            "DELETE FROM data_file WHERE device_id = ?1 AND sha256 = ''",
            [device_id],
        )?;
    }
    if let Some(gone) = old_secret.filter(|s| secret.as_ref() != Some(s)) {
        tx.execute("DELETE FROM secret WHERE id = ?1", [gone])?;
    }
    let way = data_way(&tx, device_id)?.ok_or(StoreError::NotFound("data way"))?;
    tx.commit()?;
    Ok(way)
}

/// The data files of the devices at an address are on another port now. For the virtual plant.
pub fn set_data_port(c: &Connection, host: &str, port: u16) -> StoreResult<()> {
    c.execute(
        "UPDATE data_way SET port = ?2 WHERE device_id IN (SELECT id FROM device WHERE host = ?1)",
        params![host, port],
    )?;
    Ok(())
}

/// They are fetched within the next seconds, for the demonstration.
pub fn want_data(c: &Connection, host: &str) -> StoreResult<()> {
    c.execute(
        "UPDATE data_way SET due_at = ?2
         WHERE enabled AND device_id IN (SELECT id FROM device WHERE host = ?1)",
        params![host, now_ms()],
    )?;
    Ok(())
}

/// Everything came. `gaps` tells what had to stay out.
pub fn note_data_done(c: &Connection, device_id: &str, gaps: &[DataGap]) -> StoreResult<()> {
    c.execute(
        "UPDATE data_way SET tried_at = ?2, done_at = ?2, failures = 0, error_code = NULL, error_text = NULL,
                gaps = ?3, due_at = CASE WHEN enabled THEN ?2 + every_hours * ?4 END
         WHERE device_id = ?1",
        params![device_id, now_ms(), serde_json::to_string(gaps)?, HOUR_MS],
    )?;
    Ok(())
}

/// Returns whether this is news and not the same failure again. Without `again` nothing is
/// tried before a person has done something about it. `broken` are files at which the
/// connection was lost.
pub fn note_data_failed(
    c: &Connection,
    device_id: &str,
    code: &str,
    text: &str,
    again: bool,
    broken: &[DataGap],
) -> StoreResult<bool> {
    let Some(way) = data_way(c, device_id)? else {
        return Ok(false);
    };
    let now = now_ms();
    let every = i64::from(way.every_hours) * HOUR_MS;
    let pause = (FIRST_PAUSE_MS << way.failures.min(10)).min(every);
    let due = (again && way.enabled).then_some(now + pause);
    c.execute(
        "UPDATE data_way SET tried_at = ?2, failures = failures + 1, error_code = ?3, error_text = ?4, due_at = ?5
         WHERE device_id = ?1",
        params![device_id, now, code, text, due],
    )?;
    if !broken.is_empty() {
        c.execute(
            "UPDATE data_way SET gaps = ?2 WHERE device_id = ?1",
            params![device_id, serde_json::to_string(broken)?],
        )?;
    }
    Ok(way.error_code.as_deref() != Some(code))
}

/// A file on the panel, as it was seen the last time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct DataFile {
    pub id: String,
    pub path: String,
    pub kind: DataKind,
    /// As the panel listed it.
    pub size: Option<u64>,
    /// In the words of the panel, whose clock may be wrong. Can be empty.
    pub date: String,
    pub seen_at: i64,
    pub fetched_at: i64,
    /// When it was no longer on the panel.
    pub gone_at: Option<i64>,
    /// How many contents are kept here.
    pub contents: u32,
    /// When they came, the newest first; not more than 40 of them.
    pub dates: Vec<i64>,
    /// `null` for a log whose contents were old enough to be deleted here.
    pub latest: Option<DataContent>,
    /// Empty for a recipe that was only seen in a list and never fetched. People do not see
    /// it; it is known so that nobody calls it new when it comes.
    #[serde(skip)]
    #[ts(skip)]
    pub sha256: String,
    #[serde(skip)]
    #[ts(skip)]
    pub device_id: String,
}

/// What a file held at one time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct DataContent {
    pub id: i64,
    pub at: i64,
    pub sha256: String,
    pub size: u64,
    pub kind: DataKind,
    /// It can be shown and compared.
    pub is_text: bool,
}

const FILE: &str = "SELECT f.id, f.path, f.kind, f.size, f.date, f.seen_at, f.fetched_at, f.gone_at, f.sha256, f.device_id,
        (SELECT count(*) FROM data_content n WHERE n.file_id = f.id),
        d.id, d.at, d.sha256, d.size, d.kind, d.is_text,
        (SELECT json_group_array(at) FROM
            (SELECT h.at FROM data_content h WHERE h.file_id = f.id ORDER BY h.id DESC LIMIT 40))
    FROM data_file f LEFT JOIN data_content d
        ON d.id = (SELECT max(id) FROM data_content m WHERE m.file_id = f.id)";

fn content_row(r: &Row, from: usize) -> rusqlite::Result<DataContent> {
    Ok(DataContent {
        id: r.get(from)?,
        at: r.get(from + 1)?,
        sha256: r.get(from + 2)?,
        size: r.get::<_, i64>(from + 3)?.unsigned_abs(),
        kind: enum_from(r.get(from + 4)?)?,
        is_text: r.get(from + 5)?,
    })
}

fn file_row(r: &Row) -> rusqlite::Result<DataFile> {
    let latest: Option<i64> = r.get(11)?;
    Ok(DataFile {
        id: r.get(0)?,
        path: r.get(1)?,
        kind: enum_from(r.get(2)?)?,
        size: r.get::<_, Option<i64>>(3)?.map(i64::unsigned_abs),
        date: r.get(4)?,
        seen_at: r.get(5)?,
        fetched_at: r.get(6)?,
        gone_at: r.get(7)?,
        sha256: r.get(8)?,
        device_id: r.get(9)?,
        contents: r.get(10)?,
        dates: json(r.get(17)?)?,
        latest: latest.map(|_| content_row(r, 11)).transpose()?,
    })
}

/// All files of a device by their path, also those that were only listed.
pub fn known_data(c: &Connection, device_id: &str) -> StoreResult<BTreeMap<String, DataFile>> {
    let mut q = c.prepare_cached(&format!("{FILE} WHERE f.device_id = ?1"))?;
    let rows = q.query_map([device_id], |r| {
        let file = file_row(r)?;
        Ok((file.path.clone(), file))
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// One page: recipes by name first, then the logs, the newest first. Also returns how many
/// there are in all.
pub fn data_files(
    c: &Connection,
    device_id: &str,
    kind: Option<DataKind>,
    offset: u32,
    limit: u32,
) -> StoreResult<(Vec<DataFile>, u32)> {
    let kind = kind.map(|k| enum_text(&k)).transpose()?;
    let mut q = c.prepare_cached(&format!(
        "{FILE} WHERE f.device_id = ?1 AND f.sha256 <> '' AND (?2 IS NULL OR f.kind = ?2)
         ORDER BY f.kind = 'log', CASE f.kind WHEN 'log' THEN -f.fetched_at END, f.path LIMIT ?3 OFFSET ?4"
    ))?;
    let files = q.query_map(params![device_id, kind, limit, offset], file_row)?;
    let files = files.collect::<Result<_, _>>()?;
    let total = c.query_row(
        "SELECT count(*) FROM data_file WHERE device_id = ?1 AND sha256 <> '' AND (?2 IS NULL OR kind = ?2)",
        params![device_id, kind],
        |r| r.get(0),
    )?;
    Ok((files, total))
}

pub fn data_file(c: &Connection, id: &str) -> StoreResult<DataFile> {
    let mut q = c.prepare_cached(&format!("{FILE} WHERE f.id = ?1"))?;
    q.query_row([id], file_row)
        .optional()?
        .ok_or(StoreError::NotFound("file"))
}

/// What a file held, the newest first.
pub fn data_contents(c: &Connection, file_id: &str) -> StoreResult<Vec<DataContent>> {
    let mut q = c.prepare_cached(
        "SELECT id, at, sha256, size, kind, is_text FROM data_content WHERE file_id = ?1 ORDER BY id DESC",
    )?;
    let rows = q.query_map([file_id], |r| content_row(r, 0))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// A content and its file.
pub fn data_content(c: &Connection, id: i64) -> StoreResult<(DataContent, DataFile)> {
    let found = c
        .query_row(
            "SELECT id, at, sha256, size, kind, is_text, file_id FROM data_content WHERE id = ?1",
            [id],
            |r| Ok((content_row(r, 0)?, r.get::<_, String>(6)?)),
        )
        .optional()?;
    let (content, file) = found.ok_or(StoreError::NotFound("content"))?;
    Ok((content, data_file(c, &file)?))
}

/// What is kept for a device.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct DataTotals {
    pub recipes: u32,
    pub logs: u32,
    /// Contents of all dates together.
    pub contents: u32,
    pub bytes: u64,
}

pub fn data_totals(c: &Connection, device_id: &str) -> StoreResult<DataTotals> {
    let (recipes, logs) = c.query_row(
        "SELECT count(*) FILTER (WHERE kind = 'recipe'), count(*) FILTER (WHERE kind = 'log')
         FROM data_file WHERE device_id = ?1 AND sha256 <> ''",
        [device_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let (contents, bytes) = c.query_row(
        "SELECT count(*), coalesce(sum(d.size), 0) FROM data_content d JOIN data_file f ON f.id = d.file_id
         WHERE f.device_id = ?1",
        [device_id],
        |r| Ok((r.get(0)?, r.get::<_, i64>(1)?.unsigned_abs())),
    )?;
    Ok(DataTotals {
        recipes,
        logs,
        contents,
        bytes,
    })
}

/// A file that was fetched completely and whose bytes lie in the object store.
#[derive(Debug, Clone)]
pub struct DataArrival {
    pub path: String,
    pub kind: DataKind,
    /// As the panel listed it.
    pub size: Option<u64>,
    pub date: String,
    pub sha256: String,
    pub bytes: u64,
    pub is_text: bool,
    /// It begins with everything that the newest content here holds.
    pub is_longer: bool,
}

/// A recipe that the panel lists and that was not fetched this time.
#[derive(Debug, Clone)]
pub struct DataListed {
    pub path: String,
    /// As the panel listed it.
    pub size: Option<u64>,
    pub date: String,
}

/// What one look at the recipes of a panel has brought.
pub struct RecipesSeen<'a> {
    /// The settings at the beginning of the round.
    pub way: &'a DataWay,
    pub arrivals: &'a [DataArrival],
    pub left: &'a [DataListed],
    /// Those that are no longer there.
    pub gone: &'a [DataChange],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataChange {
    /// Id of the file.
    pub file: String,
    pub path: String,
    pub kind: DataKind,
    pub change: ChangeKind,
    pub content: Option<i64>,
    /// What a recipe held before.
    pub older: Option<i64>,
    /// People should hear of it. Not so when it is new only here: the panel had it before.
    pub is_news: bool,
}

/// Records what came, all of it or nothing, and returns what is new.
pub fn keep_data(
    c: &mut Connection,
    device_id: &str,
    arrivals: &[DataArrival],
) -> StoreResult<Vec<DataChange>> {
    let tx = c.transaction()?;
    let changes = keep(&tx, device_id, arrivals)?;
    tx.commit()?;
    Ok(changes)
}

/// The same for recipes, together with those that stayed on the panel or are no longer there,
/// and with the event about all of it: a server that ends in between must not swallow a
/// change. A new recipe that could not be fetched is told, but it is not among the changes
/// that are returned.
pub fn keep_recipes(
    c: &mut Connection,
    device_id: &str,
    seen: RecipesSeen,
    tell: impl FnOnce(&[DataChange]) -> serde_json::Value,
) -> StoreResult<(Vec<DataChange>, Option<Event>)> {
    let tx = c.transaction()?;
    let mut changes = seen.gone.to_vec();
    changes.extend(keep(&tx, device_id, seen.arrivals)?);
    let listed = note_listed(&tx, device_id, seen.left)?;
    mark_gone(&tx, seen.gone.iter().map(|g| &g.file))?;
    if seen.way.begins {
        changes.iter_mut().for_each(|c| c.is_news = false);
        // Somebody may have changed the settings again during this round.
        if data_way(&tx, device_id)?.is_some_and(|w| w.look() == seen.way.look()) {
            set_begins(&tx, device_id, false)?;
        }
    }
    let listed = listed.iter().filter(|_| !seen.way.begins);
    let news = changes.iter().chain(listed).filter(|c| c.is_news);
    let news: Vec<_> = news.cloned().collect();
    let event = match news.is_empty() {
        true => None,
        false => {
            let kind = "data.recipe_changed";
            let data = tell(&news);
            Some(add_event(
                &tx,
                Some(device_id),
                kind,
                Severity::Warning,
                data,
            )?)
        }
    };
    tx.commit()?;
    Ok((changes, event))
}

/// Remembers recipes that were seen without their contents, and returns those that nobody has
/// seen before.
fn note_listed(
    tx: &Connection,
    device_id: &str,
    left: &[DataListed],
) -> StoreResult<Vec<DataChange>> {
    device(tx, device_id)?;
    let now = now_ms();
    let mut new = vec![];
    for l in left {
        let old = file_at(tx, device_id, &l.path)?;
        let is_new = old.as_ref().is_none_or(|o| o.gone_at.is_some());
        let id = old.map_or_else(new_id, |o| o.id);
        // What is known of a file that came before belongs to its content and stays.
        tx.prepare_cached(
            "INSERT INTO data_file (id, device_id, path, kind, size, date, sha256, seen_at, fetched_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, '', ?7, 0)
             ON CONFLICT (id) DO UPDATE SET seen_at = excluded.seen_at, gone_at = NULL",
        )?
        .execute(params![
            id,
            device_id,
            l.path,
            enum_text(&DataKind::Recipe)?,
            l.size.map(|n| n as i64),
            l.date,
            now
        ])?;
        if is_new {
            new.push(DataChange {
                file: id,
                path: l.path.clone(),
                kind: DataKind::Recipe,
                change: ChangeKind::Added,
                content: None,
                older: None,
                is_news: true,
            });
        }
    }
    Ok(new)
}

fn file_at(c: &Connection, device_id: &str, path: &str) -> StoreResult<Option<DataFile>> {
    let mut q = c.prepare_cached(&format!("{FILE} WHERE f.device_id = ?1 AND f.path = ?2"))?;
    Ok(q.query_row([device_id, path], file_row).optional()?)
}

fn keep(
    tx: &Connection,
    device_id: &str,
    arrivals: &[DataArrival],
) -> StoreResult<Vec<DataChange>> {
    device(tx, device_id)?;
    let now = now_ms();
    let mut changes = vec![];
    for a in arrivals {
        let old = file_at(tx, device_id, &a.path)?;
        let (id, change) = match &old {
            None => (new_id(), Some(ChangeKind::Added)),
            Some(o) if o.gone_at.is_some() && a.kind == DataKind::Recipe => {
                (o.id.clone(), Some(ChangeKind::Added))
            }
            Some(o) if o.sha256.is_empty() => (o.id.clone(), Some(ChangeKind::Added)),
            Some(o) if o.sha256 != a.sha256 => (o.id.clone(), Some(ChangeKind::Changed)),
            Some(o) => (o.id.clone(), None),
        };
        // It was listed before, or it was a log until somebody chose other words for recipes.
        let is_late = old.as_ref().is_some_and(|o| {
            o.gone_at.is_none() && (o.sha256.is_empty() || o.kind == DataKind::Log)
        });
        let kind = enum_text(&a.kind)?;
        tx.prepare_cached(
            "INSERT INTO data_file (id, device_id, path, kind, size, date, sha256, seen_at, fetched_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8)
             ON CONFLICT (id) DO UPDATE SET kind = excluded.kind, size = excluded.size, date = excluded.date,
                    sha256 = excluded.sha256, seen_at = excluded.seen_at, fetched_at = excluded.fetched_at,
                    gone_at = NULL",
        )?
        .execute(params![
            id,
            device_id,
            a.path,
            kind,
            a.size.map(|n| n as i64),
            a.date,
            a.sha256,
            now
        ])?;
        let is_changed = old.as_ref().is_none_or(|o| o.sha256 != a.sha256);
        let latest = old.and_then(|o| o.latest);
        // The same log, only with more lines at its end.
        if let Some(l) = &latest
            && a.is_longer
            && is_changed
            && (a.kind, l.kind) == (DataKind::Log, DataKind::Log)
        {
            tx.execute("DELETE FROM data_content WHERE id = ?1", [l.id])?;
        }
        // A log that was old enough to be deleted here does not come back while it stays the
        // same. A recipe always has its content.
        let is_missing = match a.kind {
            DataKind::Log => is_changed,
            DataKind::Recipe => latest.as_ref().is_none_or(|l| l.sha256 != a.sha256),
        };
        let is_recipe = a.kind == DataKind::Recipe;
        let older = (latest.as_ref().filter(|_| is_recipe && is_missing)).map(|l| l.id);
        let content = match latest {
            _ if is_missing => {
                tx.prepare_cached(
                    "INSERT INTO data_content (file_id, at, sha256, size, kind, is_text) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                )?
                .execute(params![id, now, a.sha256, a.bytes as i64, kind, a.is_text])?;
                Some(tx.last_insert_rowid())
            }
            Some(l) => {
                if a.kind == DataKind::Recipe && l.kind == DataKind::Log {
                    tx.execute(
                        "UPDATE data_content SET kind = ?2 WHERE id = ?1",
                        params![l.id, kind],
                    )?;
                }
                Some(l.id)
            }
            None => None,
        };
        if let Some(change) = change {
            changes.push(DataChange {
                file: id,
                path: a.path.clone(),
                kind: a.kind,
                change,
                content,
                older,
                is_news: a.kind == DataKind::Log || !is_late,
            });
        }
    }
    Ok(changes)
}

/// Logs that were listed as before and therefore not fetched.
pub fn note_data_seen(c: &mut Connection, ids: &[String]) -> StoreResult<()> {
    let tx = c.transaction()?;
    for id in ids {
        tx.prepare_cached("UPDATE data_file SET seen_at = ?2, gone_at = NULL WHERE id = ?1")?
            .execute(params![id, now_ms()])?;
    }
    tx.commit()?;
    Ok(())
}

/// These are no longer on the panel. What they held stays.
pub fn note_data_gone(c: &mut Connection, ids: &[String]) -> StoreResult<()> {
    let tx = c.transaction()?;
    mark_gone(&tx, ids)?;
    tx.commit()?;
    Ok(())
}

fn mark_gone<'a>(c: &Connection, ids: impl IntoIterator<Item = &'a String>) -> StoreResult<()> {
    for id in ids {
        c.prepare_cached("UPDATE data_file SET gone_at = ?2 WHERE id = ?1 AND gone_at IS NULL")?
            .execute(params![id, now_ms()])?;
    }
    Ok(())
}

/// Deletes the contents of logs that are older than their device wants them, and returns the
/// devices where something went. Contents of recipes are never touched.
pub fn prune_data(c: &mut Connection, now: i64) -> StoreResult<Vec<String>> {
    let tx = c.transaction()?;
    const OLD: &str =
        "d.kind = 'log' AND w.keep_days IS NOT NULL AND d.at < ?1 - w.keep_days * 86400000";
    let devices = {
        let mut q = tx.prepare_cached(&format!(
            "SELECT DISTINCT f.device_id FROM data_content d JOIN data_file f ON f.id = d.file_id
             JOIN data_way w ON w.device_id = f.device_id WHERE {OLD}"
        ))?;
        q.query_map([now], |r| r.get(0))?
            .collect::<Result<Vec<String>, _>>()?
    };
    if !devices.is_empty() {
        tx.execute(
            &format!(
                "DELETE FROM data_content WHERE id IN (SELECT d.id FROM data_content d
                 JOIN data_file f ON f.id = d.file_id JOIN data_way w ON w.device_id = f.device_id WHERE {OLD})"
            ),
            [now],
        )?;
    }
    // Nothing is left of these, here or there.
    tx.execute(
        "DELETE FROM data_file WHERE gone_at IS NOT NULL
            AND NOT EXISTS (SELECT 1 FROM data_content d WHERE d.file_id = data_file.id)",
        [],
    )?;
    // Devices that were deleted before their first round.
    let begins: BTreeSet<String> = setting(&tx, BEGINS)?.unwrap_or_default();
    for id in begins {
        if data_way(&tx, &id)?.is_none() {
            set_begins(&tx, &id, false)?;
        }
    }
    tx.commit()?;
    Ok(devices)
}

/// Writes a content down before its bytes are stored. Should nobody record it after that, the
/// bytes are found and removed.
pub fn expect_data(c: &Connection, sha256: &str) -> StoreResult<()> {
    c.prepare_cached(
        "INSERT INTO data_trash (sha256, at) VALUES (?1, ?2)
         ON CONFLICT (sha256) DO UPDATE SET at = excluded.at",
    )?
    .execute(params![sha256, now_ms()])?;
    Ok(())
}

/// Contents written down before `until` that may be needed by nobody.
pub fn data_trash(c: &Connection, until: i64, limit: u32) -> StoreResult<Vec<String>> {
    let mut q =
        c.prepare_cached("SELECT sha256 FROM data_trash WHERE at < ?1 ORDER BY at LIMIT ?2")?;
    let rows = q.query_map(params![until, limit], |r| r.get(0))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Whether a version or a data file still has this content.
pub fn is_object_used(c: &Connection, sha256: &str) -> StoreResult<bool> {
    Ok(c.query_row(
        "SELECT EXISTS (SELECT 1 FROM version_file WHERE sha256 = ?1)
             OR EXISTS (SELECT 1 FROM data_content WHERE sha256 = ?1)",
        [sha256],
        |r| r.get(0),
    )?)
}

pub fn forget_data_trash(c: &Connection, sha256: &str) -> StoreResult<()> {
    c.execute("DELETE FROM data_trash WHERE sha256 = ?1", [sha256])?;
    Ok(())
}
