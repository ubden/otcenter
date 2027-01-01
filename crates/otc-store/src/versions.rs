use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use otc_core::{ArtifactClass, Fingerprint, Identity, Text as Bilingual, sha256_hex};
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use crate::{
    Blobs, Rescue, StoreError, StoreResult,
    git::{NewCommit, Repo, Tracked},
    new_id, now_ms,
    status::{enum_from, enum_text},
};

/// Two independent lines of versions, because compiled blocks from a device and the
/// engineering project behind them cannot be compared with each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Stream {
    /// Read from the device by OTCenter.
    Device,
    /// Engineering files from a watched folder or an upload.
    Project,
}

/// Why a version was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Reason {
    /// A user asked for it.
    Manual,
    /// The daily backup.
    Schedule,
    /// OTCenter saw that the program in the device had changed.
    Change,
    /// A watched project folder changed.
    Folder,
    /// A user uploaded files.
    Import,
    /// The state before something was written to the device.
    BeforeRestore,
    /// What the device holds after a stored version was written back.
    Restore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ChangeKind {
    Added,
    Removed,
    Changed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FileChange {
    pub path: String,
    pub kind: ChangeKind,
    /// Whether the readable content differs too; `null` when the format cannot be compared.
    pub logic: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Changes {
    /// The first [`Changes::LISTED`] changed files.
    pub files: Vec<FileChange>,
    pub total: u32,
}

impl Changes {
    pub const LISTED: usize = 200;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Version {
    pub id: String,
    pub device_id: String,
    pub number: u32,
    pub stream: Stream,
    pub reason: Reason,
    pub at: i64,
    /// Who made the change; empty when unknown.
    pub actor: String,
    pub note: String,
    pub commit_id: String,
    pub content_hash: String,
    pub identity: Option<Identity>,
    /// What the device holds but this version does not contain.
    pub missing: Vec<Bilingual>,
    pub restorable: bool,
    pub protected: bool,
    pub changes: Changes,
    pub files: u32,
    pub size: u64,
    pub approved_by: Option<String>,
    pub approved_at: Option<i64>,
    #[serde(skip)]
    #[ts(skip)]
    pub reader: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VersionFile {
    pub path: String,
    pub class: ArtifactClass,
    /// Format id, or `unknown`.
    pub format: String,
    pub size: u64,
    pub sha256: String,
    /// Hash of the readable text; `null` when the format cannot be compared.
    pub text_hash: Option<String>,
    /// The vendor's protection hides a part of it.
    pub protected: bool,
}

/// A file whose original is already in the blob store.
#[derive(Debug, Clone)]
pub struct NewFile {
    pub path: String,
    pub class: ArtifactClass,
    pub format: String,
    pub size: u64,
    pub sha256: String,
    /// `(path, body)`; `None` when the format cannot be read.
    pub texts: Option<Vec<(String, String)>>,
    pub protected: bool,
}

#[derive(Debug, Clone)]
pub struct NewVersion {
    pub device_id: String,
    pub stream: Stream,
    pub reason: Reason,
    pub actor: String,
    pub note: String,
    pub identity: Option<Identity>,
    pub missing: Vec<Bilingual>,
    pub restorable: bool,
    /// Version of the reader that derived the texts.
    pub reader: u32,
    pub files: Vec<NewFile>,
    /// The software of the maker writes its files anew each time. While the readable ones say
    /// the same, the program counts as the same.
    pub by_text: bool,
}

/// Longest path accepted inside a version.
const MAX_PATH: usize = 400;

/// Refuses names that could leave the folder they are unpacked to, on any system.
pub fn check_path(path: &str) -> StoreResult<()> {
    let bad_part = |p: &str| {
        p.is_empty()
            || p == "."
            || p == ".."
            || p.eq_ignore_ascii_case(".git")
            || p.ends_with(['.', ' '])
            || p.chars()
                .any(|c| c.is_control() || "\\:*?\"<>|".contains(c))
    };
    if path.len() > MAX_PATH || path.split('/').any(bad_part) {
        return Err(StoreError::Invalid("path"));
    }
    Ok(())
}

/// Originals, history repositories and the table that ties them together.
#[derive(Clone)]
pub struct Archive {
    pub blobs: Blobs,
    dir: PathBuf,
    /// Versions are numbered per device, so only one is recorded at a time.
    recording: Arc<Mutex<()>>,
    rescue: Option<Arc<dyn Rescue>>,
}

impl Archive {
    pub fn new(storage: &Path) -> Self {
        Self {
            blobs: Blobs::new(storage.join("objects")),
            dir: storage.join("history"),
            recording: Arc::default(),
            rescue: None,
        }
    }

    /// With a second copy to ask when something is missing or damaged.
    pub fn with_rescue(self, rescue: Arc<dyn Rescue>) -> Self {
        Self {
            blobs: self.blobs.with_rescue(rescue.clone()),
            rescue: Some(rescue),
            ..self
        }
    }

    /// The repository with the history of this version.
    pub fn repo_of(&self, v: &Version) -> StoreResult<Repo> {
        let repo = self.repo(&v.device_id)?;
        if let Some(rescue) = self.rescue.as_ref().filter(|_| !repo.has(&v.commit_id)) {
            rescue.history(&v.device_id, &repo);
        }
        Ok(repo)
    }

    pub fn repo(&self, device_id: &str) -> StoreResult<Repo> {
        if device_id.is_empty() || !device_id.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return Err(StoreError::Invalid("device"));
        }
        std::fs::create_dir_all(&self.dir)?;
        Repo::open(&self.dir.join(format!("{device_id}.git")))
    }

    /// Stores a version unless it equals the last one of its stream.
    pub fn record(&self, db: &crate::Db, mut new: NewVersion) -> StoreResult<Option<Version>> {
        for f in &new.files {
            check_path(&f.path)?;
            for (path, _) in f.texts.iter().flatten() {
                check_path(path)?;
            }
        }
        new.files.sort_by(|a, b| a.path.cmp(&b.path));
        let mut taken = BTreeSet::new();
        // A name cannot be a file and a folder at once.
        let is_clash = |f: &NewFile| {
            f.path
                .match_indices('/')
                .any(|(i, _)| taken.contains(&f.path[..i]))
                || !taken.insert(f.path.clone())
        };
        if new.files.iter().any(is_clash) {
            return Err(StoreError::Invalid("path"));
        }
        let _one = self.recording.lock().unwrap_or_else(|p| p.into_inner());
        let (device, stream) = (new.device_id.clone(), new.stream);
        let (last, old, number) = db.run_blocking(|c| {
            let last = last_version(c, &device, stream)?;
            let files = match &last {
                Some(v) => version_files(c, &v.id)?,
                None => vec![],
            };
            Ok((last, files, next_number(c, &device)?))
        })?;
        let content_hash = content_hash(&new.files);
        if last
            .as_ref()
            .is_some_and(|v| v.content_hash == content_hash)
        {
            return Ok(None);
        }
        // Texts of another reader version differ without any change in the program.
        let comparable = last.as_ref().is_some_and(|v| v.reader == new.reader);
        let files: Vec<VersionFile> = new.files.iter().map(describe).collect();
        let changes = compare(&old, &files, comparable);
        if new.by_text && comparable && says_the_same(&old, &files) {
            return Ok(None);
        }
        let at = now_ms();
        let version = Version {
            id: new_id(),
            device_id: new.device_id,
            number,
            stream,
            reason: new.reason,
            at,
            actor: new.actor,
            note: new.note,
            commit_id: String::new(),
            content_hash,
            identity: new.identity,
            missing: new.missing,
            restorable: new.restorable,
            protected: files.iter().any(|f| f.protected),
            changes: if last.is_some() {
                changes
            } else {
                Changes::default()
            },
            files: files.len() as u32,
            size: files.iter().map(|f| f.size).sum(),
            approved_by: None,
            approved_at: None,
            reader: new.reader,
        };
        let commit_id = self.commit(&version, last.as_ref(), &new.files, &files)?;
        let version = Version {
            commit_id,
            ..version
        };
        db.run_blocking(|c| insert(c, &version, &files))?;
        Ok(Some(version))
    }

    fn commit(
        &self,
        v: &Version,
        last: Option<&Version>,
        new: &[NewFile],
        files: &[VersionFile],
    ) -> StoreResult<String> {
        let manifest = serde_json::to_string_pretty(&json!({
            "schema": 1,
            "device": v.device_id,
            "stream": v.stream,
            "identity": v.identity,
            "restorable": v.restorable,
            "protected": v.protected,
            "missing": v.missing,
            "reader": v.reader,
            "files": files.iter().map(|f| json!({
                "path": f.path, "class": f.class.code(), "format": f.format,
                "size": f.size, "sha256": f.sha256,
            })).collect::<Vec<_>>(),
        }))? + "\n";
        let count = |k| v.changes.files.iter().filter(|c| c.kind == k).count();
        let subject = match last {
            None => format!("v{}: first version, {} files", v.number, v.files),
            Some(_) if v.changes.total as usize > Changes::LISTED => {
                format!("v{}: {} files differ", v.number, v.changes.total)
            }
            Some(_) => format!(
                "v{}: {} changed, {} added, {} removed",
                v.number,
                count(ChangeKind::Changed),
                count(ChangeKind::Added),
                count(ChangeKind::Removed)
            ),
        };
        let note = if v.note.is_empty() {
            String::new()
        } else {
            format!("{}\n\n", v.note)
        };
        let message = format!("{subject}\n\n{note}Reason: {}\n", enum_text(&v.reason)?);
        let branch = enum_text(&v.stream)?;
        let repo = match last {
            Some(last) => self.repo_of(last)?,
            None => self.repo(&v.device_id)?,
        };
        repo.commit(&NewCommit {
            branch: &branch,
            parent: last.map(|l| l.commit_id.as_str()),
            manifest: &manifest,
            files: new
                .iter()
                .map(|f| Tracked {
                    path: &f.path,
                    sha256: &f.sha256,
                    size: f.size,
                    texts: f.texts.as_deref().unwrap_or_default(),
                })
                .collect(),
            author: &v.actor,
            at_ms: v.at,
            message: &message,
        })
    }
}

fn describe(f: &NewFile) -> VersionFile {
    let text_hash = f.texts.as_ref().map(|texts| {
        let mut parts: Vec<_> = texts
            .iter()
            .map(|(p, body)| format!("{p}\0{}\n", sha256_hex(body.as_bytes())))
            .collect();
        parts.sort();
        sha256_hex(parts.concat().as_bytes())
    });
    VersionFile {
        path: f.path.clone(),
        class: f.class,
        format: f.format.clone(),
        size: f.size,
        sha256: f.sha256.clone(),
        text_hash,
        protected: f.protected,
    }
}

fn content_hash(sorted: &[NewFile]) -> String {
    let list: String = sorted
        .iter()
        .map(|f| format!("{}\0{}\n", f.path, f.sha256))
        .collect();
    sha256_hex(list.as_bytes())
}

/// Whether both hold files of the same names, at least one of them can be read, and all that
/// can be read are equal.
pub fn says_the_same(a: &[VersionFile], b: &[VersionFile]) -> bool {
    fn told(list: &[VersionFile]) -> BTreeMap<&str, Option<&str>> {
        list.iter()
            .map(|f| (f.path.as_str(), f.text_hash.as_deref()))
            .collect()
    }
    let a = told(a);
    a.values().any(Option::is_some) && a == told(b)
}

/// Names every file that differs between two versions.
pub fn compare(old: &[VersionFile], new: &[VersionFile], comparable: bool) -> Changes {
    let index = |list: &[VersionFile]| -> BTreeMap<String, VersionFile> {
        list.iter().map(|f| (f.path.clone(), f.clone())).collect()
    };
    let (a, b) = (index(old), index(new));
    let paths: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
    let mut files: Vec<FileChange> = paths
        .into_iter()
        .filter_map(|path| {
            let (kind, logic) = match (a.get(path), b.get(path)) {
                (Some(x), Some(y)) if x.sha256 == y.sha256 => return None,
                (Some(x), Some(y)) => {
                    let texts = x.text_hash.as_ref().zip(y.text_hash.as_ref());
                    let logic = texts.filter(|_| comparable).map(|(x, y)| x != y);
                    (ChangeKind::Changed, logic)
                }
                (None, _) => (ChangeKind::Added, None),
                (_, None) => (ChangeKind::Removed, None),
            };
            Some(FileChange {
                path: path.clone(),
                kind,
                logic,
            })
        })
        .collect();
    let total = files.len() as u32;
    files.truncate(Changes::LISTED);
    Changes { files, total }
}

const COLUMNS: &str = "id, device_id, number, stream, reason, at, actor, note, commit_id, content_hash, reader, identity, \
                       missing, restorable, protected, changes, files, size, approved_by, approved_at";

fn row(r: &Row) -> rusqlite::Result<Version> {
    let text = |i| r.get::<_, String>(i);
    Ok(Version {
        id: r.get(0)?,
        device_id: r.get(1)?,
        number: r.get(2)?,
        stream: enum_from(text(3)?)?,
        reason: enum_from(text(4)?)?,
        at: r.get(5)?,
        actor: r.get(6)?,
        note: r.get(7)?,
        commit_id: r.get(8)?,
        content_hash: r.get(9)?,
        reader: r.get(10)?,
        identity: r
            .get::<_, Option<String>>(11)?
            .and_then(|s| serde_json::from_str(&s).ok()),
        missing: serde_json::from_str(&text(12)?).unwrap_or_default(),
        restorable: r.get(13)?,
        protected: r.get(14)?,
        changes: serde_json::from_str(&text(15)?).unwrap_or_default(),
        files: r.get(16)?,
        size: r.get::<_, i64>(17)? as u64,
        approved_by: r.get(18)?,
        approved_at: r.get(19)?,
    })
}

fn next_number(c: &Connection, device_id: &str) -> StoreResult<u32> {
    Ok(c.query_row(
        "SELECT coalesce(max(number), 0) + 1 FROM version WHERE device_id = ?1",
        [device_id],
        |r| r.get(0),
    )?)
}

fn insert(c: &mut Connection, v: &Version, files: &[VersionFile]) -> StoreResult<()> {
    let tx = c.transaction()?;
    tx.execute(
        &format!(
            "INSERT INTO version ({COLUMNS})
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, NULL, NULL)"
        ),
        params![
            v.id,
            v.device_id,
            v.number,
            enum_text(&v.stream)?,
            enum_text(&v.reason)?,
            v.at,
            v.actor,
            v.note,
            v.commit_id,
            v.content_hash,
            v.reader,
            v.identity.as_ref().map(serde_json::to_string).transpose()?,
            serde_json::to_string(&v.missing)?,
            v.restorable,
            v.protected,
            serde_json::to_string(&v.changes)?,
            v.files,
            v.size as i64
        ],
    )?;
    for f in files {
        tx.prepare_cached(
            "INSERT INTO version_file (version_id, path, class, format, size, sha256, text_hash, protected)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        )?
        .execute(params![
            v.id,
            f.path,
            enum_text(&f.class)?,
            f.format,
            f.size as i64,
            f.sha256,
            f.text_hash,
            f.protected
        ])?;
    }
    tx.commit()?;
    Ok(())
}

pub fn versions(c: &Connection, device_id: &str) -> StoreResult<Vec<Version>> {
    let mut q = c.prepare_cached(&format!(
        "SELECT {COLUMNS} FROM version WHERE device_id = ?1 ORDER BY number DESC"
    ))?;
    Ok(q.query_map([device_id], row)?.collect::<Result<_, _>>()?)
}

pub fn version(c: &Connection, id: &str) -> StoreResult<Version> {
    c.query_row(
        &format!("SELECT {COLUMNS} FROM version WHERE id = ?1"),
        [id],
        row,
    )
    .optional()?
    .ok_or(StoreError::NotFound("version"))
}

pub fn last_version(c: &Connection, device: &str, stream: Stream) -> StoreResult<Option<Version>> {
    Ok(c.query_row(
        &format!(
            "SELECT {COLUMNS} FROM version WHERE device_id = ?1 AND stream = ?2 ORDER BY number DESC LIMIT 1"
        ),
        [device, &enum_text(&stream)?],
        row,
    )
    .optional()?)
}

/// What the device told about its program while this version was the one in it.
pub fn version_print(c: &Connection, version_id: &str) -> StoreResult<Option<Fingerprint>> {
    let text: Option<String> = c.query_row(
        "SELECT fingerprint FROM version WHERE id = ?1",
        [version_id],
        |r| r.get(0),
    )?;
    Ok(text.and_then(|t| serde_json::from_str(&t).ok()))
}

pub fn set_version_print(c: &Connection, id: &str, print: &Fingerprint) -> StoreResult<()> {
    c.execute(
        "UPDATE version SET fingerprint = ?2 WHERE id = ?1",
        params![id, serde_json::to_string(print)?],
    )?;
    Ok(())
}

pub fn version_files(c: &Connection, version_id: &str) -> StoreResult<Vec<VersionFile>> {
    let mut q = c.prepare_cached(
        "SELECT path, class, format, size, sha256, text_hash, protected FROM version_file WHERE version_id = ?1 ORDER BY path",
    )?;
    Ok(q.query_map([version_id], file_row)?
        .collect::<Result<_, _>>()?)
}

fn file_row(r: &Row) -> rusqlite::Result<VersionFile> {
    Ok(VersionFile {
        path: r.get(0)?,
        class: enum_from(r.get(1)?)?,
        format: r.get(2)?,
        size: r.get::<_, i64>(3)? as u64,
        sha256: r.get(4)?,
        text_hash: r.get(5)?,
        protected: r.get(6)?,
    })
}

/// Every stored file of this format with its version, the newest version first.
pub fn files_of_format(
    c: &Connection,
    device_id: &str,
    format: &str,
) -> StoreResult<Vec<(String, VersionFile)>> {
    let mut q = c.prepare_cached(
        "SELECT f.path, f.class, f.format, f.size, f.sha256, f.text_hash, f.protected, v.id
         FROM version v JOIN version_file f ON f.version_id = v.id
         WHERE v.device_id = ?1 AND f.format = ?2 ORDER BY v.number DESC, f.path",
    )?;
    let rows = q.query_map([device_id, format], |r| Ok((r.get(7)?, file_row(r)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// The note is a user's own remark and may change; the recorded content never does.
pub fn set_version_note(c: &Connection, id: &str, note: &str) -> StoreResult<()> {
    if note.chars().count() > 2000 {
        return Err(StoreError::Invalid("note"));
    }
    if c.execute(
        "UPDATE version SET note = ?2 WHERE id = ?1",
        [id, note.trim()],
    )? == 0
    {
        return Err(StoreError::NotFound("version"));
    }
    Ok(())
}

/// Marks the version the plant is supposed to run, or withdraws the mark.
pub fn approve_version(c: &Connection, id: &str, by: Option<&str>) -> StoreResult<()> {
    let at = by.map(|_| now_ms());
    if c.execute(
        "UPDATE version SET approved_by = ?2, approved_at = ?3 WHERE id = ?1",
        params![id, by, at],
    )? == 0
    {
        return Err(StoreError::NotFound("version"));
    }
    Ok(())
}
