//! Turns files from a device, a folder or an upload into a version.

use std::{collections::HashMap, panic::AssertUnwindSafe};

use otc_core::{ArtifactClass, Capture, Identity, Severity, Text};
use otc_formats::{Lang, READER_VERSION};
use otc_store::{
    Archive, NewFile, NewVersion, Reason, StoreError, StoreResult, Stream, Version, VersionFile,
    last_version, version_files,
};
use serde_json::json;

use crate::{
    App,
    error::{ApiError, ApiResult},
    live::Live,
    load::{self, PROGRAM},
};

/// Larger files are kept as they are but not read.
const READ_LIMIT: u64 = 64 * 1024 * 1024;

/// A file that is already in the blob store.
#[derive(Debug, Clone)]
pub struct Original {
    pub path: String,
    /// `None` lets the format decide.
    pub class: Option<ArtifactClass>,
    pub sha256: String,
    pub size: u64,
}

pub fn extension(lang: Lang) -> &'static str {
    match lang {
        Lang::Ladder => "ladder",
        Lang::St => "st",
        Lang::Il => "il",
        Lang::Data => "data",
        Lang::Plain => "txt",
    }
}

pub fn lang_of(path: &str) -> Lang {
    match path.rsplit_once('.').map(|(_, e)| e) {
        Some("ladder") => Lang::Ladder,
        Some("st") => Lang::St,
        Some("il") => Lang::Il,
        Some("data") => Lang::Data,
        _ => Lang::Plain,
    }
}

/// Recognises the file and derives its text. A reader that fails must not cost the backup.
fn read(path: &str, bytes: &[u8]) -> (otc_formats::Format, Option<otc_formats::Reading>) {
    let attempt = std::panic::catch_unwind(AssertUnwindSafe(|| {
        (
            otc_formats::detect(path, bytes),
            otc_formats::read(path, bytes),
        )
    }));
    match attempt {
        Ok((format, Some(Ok(reading)))) => (format, Some(reading)),
        Ok((format, Some(Err(e)))) => {
            tracing::warn!("{path} looks like {} but cannot be read: {e}", format.id);
            (format, None)
        }
        Ok((format, None)) => (format, None),
        Err(_) => {
            tracing::error!("the reader failed on {path}");
            (unknown(), None)
        }
    }
}

fn unknown() -> otc_formats::Format {
    otc_formats::Format {
        id: "unknown",
        name: "",
        vendor: None,
        class: ArtifactClass::EditableSource,
        readable: false,
    }
}

fn prepare(archive: &Archive, o: Original) -> StoreResult<NewFile> {
    let (format, reading) = if o.size <= READ_LIMIT {
        read(&o.path, &archive.blobs.get(&o.sha256)?)
    } else {
        (unknown(), None)
    };
    let protected = reading.as_ref().is_some_and(|r| r.protected);
    let texts = reading.map(|r| {
        r.texts
            .into_iter()
            .map(|t| {
                let end = extension(t.lang);
                let path = if lang_of(&t.path) == t.lang && t.path.ends_with(end) {
                    t.path
                } else {
                    format!("{}.{end}", t.path)
                };
                (path, t.body)
            })
            .collect()
    });
    Ok(NewFile {
        path: o.path,
        class: o.class.unwrap_or(format.class),
        format: format.id.into(),
        size: o.size,
        sha256: o.sha256,
        texts,
        protected,
    })
}

pub struct Entry {
    pub device_id: String,
    pub stream: Stream,
    pub reason: Reason,
    pub actor: String,
    pub note: String,
    pub identity: Option<Identity>,
    pub missing: Vec<Text>,
    pub restorable: bool,
    /// See [`NewVersion::by_text`].
    pub by_text: bool,
}

impl App {
    pub async fn archive(&self) -> ApiResult<Archive> {
        let dir: Option<String> = self.db.run(|c| otc_store::setting(c, "storage")).await?;
        let dir = dir.ok_or_else(|| ApiError::conflict("not_set_up"))?;
        Ok(self.archive_in(&dir))
    }

    async fn record(&self, entry: Entry, files: Vec<Original>) -> ApiResult<Option<Version>> {
        let (archive, db) = (self.archive().await?, self.db.clone());
        let version = tokio::task::spawn_blocking(move || -> StoreResult<_> {
            let device = entry.device_id.clone();
            let stream = entry.stream;
            let (last, old) = db.run_blocking(|c| {
                let last = last_version(c, &device, stream)?;
                let files = match &last {
                    Some(v) => version_files(c, &v.id)?,
                    None => vec![],
                };
                Ok((last, files))
            })?;
            let last = last.filter(|v| v.reader == READER_VERSION);
            let old: HashMap<&str, &VersionFile> =
                old.iter().map(|f| (f.path.as_str(), f)).collect();
            // Unchanged files keep their text, which matters for folders with thousands of files.
            let mut texts: HashMap<String, Vec<(String, String)>> = HashMap::new();
            if let Some(last) = &last {
                let repo = archive.repo_of(last)?;
                let same: HashMap<_, _> = files.iter().map(|f| (&f.path, &f.sha256)).collect();
                for t in repo.texts(&last.commit_id)? {
                    let is_same = old
                        .get(t.file.as_str())
                        .is_some_and(|f| same.get(&t.file) == Some(&&f.sha256));
                    if is_same {
                        texts
                            .entry(t.file)
                            .or_default()
                            .push((t.path, repo.text(&t.id)?));
                    }
                }
            }
            let mut new = Vec::with_capacity(files.len());
            for o in files {
                let known = old
                    .get(o.path.as_str())
                    .filter(|f| last.is_some() && f.sha256 == o.sha256);
                new.push(match known {
                    Some(f) => NewFile {
                        class: f.class,
                        format: f.format.clone(),
                        texts: f
                            .text_hash
                            .is_some()
                            .then(|| texts.remove(&o.path).unwrap_or_default()),
                        protected: f.protected,
                        path: o.path,
                        size: o.size,
                        sha256: o.sha256,
                    },
                    None => prepare(&archive, o)?,
                });
            }
            archive.record(
                &db,
                NewVersion {
                    device_id: entry.device_id,
                    stream: entry.stream,
                    reason: entry.reason,
                    actor: entry.actor,
                    note: entry.note,
                    identity: entry.identity,
                    missing: entry.missing,
                    restorable: entry.restorable,
                    reader: READER_VERSION,
                    files: new,
                    by_text: entry.by_text,
                },
            )
        })
        .await
        .map_err(|_| StoreError::Task)??;
        if let Some(v) = &version {
            self.announce(v).await?;
            load::look_again(self, &v.device_id).await?;
        }
        Ok(version)
    }

    /// The first version of a line is no news; every later one means that something changed.
    async fn announce(&self, v: &Version) -> ApiResult<()> {
        self.publish(Live::History(v.device_id.clone()));
        // What was written by OTCenter itself is told by the restore.
        if v.changes.total == 0 || matches!(v.reason, Reason::Import | Reason::Restore) {
            return Ok(());
        }
        let (kind, severity) = match v.stream {
            Stream::Device => ("program.changed", Severity::Warning),
            Stream::Project => ("project.changed", Severity::Info),
        };
        let files: Vec<_> = v.changes.files.iter().take(5).map(|f| &f.path).collect();
        let data = json!({ "number": v.number, "version": v.id, "files": files, "total": v.changes.total });
        self.event(Some(v.device_id.clone()), kind, severity, data)
            .await
    }

    /// Stores what a driver read from the device.
    pub async fn record_capture(
        &self,
        device_id: &str,
        capture: Capture,
        reason: Reason,
        actor: String,
        note: String,
    ) -> ApiResult<Option<Version>> {
        let archive = self.archive().await?;
        let artifacts = capture.artifacts;
        let files = tokio::task::spawn_blocking(move || {
            artifacts
                .into_iter()
                .map(|a| {
                    Ok(Original {
                        sha256: archive.blobs.put(&a.bytes)?,
                        size: a.bytes.len() as u64,
                        class: Some(a.class),
                        path: a.path,
                    })
                })
                .collect::<StoreResult<Vec<_>>>()
        })
        .await
        .map_err(|_| StoreError::Task)??;
        let entry = Entry {
            device_id: device_id.into(),
            stream: Stream::Device,
            reason,
            actor,
            note,
            identity: Some(capture.identity),
            missing: capture.missing,
            restorable: capture.restorable,
            by_text: false,
        };
        self.record(entry, files).await
    }

    /// Stores what a maker's program on an engineering computer read from the device.
    pub async fn record_read(
        &self,
        device_id: &str,
        files: Vec<Original>,
        reason: Reason,
        actor: String,
        note: String,
        by_text: bool,
    ) -> ApiResult<Option<Version>> {
        let entry = Entry {
            device_id: device_id.into(),
            stream: Stream::Device,
            reason,
            actor,
            note,
            identity: None,
            missing: vec![],
            restorable: true,
            by_text,
        };
        self.record(entry, files).await
    }

    async fn holds_program(&self, files: &[Original]) -> ApiResult<bool> {
        let (archive, files) = (self.archive().await?, files.to_vec());
        let found = tokio::task::spawn_blocking(move || {
            for f in files.iter().filter(|f| f.size <= READ_LIMIT) {
                if f.path.ends_with(".bin")
                    && read(&f.path, &archive.blobs.get(&f.sha256)?).0.id == PROGRAM
                {
                    return Ok(true);
                }
            }
            Ok::<_, StoreError>(false)
        });
        Ok(found.await.map_err(|_| StoreError::Task)??)
    }

    /// Stores engineering files. With a `prefix` they replace everything below that folder;
    /// without one they are added to what is there. Other files of the project stay.
    pub async fn record_project(
        &self,
        device_id: &str,
        prefix: Option<&str>,
        files: Vec<Original>,
        reason: Reason,
        actor: String,
        note: String,
    ) -> ApiResult<Option<Version>> {
        let lock = self.monitor.lock(&format!("project:{device_id}"));
        let _guard = lock.lock().await;
        let device = device_id.to_string();
        let old = self
            .db
            .run(move |c| match last_version(c, &device, Stream::Project)? {
                Some(v) => version_files(c, &v.id),
                None => Ok(vec![]),
            })
            .await?;
        let next = prefix.is_none() && self.holds_program(&files).await?;
        // A board runs one program. The file of the next one takes the place of the last one,
        // whatever its name; what lies in a folder came with that folder.
        let replaced = |f: &VersionFile| next && f.format == PROGRAM && !f.path.contains('/');
        let inside = |path: &str| {
            prefix.is_some_and(|p| path.strip_prefix(p).is_some_and(|r| r.starts_with('/')))
        };
        let mut all: Vec<Original> = old
            .into_iter()
            .filter(|f| !inside(&f.path) && !replaced(f) && !files.iter().any(|n| n.path == f.path))
            .map(|f| Original {
                path: f.path,
                class: Some(f.class),
                sha256: f.sha256,
                size: f.size,
            })
            .collect();
        all.extend(files);
        let entry = Entry {
            device_id: device_id.into(),
            stream: Stream::Project,
            reason,
            actor,
            note,
            identity: None,
            missing: vec![],
            restorable: false,
            by_text: false,
        };
        self.record(entry, all).await
    }
}
