//! Where a second copy lies, as a few operations with files. A folder is the first kind;
//! another one, such as SFTP, needs nothing but its own [`Place`].

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    time::Duration,
};

use super::share::Login;

/// Paths are relative, with `/` between their parts.
pub trait Place: Send + Sync {
    /// Size of a file, `None` when there is none.
    fn size(&self, path: &str) -> io::Result<Option<u64>>;
    /// Names in a folder; nothing when the folder is missing. The name of a folder ends with `/`.
    fn list(&self, folder: &str) -> io::Result<Vec<String>>;
    /// Reads what really lies there, not what this computer remembers of it.
    fn read(&self, path: &str) -> io::Result<Box<dyn Read + Send>>;
    /// Opens a file for writing behind its first `keep` bytes, and makes the folders above it.
    fn write(&self, path: &str, keep: u64) -> io::Result<Box<dyn Output>>;
    /// Gives a file another name in one step, also when there is one of that name.
    fn rename(&self, from: &str, to: &str) -> io::Result<()>;
    fn remove(&self, path: &str) -> io::Result<()>;
    /// Free and total bytes, where this can be asked.
    fn room(&self) -> Option<(u64, u64)>;
}

pub trait Output: Write + Send {
    /// Returns once everything has reached the disk.
    fn finish(self: Box<Self>) -> io::Result<()>;
}

/// Another disk, or a share that Windows reaches by its name.
pub struct Folder {
    root: PathBuf,
    /// Ends together with the work.
    _login: Option<Login>,
}

impl Folder {
    /// The folder has to be there. It is not made, because then an unplugged disk whose letter
    /// now belongs to another one would get a copy without anybody noticing.
    pub fn open(root: &Path, login: Option<Login>) -> io::Result<Self> {
        match fs::metadata(root)?.is_dir() {
            true => Ok(Self {
                root: root.into(),
                _login: login,
            }),
            false => Err(io::ErrorKind::NotADirectory.into()),
        }
    }

    fn at(&self, path: &str) -> PathBuf {
        path.split('/')
            .fold(self.root.clone(), |dir, part| dir.join(part))
    }
}

/// Virus scanners and indexers hold a new file for a moment.
fn patiently<T>(mut work: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    let mut pause = Duration::from_millis(50);
    loop {
        match work() {
            Err(e) if is_held(&e) && pause < Duration::from_secs(2) => {
                std::thread::sleep(pause);
                pause *= 2;
            }
            done => return done,
        }
    }
}

/// Used by another program. Windows also says "access denied" while a file is on its way out.
fn is_held(e: &io::Error) -> bool {
    cfg!(windows) && matches!(e.raw_os_error(), Some(5 | 32 | 33))
}

impl Place for Folder {
    fn size(&self, path: &str) -> io::Result<Option<u64>> {
        match fs::metadata(self.at(path)) {
            Ok(m) if m.is_file() => Ok(Some(m.len())),
            Ok(_) => Ok(None),
            // A folder that is gone altogether is something else than a missing file.
            Err(e) if e.kind() == io::ErrorKind::NotFound => fs::metadata(&self.root).map(|_| None),
            Err(e) => Err(e),
        }
    }

    fn list(&self, folder: &str) -> io::Result<Vec<String>> {
        let entries = match fs::read_dir(self.at(folder)) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                return fs::metadata(&self.root).map(|_| vec![]);
            }
            other => other?,
        };
        let mut names = vec![];
        for entry in entries {
            let entry = entry?;
            // Names that are no text are not ours.
            if let Ok(name) = entry.file_name().into_string() {
                let end = if entry.file_type()?.is_dir() { "/" } else { "" };
                names.push(name + end);
            }
        }
        names.sort();
        Ok(names)
    }

    fn read(&self, path: &str) -> io::Result<Box<dyn Read + Send>> {
        let path = self.at(path);
        patiently(|| direct::open(&path))
    }

    fn write(&self, path: &str, keep: u64) -> io::Result<Box<dyn Output>> {
        let path = self.at(path);
        if let Some(dir) = path.parent().filter(|d| !d.is_dir()) {
            fs::metadata(&self.root)?;
            fs::create_dir_all(dir)?;
        }
        let mut options = OpenOptions::new();
        options.write(true).create(true).truncate(false);
        // One writer: another target, or the old computer, may lead to the same folder.
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            use windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ;
            options.share_mode(FILE_SHARE_READ);
        }
        let mut file = patiently(|| options.open(&path))?;
        // Some shares know no locks; there it stays without.
        #[cfg(unix)]
        if let Err(fs::TryLockError::WouldBlock) = file.try_lock() {
            return Err(io::ErrorKind::ResourceBusy.into());
        }
        file.set_len(keep)?;
        file.seek(SeekFrom::Start(keep))?;
        Ok(Box::new(file))
    }

    fn rename(&self, from: &str, to: &str) -> io::Result<()> {
        let (from, to) = (self.at(from), self.at(to));
        if let Some(dir) = to.parent() {
            fs::create_dir_all(dir)?;
        }
        patiently(|| fs::rename(&from, &to))
    }

    fn remove(&self, path: &str) -> io::Result<()> {
        let path = self.at(path);
        patiently(|| fs::remove_file(&path))
    }

    fn room(&self) -> Option<(u64, u64)> {
        super::disk::room(&self.root)
    }
}

impl Output for File {
    fn finish(self: Box<Self>) -> io::Result<()> {
        self.sync_all()
    }
}

#[cfg(windows)]
mod direct {
    //! Reading past the memory of Windows. Otherwise a file that was just written would be
    //! compared with what is still in memory, and a bad disk or cable would go unnoticed.
    use std::{
        fs::{File, OpenOptions},
        io::{self, Read},
        os::windows::fs::OpenOptionsExt,
        path::Path,
    };

    use windows_sys::Win32::Storage::FileSystem::{
        FILE_FLAG_NO_BUFFERING, FILE_FLAG_SEQUENTIAL_SCAN,
    };

    /// Offsets, lengths and memory have to be multiples of a sector; 4096 fits every disk.
    const SECTOR: usize = 4096;
    const PIECE: usize = 1 << 20;

    struct Direct {
        file: File,
        memory: Vec<u8>,
        start: usize,
        from: usize,
        until: usize,
        ended: bool,
    }

    pub fn open(path: &Path) -> io::Result<Box<dyn Read + Send>> {
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(FILE_FLAG_NO_BUFFERING)
            .open(path);
        let file = match file {
            // Some file systems do not offer this.
            Err(e) if matches!(e.raw_os_error(), Some(1 | 50 | 87)) => {
                let file = OpenOptions::new()
                    .read(true)
                    .custom_flags(FILE_FLAG_SEQUENTIAL_SCAN)
                    .open(path)?;
                return Ok(Box::new(file));
            }
            other => other?,
        };
        let memory = vec![0; PIECE + SECTOR];
        let start = memory.as_ptr().align_offset(SECTOR);
        Ok(Box::new(Direct {
            file,
            memory,
            start,
            from: 0,
            until: 0,
            ended: false,
        }))
    }

    impl Read for Direct {
        fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
            if self.from == self.until && !self.ended {
                let piece = &mut self.memory[self.start..self.start + PIECE];
                (self.from, self.until) = (0, self.file.read(piece)?);
                // Only the end of a file is no whole sector, and nothing can be read behind it.
                self.ended = !self.until.is_multiple_of(SECTOR) || self.until == 0;
            }
            let n = out.len().min(self.until - self.from);
            let at = self.start + self.from;
            out[..n].copy_from_slice(&self.memory[at..at + n]);
            self.from += n;
            Ok(n)
        }
    }
}

#[cfg(not(windows))]
mod direct {
    use std::{fs::File, io, path::Path};

    pub fn open(path: &Path) -> io::Result<Box<dyn io::Read + Send>> {
        Ok(Box::new(File::open(path)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_gives_back_what_was_written() {
        let dir = tempfile::tempdir().unwrap();
        let place = Folder::open(dir.path(), None).unwrap();
        // Around the sizes at which reading without buffers changes its step.
        for size in [
            0,
            1,
            4095,
            4096,
            4097,
            1 << 20,
            (1 << 20) + 1,
            3 * (1 << 20),
        ] {
            let data: Vec<u8> = (0..size).map(|i| (i % 251) as u8).collect();
            let mut out = place.write("a/b/new", 0).unwrap();
            out.write_all(&data).unwrap();
            out.finish().unwrap();
            place.rename("a/b/new", "c/file").unwrap();
            assert_eq!(place.size("a/b/new").unwrap(), None);
            assert_eq!(place.size("c/file").unwrap(), Some(size));
            let mut back = vec![];
            place
                .read("c/file")
                .unwrap()
                .read_to_end(&mut back)
                .unwrap();
            assert!(back == data, "{size}");
        }
        assert_eq!(place.list("").unwrap(), ["a/", "c/"]);
        assert_eq!(place.list("c").unwrap(), ["file"]);
        assert!(place.list("nowhere").unwrap().is_empty());
        assert!(place.room().is_none_or(|(free, total)| free <= total));

        let mut out = place.write("c/file", 2).unwrap();
        out.write_all(b"xyz").unwrap();
        out.finish().unwrap();
        assert_eq!(fs::read(dir.path().join("c/file")).unwrap(), b"\x00\x01xyz");
        place.remove("c/file").unwrap();
        assert_eq!(place.size("c/file").unwrap(), None);
    }

    #[cfg(windows)]
    #[test]
    fn a_file_has_one_writer() {
        let dir = tempfile::tempdir().unwrap();
        let place = Folder::open(dir.path(), None).unwrap();
        let first = place.write("a", 0).unwrap();
        let second = place.write("a", 0).err().unwrap();
        assert_eq!(second.raw_os_error(), Some(32));
        assert!(place.rename("a", "b").is_err());
        first.finish().unwrap();
        place.rename("a", "b").unwrap();
    }

    #[test]
    fn a_folder_that_vanished_is_not_an_empty_one() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("disk");
        assert!(Folder::open(&root, None).is_err(), "and is not made");
        fs::create_dir(&root).unwrap();
        let place = Folder::open(&root, None).unwrap();
        fs::remove_dir(&root).unwrap();
        assert!(place.size("a").is_err());
        assert!(place.list("a").is_err());
        assert!(place.write("a/b", 0).is_err());
        assert!(!root.exists());
    }
}
