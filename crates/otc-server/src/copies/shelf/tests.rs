use std::{
    fs,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicU32, AtomicU64},
    },
};

use super::*;
use crate::copies::place::{Folder, Output};

/// What goes wrong at the target.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fault {
    /// The error of the system with this number, once so many bytes were written.
    Error(i32, u64),
    /// The disk accepts everything and keeps something else, so many times.
    Lies(u32),
    /// The file cannot be read at one place any more.
    Unreadable,
}

/// A folder that fails on purpose.
struct Bad {
    folder: Folder,
    fault: Fault,
    written: Arc<AtomicU64>,
    lies: AtomicU32,
}

struct BadOutput {
    out: Box<dyn Output>,
    fault: Fault,
    written: Arc<AtomicU64>,
    lies: bool,
}

fn error(number: i32) -> io::Error {
    // The numbers are those of Windows.
    match cfg!(windows) {
        true => io::Error::from_raw_os_error(number),
        false => match number {
            5 => io::ErrorKind::PermissionDenied.into(),
            32 => io::ErrorKind::ResourceBusy.into(),
            112 => io::ErrorKind::StorageFull.into(),
            23 => io::ErrorKind::InvalidData.into(),
            _ => io::ErrorKind::NotConnected.into(),
        },
    }
}

impl Write for BadOutput {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if let Fault::Error(number, after) = self.fault
            && self.written.load(Ordering::Relaxed) >= after
        {
            return Err(error(number));
        }
        self.written
            .fetch_add(bytes.len() as u64, Ordering::Relaxed);
        if self.lies {
            let mut other = bytes.to_vec();
            other[0] ^= 1;
            self.out.write_all(&other)?;
        } else {
            self.out.write_all(bytes)?;
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.out.flush()
    }
}

impl Output for BadOutput {
    fn finish(self: Box<Self>) -> io::Result<()> {
        self.out.finish()
    }
}

impl Place for Bad {
    fn size(&self, path: &str) -> io::Result<Option<u64>> {
        self.folder.size(path)
    }
    fn list(&self, folder: &str) -> io::Result<Vec<String>> {
        self.folder.list(folder)
    }
    fn read(&self, path: &str) -> io::Result<Box<dyn Read + Send>> {
        match self.fault {
            Fault::Unreadable => Err(error(23)),
            _ => self.folder.read(path),
        }
    }
    fn write(&self, path: &str, keep: u64) -> io::Result<Box<dyn Output>> {
        let left = self.lies.load(Ordering::Relaxed);
        self.lies.store(left.saturating_sub(1), Ordering::Relaxed);
        Ok(Box::new(BadOutput {
            out: self.folder.write(path, keep)?,
            fault: self.fault,
            written: self.written.clone(),
            lies: left > 0,
        }))
    }
    fn rename(&self, from: &str, to: &str) -> io::Result<()> {
        self.folder.rename(from, to)
    }
    fn remove(&self, path: &str) -> io::Result<()> {
        self.folder.remove(path)
    }
    fn room(&self) -> Option<(u64, u64)> {
        None
    }
}

struct Bench {
    dir: tempfile::TempDir,
    source: PathBuf,
    data: Vec<u8>,
    sha256: String,
}

const PATH: &str = "objects/ab/cd/file";

impl Bench {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("disk")).unwrap();
        let data: Vec<u8> = (0..5 * PIECE + 77).map(|i| (i % 253) as u8).collect();
        let source = dir.path().join("source");
        fs::write(&source, &data).unwrap();
        let mut hash = Sha256::new();
        hash.update(&data);
        Self {
            dir,
            source,
            data,
            sha256: hex(hash),
        }
    }

    fn folder(&self) -> Folder {
        Folder::open(&self.dir.path().join("disk"), None).unwrap()
    }

    fn sound(&self) -> Shelf {
        Shelf::of(Box::new(self.folder()), "one")
    }

    fn bad(&self, fault: Fault) -> Shelf {
        let lies = match fault {
            Fault::Lies(times) => times,
            _ => 0,
        };
        let bad = Bad {
            folder: self.folder(),
            fault,
            written: Arc::default(),
            lies: lies.into(),
        };
        Shelf::of(Box::new(bad), "one")
    }

    fn at(&self, path: &str) -> PathBuf {
        self.dir.path().join("disk/OTCenter/one").join(path)
    }

    fn part(&self) -> PathBuf {
        self.at(&format!("incoming/{}.part", self.sha256))
    }

    fn put(&self, shelf: &Shelf) -> Result<CopyFile, Trouble> {
        shelf.put(PATH, &self.source, Some(&self.sha256), &pace(&NEVER))
    }

    fn is_there(&self) -> bool {
        fs::read(self.at(PATH)).is_ok_and(|d| d == self.data)
    }
}

static NEVER: AtomicBool = AtomicBool::new(false);

fn pace(stop: &AtomicBool) -> Pace<'_> {
    Pace {
        stop,
        moved: &|_| {},
    }
}

#[test]
fn a_failure_in_the_middle_leaves_no_half_file_and_goes_on_later() {
    let after = 2 * PIECE as u64;
    for (number, code) in [
        (64, trouble::UNREACHABLE),
        (5, trouble::DENIED),
        (32, trouble::LOCKED),
    ] {
        let b = Bench::new();
        let failed = b.put(&b.bad(Fault::Error(number, after))).unwrap_err();
        assert_eq!(failed.code, code);
        assert!(!b.at(PATH).exists());
        assert_eq!(fs::metadata(b.part()).unwrap().len(), after);

        // Only the rest is written.
        let count = Arc::<AtomicU64>::default();
        let shelf = Shelf::of(
            Box::new(Bad {
                folder: b.folder(),
                fault: Fault::Lies(0),
                written: count.clone(),
                lies: 0.into(),
            }),
            "one",
        );
        b.put(&shelf).unwrap();
        assert_eq!(count.load(Ordering::Relaxed), b.data.len() as u64 - after);
        assert!(b.is_there() && !b.part().exists());
    }
}

#[test]
fn a_full_disk_gets_its_room_back() {
    let b = Bench::new();
    let failed = b.put(&b.bad(Fault::Error(112, PIECE as u64))).unwrap_err();
    assert_eq!(failed.code, trouble::FULL);
    assert!(!b.at(PATH).exists() && !b.part().exists());
}

#[test]
fn what_was_written_is_read_back() {
    let b = Bench::new();
    let failed = b.put(&b.bad(Fault::Lies(9))).unwrap_err();
    assert_eq!(failed.code, trouble::WRONG_CONTENT);
    assert!(!b.at(PATH).exists() && !b.part().exists());
    // Once can be an accident.
    b.put(&b.bad(Fault::Lies(1))).unwrap();
    assert!(b.is_there());
}

#[test]
fn a_stopped_copy_goes_on_where_it_was() {
    let b = Bench::new();
    let stop = AtomicBool::new(false);
    let seen = std::cell::Cell::new(0);
    let moved = |bytes| {
        seen.set(seen.get() + bytes);
        stop.store(seen.get() >= 3 * PIECE as u64, Ordering::Relaxed);
    };
    let pace = Pace {
        stop: &stop,
        moved: &moved,
    };
    let stopped = b.sound().put(PATH, &b.source, Some(&b.sha256), &pace);
    assert_eq!(stopped.unwrap_err().code, trouble::STOPPED);
    let kept = fs::metadata(b.part()).unwrap().len();
    assert!(kept >= 3 * PIECE as u64 && kept < b.data.len() as u64);
    b.put(&b.sound()).unwrap();
    assert!(b.is_there());

    // Whatever lies there under the temporary name, only the right content gets the real one.
    fs::remove_file(b.at(PATH)).unwrap();
    fs::write(b.part(), vec![7; 2 * PIECE]).unwrap();
    b.put(&b.sound()).unwrap();
    assert!(b.is_there());
}

#[test]
fn a_damaged_original_does_not_travel() {
    let b = Bench::new();
    fs::write(&b.source, b"encrypted by somebody").unwrap();
    let failed = b.put(&b.sound()).unwrap_err();
    assert_eq!(failed.code, trouble::SOURCE_DAMAGED);
    fs::remove_file(&b.source).unwrap();
    let failed = b.put(&b.sound()).unwrap_err();
    assert_eq!(failed.code, trouble::SOURCE_MISSING);
    assert!(!b.at(PATH).exists() && !b.part().exists());
}

#[test]
fn a_shorter_original_does_not_push_a_sound_file_aside() {
    let b = Bench::new();
    let file = b.put(&b.sound()).unwrap();
    fs::write(&b.source, b"encrypted by somebody").unwrap();
    // Nobody knows that it is there, such as after the target was added again.
    assert_eq!(b.put(&b.sound()), Ok(file));
    assert!(b.is_there() && !b.at("damaged").exists());
}

#[test]
fn a_damaged_file_is_kept_aside_and_replaced() {
    let b = Bench::new();
    let file = b.put(&b.sound()).unwrap();
    assert_eq!(b.sound().verify(&file, &pace(&NEVER)), Ok(Found::Sound));
    let unreadable = b.bad(Fault::Unreadable).verify(&file, &pace(&NEVER));
    assert_eq!(unreadable, Ok(Found::Damaged));
    let mut other = b.data.clone();
    other[4711] ^= 1;
    fs::write(b.at(PATH), &other).unwrap();
    assert_eq!(b.sound().verify(&file, &pace(&NEVER)), Ok(Found::Damaged));

    b.put(&b.sound()).unwrap();
    assert!(b.is_there());
    let aside = b.sound().list("damaged").unwrap();
    assert_eq!(aside.len(), 1);
    assert!(fs::read(b.at("damaged").join(&aside[0])).unwrap() == other);
}

#[test]
fn only_a_few_files_may_be_replaced_or_deleted() {
    let b = Bench::new();
    let shelf = b.sound();
    b.put(&shelf).unwrap();
    for path in [
        PATH,
        "images/device/image.img",
        "plans/abc",
        "history/d.git/objects/pack/pack-1.pack",
        "history/d.git/objects/pack/pack-1.idx",
        "damaged/x",
        "other.key",
        "plans/recovery-0123456789ab.key",
        "../two/README.txt",
        "",
    ] {
        assert!(shelf.remove(path).is_err(), "{path}");
        assert!(shelf.put_small(path, b"x").is_err(), "{path}");
    }
    assert!(b.is_there());
    for path in [
        "README.txt",
        "installation.json",
        "recovery.key",
        "recovery-0123456789ab.key",
        "history/d.git/HEAD",
        "history/d.git/config",
        "history/d.git/refs/heads/device",
    ] {
        shelf.put_small(path, b"1").unwrap();
        shelf.put_small(path, b"2").unwrap();
        assert_eq!(fs::read(b.at(path)).unwrap(), b"2");
        assert!(shelf.remove(path).is_err(), "{path}");
    }
    for path in ["database/2026-12-29.db", "screens/a.vnc", "incoming/a.part"] {
        shelf.put_small(path, b"1").unwrap();
        shelf.remove(path).unwrap();
        assert!(!b.at(path).exists());
    }
}
