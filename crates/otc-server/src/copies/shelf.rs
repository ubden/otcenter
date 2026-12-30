//! The folder of this installation at a target, and what may be done there.
//!
//! OTCenter adds files. It never deletes or overwrites a program, an image or a history: not
//! after a mistake, not when it is asked to, and not when everything here has been encrypted by
//! a blackmail program. [`Rule`] is the list of the few files that may change.

use std::{
    fs::File,
    io::{self, Read, Write},
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

use otc_store::{CopyFile, new_id};
use sha2::{Digest, Sha256};

use super::{
    place::Place,
    trouble::{self, Trouble},
};

pub const FOLDER: &str = "OTCenter";
const PIECE: usize = 1 << 20;
/// Files from this size on are only begun when there is room for them.
const LARGE: u64 = 64 << 20;

pub struct Shelf {
    place: Box<dyn Place>,
    /// Empty, or ends with `/`.
    base: String,
}

/// How long work goes on, and who hears how far it is.
pub struct Pace<'a> {
    pub stop: &'a AtomicBool,
    pub moved: &'a dyn Fn(u64),
}

impl Pace<'_> {
    pub fn go(&self, bytes: usize) -> Result<(), Trouble> {
        if self.stop.load(Ordering::Relaxed) {
            return Err(Trouble::stopped());
        }
        (self.moved)(bytes as u64);
        Ok(())
    }

    /// The same work without telling how far it is.
    fn silent(&self) -> Pace<'_> {
        Pace {
            stop: self.stop,
            moved: &|_| {},
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Found {
    Sound,
    Damaged,
    Missing,
}

/// What may be done with a file that is already there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rule {
    /// Stays as it is for ever.
    Keep,
    /// A newer one may take its place.
    Replace,
    /// It may also go.
    Remove,
}

fn rule(path: &str) -> Rule {
    let parts: Vec<&str> = path.split('/').collect();
    match parts[..] {
        ["README.txt" | "installation.json" | "recovery.key"] => Rule::Replace,
        [name] if is_earlier_key(name) => Rule::Replace,
        // Moving a branch loses nothing, see `history.rs`.
        ["history", _, "HEAD" | "config"] | ["history", _, "refs", "heads", _] => Rule::Replace,
        // Daily copies of the database and recordings go after their time.
        ["incoming" | "database" | "screens", _] => Rule::Remove,
        _ => Rule::Keep,
    }
}

fn hex(hash: Sha256) -> String {
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// Name for a recovery file whose place another one takes.
pub fn earlier_key(file: &[u8]) -> String {
    let hash = hex(Sha256::new_with_prefix(file));
    format!("recovery-{}.key", &hash[..12])
}

pub fn is_earlier_key(name: &str) -> bool {
    name.starts_with("recovery-") && name.ends_with(".key")
}

/// Reads to the end and returns size and hash. `each` gets every piece.
pub fn read_through<E>(
    from: &mut dyn Read,
    broken: impl Fn(io::Error) -> E,
    mut each: impl FnMut(&[u8]) -> Result<(), E>,
) -> Result<(u64, String), E> {
    let (mut hash, mut size, mut piece) = (Sha256::new(), 0, vec![0; PIECE]);
    loop {
        let n = match from.read(&mut piece) {
            Ok(0) => return Ok((size, hex(hash))),
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(broken(e)),
        };
        hash.update(&piece[..n]);
        size += n as u64;
        each(&piece[..n])?;
    }
}

/// Size and hash of a file on this computer.
pub fn measure(path: &Path, pace: &Pace) -> Result<(u64, String), Trouble> {
    let broken = |e| Trouble::source(path, &e);
    let mut file = File::open(path).map_err(broken)?;
    read_through(&mut file, broken, |p| pace.silent().go(p.len()))
}

/// What is kept about a recording when its session ends. Without a hash when it cannot be read
/// just then.
pub fn recorded(path: &Path) -> Option<otc_store::Recorded> {
    let size = std::fs::metadata(path).ok()?.len();
    let read = File::open(path).and_then(|mut f| read_through(&mut f, |e| e, |_| Ok(())));
    Some(read.map_or((size, None), |(size, sha256)| (size, Some(sha256))))
}

impl Shelf {
    pub fn new(place: Box<dyn Place>, base: String) -> Self {
        Self { place, base }
    }

    pub fn of(place: Box<dyn Place>, installation: &str) -> Self {
        Self::new(place, format!("{FOLDER}/{installation}/"))
    }

    fn at(&self, path: &str) -> String {
        format!("{}{path}", self.base)
    }

    pub fn room(&self) -> Option<(u64, u64)> {
        self.place.room()
    }

    pub fn size(&self, path: &str) -> io::Result<Option<u64>> {
        self.place.size(&self.at(path))
    }

    pub fn list(&self, folder: &str) -> io::Result<Vec<String>> {
        self.place.list(&self.at(folder))
    }

    pub fn read(&self, path: &str) -> io::Result<Box<dyn Read + Send>> {
        self.place.read(&self.at(path))
    }

    /// A file that is small by its nature.
    pub fn read_small(&self, path: &str) -> io::Result<Option<Vec<u8>>> {
        if self.size(path)?.is_none() {
            return Ok(None);
        }
        let mut bytes = vec![];
        self.read(path)?.take(LARGE).read_to_end(&mut bytes)?;
        Ok(Some(bytes))
    }

    pub fn verify(&self, file: &CopyFile, pace: &Pace) -> Result<Found, Trouble> {
        match self.size(&file.path)? {
            None => return Ok(Found::Missing),
            Some(size) if size != file.size => return Ok(Found::Damaged),
            Some(_) => {}
        }
        let read = self.read(&file.path).map_err(Trouble::from);
        let read = read.and_then(|mut from| {
            read_through(&mut *from, Trouble::from, |piece| pace.go(piece.len()))
        });
        match read {
            Ok((_, sha256)) if sha256 == file.sha256 => Ok(Found::Sound),
            Ok(_) => Ok(Found::Damaged),
            // The disk cannot read it any more, but answers.
            Err(t) if t.code == trouble::DISK => Ok(Found::Damaged),
            Err(t) => Err(t),
        }
    }

    /// Copies a file of this computer and proves that it arrived: it is written under another
    /// name, brought to the disk, read back, compared and only then gets its name. Goes on
    /// where an earlier attempt ended.
    pub fn put(
        &self,
        path: &str,
        source: &Path,
        sha256: Option<&str>,
        pace: &Pace,
    ) -> Result<CopyFile, Trouble> {
        let size = std::fs::metadata(source).map_err(|e| Trouble::source(source, &e))?;
        let file = CopyFile {
            path: path.into(),
            size: size.len(),
            sha256: match sha256 {
                Some(known) => known.to_owned(),
                None => measure(source, pace)?.1,
            },
        };
        // It may be there although nobody knows of it, such as after a restore. Only the hash
        // tells then: the one here can be the damaged one, with another size.
        if let Some(size) = self.size(path)? {
            let there = CopyFile {
                size: sha256.map_or(file.size, |_| size),
                ..file.clone()
            };
            if self.verify(&there, pace)? == Found::Sound {
                return Ok(there);
            }
            if rule(path) == Rule::Keep {
                self.set_aside(path)?;
            }
        }
        let part = format!("incoming/{}.part", file.sha256);
        for attempt in [1, 2] {
            self.fill(&part, source, &file, pace)?;
            let arrived = CopyFile {
                path: part.clone(),
                ..file.clone()
            };
            if self.verify(&arrived, &pace.silent())? == Found::Sound {
                self.place.rename(&self.at(&part), &self.at(path))?;
                return Ok(file);
            }
            tracing::warn!("{path} arrived with another content, attempt {attempt}");
            self.remove(&part)?;
        }
        Err(Trouble::new(trouble::WRONG_CONTENT, path))
    }

    /// Writes what is missing of a file that has not got its name yet.
    fn fill(&self, part: &str, source: &Path, file: &CopyFile, pace: &Pace) -> Result<(), Trouble> {
        let kept = self.size(part)?.filter(|n| *n <= file.size).unwrap_or(0);
        let missing = file.size - kept;
        if let Some((free, _)) = self.room().filter(|r| missing >= LARGE && r.0 < missing) {
            let gb = |bytes: u64| bytes as f64 / (1u64 << 30) as f64;
            let text = format!("{:.1} GB needed, {:.1} GB free", gb(missing), gb(free));
            return Err(Trouble::new(trouble::FULL, text));
        }
        let written = self.write_rest(part, kept, source, file, pace);
        if let Err(t) = &written
            && (t.is_about_source() || t.code == trouble::FULL)
        {
            // It is of no use, or needs the room that the daily copy of the database wants.
            let _ = self.remove(part);
        }
        written
    }

    fn write_rest(
        &self,
        part: &str,
        kept: u64,
        source: &Path,
        file: &CopyFile,
        pace: &Pace,
    ) -> Result<(), Trouble> {
        let broken = |e| Trouble::source(source, &e);
        let mut from = File::open(source).map_err(broken)?;
        let mut out = self.place.write(&self.at(part), kept)?;
        let mut at = 0;
        let (_, sha256) = read_through(&mut from, broken, |piece| {
            // What is there already is read here all the same, for the hash of the whole file.
            let known = kept.saturating_sub(at).min(piece.len() as u64) as usize;
            at += piece.len() as u64;
            out.write_all(&piece[known..])?;
            pace.go(piece.len())
        })?;
        out.finish()?;
        if sha256 != file.sha256 {
            let text = format!("{}: another content than stored", source.display());
            return Err(Trouble::new(trouble::SOURCE_DAMAGED, text));
        }
        Ok(())
    }

    /// Writes a small file that may change from copy to copy.
    pub fn put_small(&self, path: &str, bytes: &[u8]) -> Result<(), Trouble> {
        if rule(path) == Rule::Keep {
            return Err(Trouble::here(format!("{path} must not be overwritten")));
        }
        if self.read_small(path)?.as_deref() == Some(bytes) {
            return Ok(());
        }
        let part = format!("incoming/{}.part", new_id());
        let mut out = self.place.write(&self.at(&part), 0)?;
        out.write_all(bytes)?;
        out.finish()?;
        if self.read_small(&part)?.as_deref() != Some(bytes) {
            return Err(Trouble::new(trouble::WRONG_CONTENT, path));
        }
        Ok(self.place.rename(&self.at(&part), &self.at(path))?)
    }

    /// Takes a damaged file out of the way. It is kept, because damaged is not worthless.
    pub fn set_aside(&self, path: &str) -> Result<(), Trouble> {
        let name = path.rsplit('/').next().unwrap_or(path);
        let to = format!("damaged/{}-{name}", new_id());
        Ok(self.place.rename(&self.at(path), &self.at(&to))?)
    }

    pub fn remove(&self, path: &str) -> Result<(), Trouble> {
        if rule(path) != Rule::Remove {
            return Err(Trouble::here(format!("{path} must not be deleted")));
        }
        Ok(self.place.remove(&self.at(path))?)
    }
}

#[cfg(test)]
mod tests;
