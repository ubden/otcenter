use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::{Duration, SystemTime},
};

use sha2::{Digest, Sha256};

use crate::{Repo, StoreError, StoreResult, new_id};

/// A second copy that may still have what is missing or damaged here. Both say whether they
/// could put it back. Never called while the database is held.
pub trait Rescue: Send + Sync {
    fn object(&self, sha256: &str, to: &Blobs) -> bool;
    fn history(&self, device_id: &str, to: &Repo) -> bool;
}

/// Original files, byte for byte, named by their SHA-256. The folder layout is that of
/// Git LFS, so the pointers in the history repositories work with ordinary git tools.
#[derive(Clone)]
pub struct Blobs {
    dir: PathBuf,
    rescue: Option<Arc<dyn Rescue>>,
}

/// Held while a file is removed because nobody needs it, and while somebody says that it is
/// needed again.
fn removal() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Makes a file young, which keeps [`Blobs::remove_unused`] away from it. `false` when it is
/// not there.
fn touch(path: &Path) -> bool {
    let _held = removal();
    let now = |file: File| file.set_modified(SystemTime::now());
    (File::options().write(true).open(path).and_then(now)).is_ok()
}

fn hex(digest: impl AsRef<[u8]>) -> String {
    digest.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

impl Blobs {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir, rescue: None }
    }

    pub(crate) fn with_rescue(self, rescue: Arc<dyn Rescue>) -> Self {
        Self {
            rescue: Some(rescue),
            ..self
        }
    }

    /// Where the content with this hash lies, whether it exists or not.
    pub fn path(&self, sha256: &str) -> StoreResult<PathBuf> {
        let valid = sha256.len() == 64 && sha256.bytes().all(|b| b.is_ascii_hexdigit());
        if !valid {
            return Err(StoreError::Invalid("hash"));
        }
        Ok(self.dir.join(&sha256[..2]).join(&sha256[2..4]).join(sha256))
    }

    /// Whoever asks wants to use it, so it is safe for a day.
    pub fn has(&self, sha256: &str) -> bool {
        self.path(sha256).is_ok_and(|p| touch(&p) || p.is_file())
    }

    /// Removes a content that nobody needs any more, unless somebody has stored it or asked for
    /// it within this time. Returns whether it is gone.
    pub fn remove_unused(&self, sha256: &str, age: Duration) -> StoreResult<bool> {
        let path = self.path(sha256)?;
        let _held = removal();
        let changed = match fs::metadata(&path) {
            Ok(file) => file.modified()?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(true),
            Err(e) => return Err(e.into()),
        };
        // A clock that was set back makes files from the future. They stay for now.
        if changed.elapsed().is_ok_and(|t| t >= age) {
            fs::remove_file(&path)?;
            return Ok(true);
        }
        Ok(false)
    }

    /// Removes what a server left half stored when it ended in the middle of it.
    pub fn sweep(&self, age: Duration) -> StoreResult<()> {
        let entries = match fs::read_dir(self.dir.join("incoming")) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e.into()),
        };
        for entry in entries {
            let entry = entry?;
            let changed = entry.metadata().and_then(|m| m.modified());
            // One that is being written is young, and may be gone by now.
            if changed.is_ok_and(|t| t.elapsed().is_ok_and(|t| t >= age)) {
                let _ = fs::remove_file(entry.path());
            }
        }
        Ok(())
    }

    pub fn put(&self, bytes: &[u8]) -> StoreResult<String> {
        Ok(self.put_from(bytes)?.0)
    }

    pub fn put_file(&self, path: &Path) -> StoreResult<(String, u64)> {
        self.put_from(File::open(path)?)
    }

    /// Stores everything the reader yields and returns its hash and size.
    pub fn put_from(&self, mut from: impl Read) -> StoreResult<(String, u64)> {
        let incoming = self.dir.join("incoming");
        fs::create_dir_all(&incoming)?;
        let temp = incoming.join(new_id());
        let written = (|| {
            let mut out = File::create_new(&temp)?;
            let (mut hash, mut size) = (Sha256::new(), 0);
            let mut buffer = vec![0; 256 * 1024];
            loop {
                let n = match from.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(n) => n,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(e) => return Err(e),
                };
                hash.update(&buffer[..n]);
                out.write_all(&buffer[..n])?;
                size += n as u64;
            }
            out.sync_all()?;
            Ok((hex(hash.finalize()), size))
        })();
        let result = written.map_err(StoreError::from).and_then(|(sha, size)| {
            let target = self.path(&sha)?;
            // Good content also takes the place of a damaged file.
            if !touch(&target) || self.check(&sha).is_err() {
                fs::create_dir_all(target.parent().unwrap_or(&self.dir))?;
                if let Err(e) = fs::rename(&temp, &target) {
                    // Another program may hold the good file open.
                    self.check(&sha).map_err(|_| e)?;
                }
            }
            Ok((sha, size))
        });
        let _ = fs::remove_file(&temp);
        result
    }

    /// Tries again after a second copy has put the file back.
    fn rescued<T>(&self, sha256: &str, read: impl Fn() -> StoreResult<T>) -> StoreResult<T> {
        match read() {
            Err(StoreError::Conflict("file_damaged" | "file_missing"))
                if (self.rescue.as_ref()).is_some_and(|r| r.object(sha256, self)) =>
            {
                read()
            }
            other => other,
        }
    }

    /// Reads the content and proves that it is still what was stored.
    pub fn get(&self, sha256: &str) -> StoreResult<Vec<u8>> {
        self.rescued(sha256, || self.read(sha256))
    }

    /// Checks the stored file without loading it into memory and returns its path.
    pub fn verified(&self, sha256: &str) -> StoreResult<PathBuf> {
        self.rescued(sha256, || self.check(sha256))
    }

    fn read(&self, sha256: &str) -> StoreResult<Vec<u8>> {
        let bytes = fs::read(self.found(sha256)?)?;
        if hex(Sha256::digest(&bytes)) != sha256 {
            return Err(StoreError::Conflict("file_damaged"));
        }
        Ok(bytes)
    }

    /// Like [`Blobs::verified`], but asks no second copy.
    pub fn check(&self, sha256: &str) -> StoreResult<PathBuf> {
        let path = self.found(sha256)?;
        let mut hash = Sha256::new();
        io::copy(&mut File::open(&path)?, &mut HashWriter(&mut hash))?;
        if hex(hash.finalize()) != sha256 {
            return Err(StoreError::Conflict("file_damaged"));
        }
        Ok(path)
    }

    fn found(&self, sha256: &str) -> StoreResult<PathBuf> {
        let path = self.path(sha256)?;
        if path.is_file() {
            Ok(path)
        } else {
            Err(StoreError::Conflict("file_missing"))
        }
    }
}

struct HashWriter<'a>(&'a mut Sha256);

impl Write for HashWriter<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.update(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_is_stored_once_and_checked_when_read() {
        let dir = tempfile::tempdir().unwrap();
        let blobs = Blobs::new(dir.path().join("objects"));
        let sha = blobs.put(b"abc").unwrap();
        assert!(sha.starts_with("ba7816bf"));
        assert_eq!(blobs.put(b"abc").unwrap(), sha);
        assert_eq!(blobs.get(&sha).unwrap(), b"abc");
        let path = blobs.path(&sha).unwrap();
        assert!(path.ends_with(format!("ba/78/{sha}")));
        assert_eq!(
            fs::read_dir(dir.path().join("objects/incoming"))
                .unwrap()
                .count(),
            0
        );

        fs::write(&path, b"abd").unwrap();
        assert!(matches!(
            blobs.get(&sha),
            Err(StoreError::Conflict("file_damaged"))
        ));
        assert!(matches!(
            blobs.verified(&sha),
            Err(StoreError::Conflict("file_damaged"))
        ));
        // The same program comes once more, for example from the device.
        assert_eq!(blobs.put(b"abc").unwrap(), sha);
        assert_eq!(blobs.get(&sha).unwrap(), b"abc");
        fs::remove_file(&path).unwrap();
        assert!(matches!(
            blobs.get(&sha),
            Err(StoreError::Conflict("file_missing"))
        ));
        assert!(blobs.path("../../otcenter.db").is_err());
    }

    #[test]
    fn only_old_content_is_removed() {
        let dir = tempfile::tempdir().unwrap();
        let blobs = Blobs::new(dir.path().join("objects"));
        let day = Duration::from_secs(86_400);
        let sha = blobs.put(b"abc").unwrap();
        let path = blobs.path(&sha).unwrap();
        let grow_old = || {
            let file = File::options().write(true).open(&path).unwrap();
            file.set_modified(SystemTime::now() - 2 * day).unwrap();
        };
        assert!(!blobs.remove_unused(&sha, day).unwrap(), "just stored");
        // Stored once more, or asked for: somebody is about to use it.
        grow_old();
        blobs.put(b"abc").unwrap();
        assert!(!blobs.remove_unused(&sha, day).unwrap());
        grow_old();
        assert!(blobs.has(&sha));
        assert!(!blobs.remove_unused(&sha, day).unwrap());
        grow_old();
        assert!(blobs.remove_unused(&sha, day).unwrap());
        assert!(!blobs.has(&sha));
        assert!(blobs.remove_unused(&sha, day).unwrap(), "gone already");
        assert_eq!(blobs.put(b"abc").unwrap(), sha);
        assert_eq!(blobs.get(&sha).unwrap(), b"abc");

        // Half a file of a server that was switched off, and one that is being written.
        let [half, young] = ["half", "young"].map(|n| dir.path().join("objects/incoming").join(n));
        fs::write(&half, b"ab").unwrap();
        fs::write(&young, b"ab").unwrap();
        let file = File::options().write(true).open(&half).unwrap();
        file.set_modified(SystemTime::now() - 2 * day).unwrap();
        blobs.sweep(day).unwrap();
        assert!(!half.exists() && young.exists());
        assert!(blobs.has(&sha));
    }

    /// Has one content and returns it whatever it is asked for.
    struct Other(&'static [u8]);

    impl Rescue for Other {
        fn object(&self, sha256: &str, to: &Blobs) -> bool {
            fs::write(to.path(sha256).unwrap(), self.0).is_ok()
        }
        fn history(&self, _: &str, _: &Repo) -> bool {
            false
        }
    }

    #[test]
    fn what_a_second_copy_puts_back_is_checked_again() {
        let dir = tempfile::tempdir().unwrap();
        let blobs = Blobs::new(dir.path().join("objects"));
        let sha = blobs.put(b"abc").unwrap();
        let path = blobs.path(&sha).unwrap();

        let helped = blobs.clone().with_rescue(Arc::new(Other(b"abc")));
        fs::remove_file(&path).unwrap();
        assert_eq!(helped.get(&sha).unwrap(), b"abc");
        fs::write(&path, b"abd").unwrap();
        assert_eq!(fs::read(helped.verified(&sha).unwrap()).unwrap(), b"abc");

        let misled = blobs.clone().with_rescue(Arc::new(Other(b"evil")));
        fs::write(&path, b"abd").unwrap();
        assert!(matches!(
            misled.get(&sha),
            Err(StoreError::Conflict("file_damaged"))
        ));
        assert!(matches!(
            misled.verified(&sha),
            Err(StoreError::Conflict("file_damaged"))
        ));
    }
}
