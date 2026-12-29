//! Files that stand in for cards, for the demo plant and for tests.

use std::{
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Component, Path, PathBuf, Prefix, absolute},
    thread,
    time::Duration,
};

use crate::{Bus, CardError, CardResult, Content, Disk, Raw, look};

/// Far above the numbers of real disks, so that one is never taken for the other.
pub const FIRST: u32 = 1000;
const SECTOR: u32 = 512;
/// About 20 MB/s, like an ordinary card: progress and stopping can be seen.
const NANOSECONDS_PER_BYTE: u64 = 50;

/// The files as cards, named after the files. What is not an ordinary file is left out.
pub fn list(files: &[PathBuf]) -> Vec<Disk> {
    (FIRST..)
        .zip(files)
        .filter_map(|(number, path)| {
            let size = plain_file(path)?;
            let found = File::open(path).map(|mut f| look(&mut f));
            let (volumes, content) = found.unwrap_or_default();
            Some(Disk {
                number,
                name: path.file_stem()?.to_string_lossy().into_owned(),
                serial: String::new(),
                bus: Bus::Virtual,
                removable: true,
                size,
                sector: SECTOR,
                volumes,
                holds: vec![],
                content,
            })
        })
        .collect()
}

/// Size of an ordinary file. Names such as `\\.\PhysicalDrive0` are devices and never opened.
fn plain_file(path: &Path) -> Option<u64> {
    let path = absolute(path).ok()?;
    if let Some(Component::Prefix(prefix)) = path.components().next()
        && matches!(prefix.kind(), Prefix::DeviceNS(_) | Prefix::Verbatim(_))
    {
        return None;
    }
    let about = fs::metadata(path).ok()?;
    about.is_file().then_some(about.len())
}

struct TrialCard {
    file: File,
    size: u64,
}

/// Like a real card it cannot be written while somebody reads it, or read while it is written.
pub fn open(files: &[PathBuf], disk: &Disk, write: bool) -> CardResult<Box<dyn Raw>> {
    let opening = CardError::io;
    let path = disk
        .number
        .checked_sub(FIRST)
        .and_then(|n| files.get(n as usize))
        .ok_or(CardError::NotFound(disk.number))?;
    let file = File::options()
        .read(true)
        .write(write)
        .open(path)
        .map_err(|e| match e.kind() {
            // A file that is marked as read-only.
            io::ErrorKind::PermissionDenied if write => CardError::WriteProtected,
            _ => opening("opening the card")(e),
        })?;
    let locked = match write {
        true => file.try_lock(),
        false => file.try_lock_shared(),
    };
    locked.map_err(|e| match e {
        fs::TryLockError::WouldBlock => CardError::InUse,
        fs::TryLockError::Error(e) => opening("opening the card")(e),
    })?;
    Ok(Box::new(TrialCard {
        file,
        size: disk.size,
    }))
}

impl TrialCard {
    fn turn_to(&mut self, at: u64, length: usize) -> io::Result<()> {
        thread::sleep(Duration::from_nanos(length as u64 * NANOSECONDS_PER_BYTE));
        self.file.seek(SeekFrom::Start(at)).map(|_| ())
    }
}

impl Raw for TrialCard {
    fn size(&self) -> u64 {
        self.size
    }

    fn read_at(&mut self, at: u64, data: &mut [u8]) -> io::Result<()> {
        self.turn_to(at, data.len())?;
        self.file.read_exact(data)
    }

    fn write_at(&mut self, at: u64, data: &[u8]) -> io::Result<()> {
        self.turn_to(at, data.len())?;
        self.file.write_all(data)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.sync_all()
    }
}

const README: &[u8] = b"This is a trial card of OTCenter. It was not copied from a machine.\r\n";

/// Makes a new file with one partition and a small FAT16 volume.
pub fn make(path: &Path, megabytes: u32, content: Option<Content>) -> CardResult<()> {
    let mut files: Vec<(&[u8; 11], &[u8])> = vec![(b"README  TXT", README)];
    files.extend(match content {
        Some(Content::Simatic) => vec![
            (b"S7_JOB  S7S", &b"PROGRAM"[..]),
            (b"CRDINFO BIN", &b"trial"[..]),
        ],
        Some(Content::Raspberry) => vec![
            (b"CONFIG  TXT", &b"# trial\n"[..]),
            (b"CMDLINE TXT", &b"trial\n"[..]),
        ],
        None => vec![],
    });
    let writing = CardError::io;
    let mut file = File::create_new(path).map_err(|e| match e.kind() {
        io::ErrorKind::AlreadyExists => CardError::Exists(path.display().to_string()),
        _ => writing("creating the trial card")(e),
    })?;
    let made = fill(&mut file, megabytes.clamp(4, 64), &files);
    if made.is_err() {
        drop(file);
        let _ = fs::remove_file(path);
    }
    made.map_err(writing("writing the trial card"))
}

fn fill(file: &mut File, megabytes: u32, files: &[(&[u8; 11], &[u8])]) -> io::Result<()> {
    const SECTORS_PER_MB: u32 = 2048;
    const TOP: usize = 512;
    let total = (megabytes - 1) * SECTORS_PER_MB;
    let per_cluster = total.div_ceil(65_000).next_power_of_two();
    let table_length = ((total / per_cluster + 2) * 2).div_ceil(SECTOR);
    let at = |sector: u32| u64::from(SECTORS_PER_MB + sector) * u64::from(SECTOR);
    file.set_len(u64::from(megabytes) << 20)?;

    let mut first = [0; 512];
    first[446 + 4] = 0x0E;
    first[446 + 8..446 + 12].copy_from_slice(&SECTORS_PER_MB.to_le_bytes());
    first[446 + 12..446 + 16].copy_from_slice(&total.to_le_bytes());
    first[510..].copy_from_slice(&[0x55, 0xAA]);
    put(file, 0, &first)?;

    let mut boot = [0; 512];
    boot[..11].copy_from_slice(b"\xEB\x3C\x90OTCENTER");
    boot[11..13].copy_from_slice(&(SECTOR as u16).to_le_bytes());
    boot[13] = per_cluster as u8;
    boot[14] = 1;
    boot[16] = 2;
    boot[17..19].copy_from_slice(&(TOP as u16).to_le_bytes());
    boot[21] = 0xF8;
    boot[22..24].copy_from_slice(&(table_length as u16).to_le_bytes());
    boot[24] = 63;
    boot[26] = 255;
    boot[28..32].copy_from_slice(&SECTORS_PER_MB.to_le_bytes());
    boot[32..36].copy_from_slice(&total.to_le_bytes());
    boot[36] = 0x80;
    boot[38] = 0x29;
    boot[43..62].copy_from_slice(b"TRIAL CARD FAT16   ");
    boot[510..].copy_from_slice(&[0x55, 0xAA]);
    put(file, at(0), &boot)?;

    let mut table = vec![0xF8, 0xFF, 0xFF, 0xFF];
    let mut folder = vec![0; 32 * (files.len() + 1)];
    folder[..12].copy_from_slice(b"TRIAL CARD \x08");
    let top = 1 + 2 * table_length;
    let data = top + (TOP as u32 * 32) / SECTOR;
    for (n, (name, text)) in (0u32..).zip(files) {
        // Each file fits into one cluster.
        table.extend([0xFF, 0xFF]);
        let entry = &mut folder[32 * (n as usize + 1)..][..32];
        entry[..11].copy_from_slice(*name);
        entry[11] = 0x20;
        entry[26..28].copy_from_slice(&(n as u16 + 2).to_le_bytes());
        entry[28..].copy_from_slice(&(text.len() as u32).to_le_bytes());
        put(file, at(data + n * per_cluster), text)?;
    }
    put(file, at(1), &table)?;
    put(file, at(1 + table_length), &table)?;
    put(file, at(top), &folder)?;
    file.sync_all()
}

fn put(file: &mut File, at: u64, data: &[u8]) -> io::Result<()> {
    file.seek(SeekFrom::Start(at))?;
    file.write_all(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trial_card_looks_like_the_real_thing() {
        let dir = tempfile::tempdir().unwrap();
        let kinds = [None, Some(Content::Simatic), Some(Content::Raspberry)];
        let files: Vec<_> = (0..3)
            .map(|n| dir.path().join(format!("Card {n}.card")))
            .collect();
        for (path, content) in files.iter().zip(kinds) {
            make(path, 4, content).unwrap();
            assert!(matches!(make(path, 4, content), Err(CardError::Exists(_))));
        }
        let cards = list(&files);
        for (n, card) in cards.iter().enumerate() {
            assert_eq!(card.number, FIRST + n as u32);
            assert_eq!(card.name, format!("Card {n}"));
            assert_eq!((card.bus, card.size), (Bus::Virtual, 4 << 20));
            assert_eq!(card.content, kinds[n]);
            assert_eq!(card.volumes[0].label, "TRIAL CARD");
        }
    }

    #[test]
    #[cfg(windows)]
    fn a_device_is_no_trial_card() {
        // Not a disk on purpose: nothing would happen even if this went wrong.
        for name in ["NUL", r"\\.\NUL", r"\\?\GLOBALROOT\Device\Null", "."] {
            assert!(list(&[name.into()]).is_empty(), "{name}");
        }
    }
}
