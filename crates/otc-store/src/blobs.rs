use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

use sha2::{Digest, Sha256};

use crate::{StoreError, StoreResult, new_id};

/// Original files, byte for byte, named by their SHA-256. The folder layout is that of
/// Git LFS, so the pointers in the history repositories work with ordinary git tools.
#[derive(Clone)]
pub struct Blobs {
    dir: PathBuf,
}

fn hex(digest: impl AsRef<[u8]>) -> String {
    digest.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

impl Blobs {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    /// Where the content with this hash lies, whether it exists or not.
    pub fn path(&self, sha256: &str) -> StoreResult<PathBuf> {
        let valid = sha256.len() == 64 && sha256.bytes().all(|b| b.is_ascii_hexdigit());
        if !valid {
            return Err(StoreError::Invalid("hash"));
        }
        Ok(self.dir.join(&sha256[..2]).join(&sha256[2..4]).join(sha256))
    }

    pub fn has(&self, sha256: &str) -> bool {
        self.path(sha256).is_ok_and(|p| p.is_file())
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
            if !target.is_file() {
                fs::create_dir_all(target.parent().unwrap_or(&self.dir))?;
                fs::rename(&temp, &target)?;
            }
            Ok((sha, size))
        });
        let _ = fs::remove_file(&temp);
        result
    }

    /// Reads the content and proves that it is still what was stored.
    pub fn get(&self, sha256: &str) -> StoreResult<Vec<u8>> {
        let bytes = fs::read(self.found(sha256)?)?;
        if hex(Sha256::digest(&bytes)) != sha256 {
            return Err(StoreError::Conflict("file_damaged"));
        }
        Ok(bytes)
    }

    /// Checks the stored file without loading it into memory and returns its path.
    pub fn verified(&self, sha256: &str) -> StoreResult<PathBuf> {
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
        fs::remove_file(&path).unwrap();
        assert!(matches!(
            blobs.get(&sha),
            Err(StoreError::Conflict("file_missing"))
        ));
        assert!(blobs.path("../../otcenter.db").is_err());
    }
}
