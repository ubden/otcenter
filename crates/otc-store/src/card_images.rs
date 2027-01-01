//! Bit by bit copies of memory cards: what is known about them, and their files.

use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};

use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    ImageKind, StoreError, StoreResult, now_ms,
    status::{enum_from, enum_text},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CardImageOrigin {
    /// Copied from a card.
    Card,
    /// Made with another program.
    Upload,
    /// Saved by itself before another image was written to the card.
    BeforeWrite,
}

/// What the files on a card say about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CardContent {
    /// SIMATIC memory card. Its program can be bound to the serial number of the card.
    Simatic,
    /// Boot partition of a Raspberry Pi.
    Raspberry,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CardImage {
    pub id: String,
    pub device_id: String,
    pub at: i64,
    pub actor: String,
    pub origin: CardImageOrigin,
    pub size: u64,
    pub sha256: String,
    /// Start and length of areas that could not be read. An image with such areas is never
    /// written to a card.
    pub unreadable: Vec<(u64, u64)>,
    /// Name of the card or its reader, or of the uploaded file.
    pub card: String,
    /// Only a bare copy can be written to a card.
    pub kind: ImageKind,
    /// The program and the computer that made it for OTCenter, empty for every other image.
    pub program: String,
    /// `null` when nothing known was found on it.
    pub content: Option<CardContent>,
    pub note: String,
    /// Last time it was written to a card and read back without a difference.
    pub proven_at: Option<i64>,
    pub proven_by: Option<String>,
}

const COLUMNS: &str = "id, device_id, at, actor, origin, size, sha256, unreadable, card, content, note, proven_at, \
                       proven_by, kind, program";

fn row(r: &Row) -> rusqlite::Result<CardImage> {
    Ok(CardImage {
        id: r.get(0)?,
        device_id: r.get(1)?,
        at: r.get(2)?,
        actor: r.get(3)?,
        origin: enum_from(r.get(4)?)?,
        size: r.get::<_, i64>(5)?.unsigned_abs(),
        sha256: r.get(6)?,
        unreadable: crate::status::json(r.get(7)?)?,
        card: r.get(8)?,
        content: r.get::<_, Option<String>>(9)?.map(enum_from).transpose()?,
        note: r.get(10)?,
        proven_at: r.get(11)?,
        proven_by: r.get(12)?,
        kind: enum_from(r.get(13)?)?,
        program: r.get(14)?,
    })
}

fn clean_note(note: &str) -> StoreResult<&str> {
    match note.chars().count() {
        0..=2000 => Ok(note.trim()),
        _ => Err(StoreError::Invalid("note")),
    }
}

/// Does nothing when the image is known already, so that work which was interrupted can be
/// finished more than once.
pub fn add_card_image(c: &Connection, i: &CardImage) -> StoreResult<()> {
    c.execute(
        "INSERT INTO card_image (id, device_id, at, actor, origin, size, sha256, unreadable, card, content, note,
                                 kind, program)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13) ON CONFLICT (id) DO NOTHING",
        params![
            i.id,
            i.device_id,
            i.at,
            i.actor,
            enum_text(&i.origin)?,
            i64::try_from(i.size).map_err(|_| StoreError::Invalid("size"))?,
            i.sha256,
            serde_json::to_string(&i.unreadable)?,
            i.card,
            i.content.as_ref().map(enum_text).transpose()?,
            clean_note(&i.note)?,
            enum_text(&i.kind)?,
            i.program,
        ],
    )?;
    Ok(())
}

/// Newest first.
pub fn card_images(c: &Connection, device_id: &str) -> StoreResult<Vec<CardImage>> {
    let mut q = c.prepare_cached(&format!(
        "SELECT {COLUMNS} FROM card_image WHERE device_id = ?1 ORDER BY at DESC, id DESC"
    ))?;
    Ok(q.query_map([device_id], row)?.collect::<Result<_, _>>()?)
}

pub fn card_image(c: &Connection, id: &str) -> StoreResult<CardImage> {
    c.query_row(
        &format!("SELECT {COLUMNS} FROM card_image WHERE id = ?1"),
        [id],
        row,
    )
    .optional()?
    .ok_or(StoreError::NotFound("card image"))
}

pub fn set_card_image_note(c: &Connection, id: &str, note: &str) -> StoreResult<()> {
    let changed = c.execute(
        "UPDATE card_image SET note = ?2 WHERE id = ?1",
        [id, clean_note(note)?],
    )?;
    match changed {
        0 => Err(StoreError::NotFound("card image")),
        _ => Ok(()),
    }
}

/// The image was written to a card and the card was read back.
pub fn prove_card_image(c: &Connection, id: &str, by: &str) -> StoreResult<()> {
    c.execute(
        "UPDATE card_image SET proven_at = ?2, proven_by = ?3 WHERE id = ?1",
        params![id, now_ms(), by],
    )?;
    Ok(())
}

/// Check values as `otcenter-card` writes them beside an image. With this file the image can
/// be used without OTCenter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardRecord {
    pub size: u64,
    pub sha256: String,
    #[serde(default)]
    pub unreadable: Vec<(u64, u64)>,
    /// Every image is stored as `.img`. This is the name it came with, when it is something
    /// else than a bare copy.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
}

/// The folder with the images of one device. An image carries another name until it is
/// complete.
#[derive(Debug, Clone)]
pub struct CardFiles {
    dir: PathBuf,
}

impl CardFiles {
    /// Both parts come from OTCenter itself: the setting and the id of a stored device.
    pub fn new(storage: &Path, device_id: &str) -> StoreResult<Self> {
        let dir = storage.join("images").join(checked(device_id)?);
        fs::create_dir_all(&dir)?;
        Ok(Self { dir })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn image(&self, id: &str) -> StoreResult<PathBuf> {
        Ok(self.dir.join(format!("{}.img", checked(id)?)))
    }

    /// Where an image is written.
    pub fn part(&self, id: &str) -> StoreResult<PathBuf> {
        Ok(self.dir.join(format!("{}.part", checked(id)?)))
    }

    /// The check values of an image. `None` when they or the image itself are not there.
    pub fn record(&self, id: &str) -> StoreResult<Option<CardRecord>> {
        let image = self.image(id)?;
        Ok(image.is_file().then(|| read(&beside(&image))).flatten())
    }

    /// Gives a complete image its final name, or finds that it has it already. `None` when
    /// it was never completed: then its check values are missing or do not fit.
    pub fn finish(&self, id: &str) -> StoreResult<Option<CardRecord>> {
        let (part, image) = (self.part(id)?, self.image(id)?);
        for json in [beside(&part), beside(&image)] {
            let Some(record) = read(&json) else {
                continue;
            };
            for data in [&part, &image] {
                if fs::metadata(data).is_ok_and(|m| m.len() == record.size) {
                    // The image first: its check values under the old name still lead to it.
                    fs::rename(data, &image)?;
                    fs::rename(json, beside(&image))?;
                    return Ok(Some(record));
                }
            }
        }
        Ok(None)
    }

    /// Writes the check values of an image that did not come from `otcenter-card`.
    pub fn keep(&self, id: &str, record: &CardRecord) -> StoreResult<()> {
        let mut file = File::create(beside(&self.part(id)?))?;
        file.write_all(serde_json::to_string_pretty(record)?.as_bytes())?;
        Ok(file.sync_all()?)
    }

    /// Removes an image that was not completed.
    pub fn discard(&self, id: &str) -> StoreResult<()> {
        let part = self.part(id)?;
        for path in [beside(&part), part] {
            match fs::remove_file(path) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e.into()),
                _ => {}
            }
        }
        Ok(())
    }
}

fn read(json: &Path) -> Option<CardRecord> {
    serde_json::from_slice(&fs::read(json).ok()?).ok()
}

fn beside(image: &Path) -> PathBuf {
    let mut path = image.as_os_str().to_owned();
    path.push(".json");
    path.into()
}

/// Ids become names of files, so they consist of letters and digits only.
fn checked(id: &str) -> StoreResult<&str> {
    match !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric()) {
        true => Ok(id),
        false => Err(StoreError::Invalid("id")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files() -> (tempfile::TempDir, CardFiles) {
        let dir = tempfile::tempdir().unwrap();
        let files = CardFiles::new(dir.path(), "d1").unwrap();
        (dir, files)
    }

    fn record() -> CardRecord {
        CardRecord {
            size: 3,
            sha256: "x".into(),
            unreadable: vec![],
            name: String::new(),
        }
    }

    #[test]
    fn only_a_complete_image_gets_its_name() {
        let (_dir, f) = files();
        let (part, image) = (f.part("a").unwrap(), f.image("a").unwrap());
        fs::write(&part, "ab").unwrap();
        assert_eq!(f.finish("a").unwrap(), None);
        f.keep("a", &record()).unwrap();
        assert_eq!(f.finish("a").unwrap(), None, "too short");
        f.discard("a").unwrap();
        assert_eq!(fs::read_dir(f.dir()).unwrap().count(), 0);

        fs::write(&part, "abc").unwrap();
        f.keep("a", &record()).unwrap();
        // It can be asked again, also when the first attempt stopped between two steps.
        for _ in 0..2 {
            assert_eq!(f.finish("a").unwrap(), Some(record()));
            assert!(image.exists() && beside(&image).exists());
            assert_eq!(fs::read_dir(f.dir()).unwrap().count(), 2);
        }
        fs::rename(beside(&image), beside(&part)).unwrap();
        assert_eq!(f.record("a").unwrap(), None);
        assert_eq!(f.finish("a").unwrap(), Some(record()));
        assert!(beside(&image).exists());
        f.discard("a").unwrap();
        assert!(image.exists(), "a finished image is not a leftover");
        assert_eq!(f.record("a").unwrap(), Some(record()));
        fs::remove_file(image).unwrap();
        assert_eq!(f.record("a").unwrap(), None);
    }

    #[test]
    fn names_never_leave_the_folder() {
        let (dir, f) = files();
        for id in ["", "..", "a/b", r"a\b", "a.b", "ä"] {
            assert!(f.part(id).is_err() && f.image(id).is_err());
            assert!(CardFiles::new(dir.path(), id).is_err(), "{id}");
        }
    }
}
