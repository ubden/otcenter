//! Copying in both directions. Works on anything with sectors, so tests use files.

use std::{
    fs::{File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{CardError, CardResult};

/// Copied at once; a multiple of every sector size.
const CHUNK: usize = 4 << 20;
/// Tried on its own when a chunk cannot be read; a multiple of 4096-byte sectors.
const PIECE: usize = 4096;
const MAX_UNREADABLE: usize = 1000;

/// A card or a stand-in. Positions and lengths are multiples of the sector size.
pub trait Raw {
    fn size(&self) -> u64;
    fn read_at(&mut self, at: u64, data: &mut [u8]) -> io::Result<()>;
    fn write_at(&mut self, at: u64, data: &[u8]) -> io::Result<()>;
    /// Returns when the card itself has stored everything.
    fn flush(&mut self) -> io::Result<()>;
}

/// Start and length of areas that could not be read. They are zeros in the image.
pub type Areas = Vec<(u64, u64)>;

/// Lies beside the image as JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    pub size: u64,
    pub sha256: String,
    #[serde(default)]
    pub unreadable: Areas,
}

impl Record {
    fn beside(image: &Path) -> PathBuf {
        let mut path = image.as_os_str().to_owned();
        path.push(".json");
        path.into()
    }

    /// Returns when the disk has it: a copy without its record does not count as complete.
    pub fn keep(&self, image: &Path) -> CardResult<()> {
        let text = serde_json::to_string_pretty(self).expect("plain data");
        File::create(Self::beside(image))
            .and_then(|mut file| {
                file.write_all(text.as_bytes())?;
                file.sync_all()
            })
            .map_err(CardError::file("writing the check values"))
    }

    pub fn load(image: &Path) -> CardResult<Self> {
        let text = std::fs::read(Self::beside(image))
            .map_err(CardError::file("reading the check values beside the image"))?;
        serde_json::from_slice(&text).map_err(|_| CardError::ImageDamaged)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    CheckImage,
    SaveCurrent,
    Read,
    Write,
    Verify,
}

impl Stage {
    /// The card is no longer what it was, and stopping now would leave half of something.
    pub fn changes_card(self) -> bool {
        matches!(self, Self::Write | Self::Verify)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Step {
    pub stage: Stage,
    pub done: u64,
    pub size: u64,
}

/// Called after every chunk; `false` stops the work.
type Progress<'a> = &'a mut dyn FnMut(Step) -> bool;

/// Copies the whole card into a new file.
pub fn copy_to_file(raw: &mut dyn Raw, path: &Path, progress: Progress) -> CardResult<Record> {
    copy(raw, path, Stage::Read, progress)
}

/// Complete with its record before the first byte is written: whatever happens to the card
/// afterwards, this copy can be used.
fn save_present(raw: &mut dyn Raw, path: &Path, progress: Progress) -> CardResult<Record> {
    let record = copy(raw, path, Stage::SaveCurrent, progress)?;
    let kept = match record.unreadable.is_empty() {
        // Storing gigabytes takes a while, and this is the last moment to stop.
        true => record
            .keep(path)
            .and_then(|()| step(progress, Stage::SaveCurrent, record.size, record.size)),
        false => Err(CardError::Defective),
    };
    if kept.is_err() {
        let _ = std::fs::remove_file(Record::beside(path));
        let _ = std::fs::remove_file(path);
    }
    kept.map(|()| record)
}

fn copy(raw: &mut dyn Raw, path: &Path, stage: Stage, progress: Progress) -> CardResult<Record> {
    let mut file = create(path)?;
    let result = copy_into(raw, &mut file, stage, progress);
    if result.is_err() {
        // Half an image must not be mistaken for a backup. The file is ours: it was new.
        drop(file);
        let _ = std::fs::remove_file(path);
    }
    result
}

fn copy_into(
    raw: &mut dyn Raw,
    file: &mut File,
    stage: Stage,
    progress: Progress,
) -> CardResult<Record> {
    let size = raw.size();
    let mut hash = Sha256::new();
    let mut unreadable = Areas::new();
    let mut data = vec![0; CHUNK];
    for (at, length) in chunks(size) {
        let data = &mut data[..length];
        if raw.read_at(at, data).is_err() {
            let now = Step {
                stage,
                done: at,
                size,
            };
            salvage(raw, now, data, &mut unreadable, progress)?;
        }
        hash.update(&*data);
        // Empty areas become holes, which saves room where the file system knows them.
        if data.iter().all(|b| *b == 0) {
            file.seek(SeekFrom::Current(length as i64))
                .map_err(CardError::file("writing the image"))?;
        } else {
            file.write_all(data)
                .map_err(CardError::file("writing the image"))?;
        }
        step(progress, stage, at + length as u64, size)?;
    }
    file.set_len(size)
        .and_then(|()| file.sync_all())
        .map_err(CardError::file("writing the image"))?;
    Ok(Record {
        size,
        sha256: hex(&hash.finalize()),
        unreadable,
    })
}

/// Reads what can still be read of a chunk and notes the rest.
fn salvage(
    raw: &mut dyn Raw,
    start: Step,
    data: &mut [u8],
    unreadable: &mut Areas,
    progress: Progress,
) -> CardResult<()> {
    let mut dead = true;
    for (n, piece) in data.chunks_mut(PIECE).enumerate() {
        let at = start.done + (n * PIECE) as u64;
        // A defective card takes seconds for each piece, hours for a chunk.
        step(progress, start.stage, at, start.size)?;
        if raw.read_at(at, piece).is_ok() {
            dead = false;
            continue;
        }
        piece.fill(0);
        let length = piece.len() as u64;
        match unreadable.last_mut() {
            Some((from, long)) if *from + *long == at => *long += length,
            _ => unreadable.push((at, length)),
        }
        if unreadable.len() > MAX_UNREADABLE {
            return Err(CardError::Defective);
        }
    }
    if dead {
        // When its start cannot be read either, the card was taken out. What was copied is
        // no image of it.
        let first = &mut vec![0; data.len().min(PIECE)];
        raw.read_at(0, first)
            .map_err(CardError::io("reading the card"))?;
    }
    Ok(())
}

/// Writes an image and reads it back. The present content goes to `save_current` first,
/// unless the caller says with `None` that it may be lost.
///
/// Nothing is written before the image has been checked and the present content is safe.
/// The start of the card is written last: a card pulled out halfway is then plainly empty
/// and does not start a machine with half a program.
pub fn write_back(
    raw: &mut dyn Raw,
    image: &Path,
    record: &Record,
    save_current: Option<&Path>,
    progress: Progress,
) -> CardResult<Option<Record>> {
    if !record.unreadable.is_empty() {
        return Err(CardError::ImageIncomplete);
    }
    let size = record.size;
    if raw.size() < size {
        return Err(CardError::TooSmall {
            card: raw.size(),
            image: size,
        });
    }
    let mut file = File::open(image).map_err(CardError::file("opening the image"))?;
    check(&mut file, record, progress)?;
    let saved = save_current
        .map(|path| save_present(raw, path, progress))
        .transpose()?;

    // Whoever follows the work has to know this before it happens; it is too late to stop.
    let _ = progress(Step {
        stage: Stage::Write,
        done: 0,
        size,
    });
    let writing = CardError::io;
    let mut data = vec![0; CHUNK];
    let mut parts = chunks(size);
    let first = parts.next();
    if let Some((_, length)) = first {
        raw.write_at(0, &data[..length])
            .and_then(|()| raw.flush())
            .map_err(|e| match e.kind() {
                // Only the first write says for sure that nothing has been stored.
                io::ErrorKind::ReadOnlyFilesystem => CardError::WriteProtected,
                _ => writing("writing the card")(e),
            })?;
    }
    let mut done = 0;
    for (at, length) in parts.chain(first) {
        let data = &mut data[..length];
        load(&mut file, at, data)?;
        if at == 0 {
            raw.flush().map_err(writing("writing the card"))?;
        }
        raw.write_at(at, data)
            .map_err(writing("writing the card"))?;
        done += length as u64;
        step(progress, Stage::Write, done, size)?;
    }
    raw.flush().map_err(writing("writing the card"))?;
    compare(raw, &mut file, record, progress)?;
    Ok(saved)
}

fn check(file: &mut File, record: &Record, progress: Progress) -> CardResult<()> {
    let length = file
        .metadata()
        .map_err(CardError::file("opening the image"))?
        .len();
    if length != record.size {
        return Err(CardError::ImageDamaged);
    }
    let mut hash = Sha256::new();
    let mut data = vec![0; CHUNK];
    for (at, length) in chunks(record.size) {
        load(file, at, &mut data[..length])?;
        hash.update(&data[..length]);
        step(progress, Stage::CheckImage, at + length as u64, record.size)?;
    }
    match hex(&hash.finalize()) == record.sha256 {
        true => Ok(()),
        false => Err(CardError::ImageDamaged),
    }
}

fn compare(
    raw: &mut dyn Raw,
    file: &mut File,
    record: &Record,
    progress: Progress,
) -> CardResult<()> {
    let size = record.size;
    // Everything is on the card now. If the first read fails, this is what is known about it.
    let _ = progress(Step {
        stage: Stage::Verify,
        done: 0,
        size,
    });
    let mut hash = Sha256::new();
    let mut wanted = vec![0; CHUNK];
    let mut found = vec![0; CHUNK];
    for (at, length) in chunks(size) {
        let (wanted, found) = (&mut wanted[..length], &mut found[..length]);
        load(file, at, wanted)?;
        raw.read_at(at, found)
            .map_err(CardError::io("reading the card back"))?;
        if let Some(n) = wanted.iter().zip(&*found).position(|(a, b)| a != b) {
            return Err(CardError::Differs { at: at + n as u64 });
        }
        hash.update(&*found);
        step(progress, Stage::Verify, at + length as u64, size)?;
    }
    // The file itself may have changed since it was checked.
    match hex(&hash.finalize()) == record.sha256 {
        true => Ok(()),
        false => Err(CardError::ImageDamaged),
    }
}

fn load(file: &mut File, at: u64, data: &mut [u8]) -> CardResult<()> {
    file.seek(SeekFrom::Start(at))
        .and_then(|_| file.read_exact(data))
        .map_err(CardError::file("reading the image"))
}

fn create(path: &Path) -> CardResult<File> {
    let made = OpenOptions::new().write(true).create_new(true).open(path);
    made.map_err(|e| match e.kind() {
        io::ErrorKind::AlreadyExists => CardError::Exists(path.display().to_string()),
        _ => CardError::file("creating the image")(e),
    })
}

fn step(progress: Progress, stage: Stage, done: u64, size: u64) -> CardResult<()> {
    match progress(Step { stage, done, size }) {
        true => Ok(()),
        false => Err(CardError::Stopped),
    }
}

fn chunks(size: u64) -> impl Iterator<Item = (u64, usize)> {
    (0..size)
        .step_by(CHUNK)
        .map(move |at| (at, (size - at).min(CHUNK as u64) as usize))
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
