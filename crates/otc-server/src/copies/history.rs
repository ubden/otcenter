//! The git repository of a device at a target.
//!
//! What is new goes there as one pack, written like every other file, and only then the branch
//! moves. The result is an ordinary bare repository that `git clone` reads. A push by libgit2
//! would do nearly the same, but it needs a target that looks like a local folder, refuses
//! repositories that belong to another account, as on every NAS, and does not read back what
//! it has written.

use std::{
    collections::HashMap,
    fs,
    io::{self, Read},
    path::Path,
};

use otc_store::{CopyFile, CopyHead, Repo, StoreError, Stream};

use super::{
    shelf::{Pace, Shelf, measure},
    trouble::{self, Trouble},
};

const HEAD: &str = "ref: refs/heads/device\n";
const CONFIG: &str = "[core]\n\trepositoryformatversion = 0\n\tfilemode = false\n\tbare = true\n";

/// Beginning of the names of the folders in which packs are made.
pub const PACKS: &str = "packs-";

pub fn folder(device_id: &str) -> String {
    format!("history/{device_id}.git")
}

pub fn branch(stream: Stream) -> &'static str {
    match stream {
        Stream::Device => "device",
        Stream::Project => "project",
    }
}

/// The history itself is at fault, which must not hold up those of the other devices.
fn unreadable(e: StoreError) -> Trouble {
    Trouble::new(trouble::SOURCE_DAMAGED, e)
}

/// Brings the history of one device up to its newest versions. Returns the files that were
/// written for it.
pub fn send(
    shelf: &Shelf,
    repo: &Repo,
    heads: &[CopyHead],
    temp: &Path,
    pace: &Pace,
) -> Result<Vec<CopyFile>, Trouble> {
    let Some(first) = heads.first() else {
        return Ok(vec![]);
    };
    let dir = folder(&first.device_id);
    let wanted: Vec<_> = heads.iter().map(|h| h.commit_id.as_str()).collect();
    let known: Vec<_> = heads.iter().filter_map(|h| h.there.as_deref()).collect();
    if let Some(gone) = wanted.iter().find(|c| !repo.has(c)) {
        let text = format!("{dir}: commit {gone} is missing");
        return Err(Trouble::new(trouble::SOURCE_MISSING, text));
    }
    let work = tempfile::Builder::new().prefix(PACKS).tempdir_in(temp);
    let work = work.map_err(Trouble::here)?;
    let mut sent = vec![];
    if let Some(pack) = repo
        .pack(&wanted, &known, work.path())
        .map_err(unreadable)?
    {
        // Named by its content, like the original files, but as short as git does it: git on
        // Windows cannot open long paths.
        let (_, sha256) = measure(&pack, pace)?;
        let name = format!("{dir}/objects/pack/pack-{}", &sha256[..40]);
        // Git looks for the index, so it comes second.
        for end in ["pack", "idx"] {
            let source = pack.with_extension(end);
            sent.push(shelf.put(&format!("{name}.{end}"), &source, None, pace)?);
        }
    }
    point(shelf, repo, heads)?;
    Ok(sent)
}

/// Lets the repository at the target show the newest versions. Without these small files the
/// packs are there, but `git clone` finds nothing.
pub fn point(shelf: &Shelf, repo: &Repo, heads: &[CopyHead]) -> Result<(), Trouble> {
    let Some(first) = heads.first() else {
        return Ok(());
    };
    let dir = folder(&first.device_id);
    shelf.put_small(&format!("{dir}/HEAD"), HEAD.as_bytes())?;
    shelf.put_small(&format!("{dir}/config"), CONFIG.as_bytes())?;
    for h in heads {
        let place = format!("{dir}/refs/heads/{}", branch(h.stream));
        let old = shelf.read_small(&place)?;
        let old = old.and_then(|o| Some(str::from_utf8(&o).ok()?.trim().to_owned()));
        // A damaged file names no commit, and is only written anew.
        let is_commit = |o: &str| o.len() == 40 && o.bytes().all(|b| b.is_ascii_hexdigit());
        // Another line of versions, such as from the time before a restore, gets its own name.
        if let Some(old) = old.filter(|o| is_commit(o) && !repo.leads_to(o, &h.commit_id)) {
            shelf.put_small(
                &format!("{place}-{}", &old[..12]),
                format!("{old}\n").as_bytes(),
            )?;
        }
        shelf.put_small(&place, format!("{}\n", h.commit_id).as_bytes())?;
    }
    Ok(())
}

/// Remembers what went wrong with reading, which git would call a damaged pack.
struct Watched<R> {
    from: R,
    broken: Option<io::Error>,
}

impl<R: Read> Read for Watched<R> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        self.from.read(out).map_err(|e| {
            let kind = e.kind();
            if kind != io::ErrorKind::Interrupted {
                self.broken = Some(e);
            }
            kind.into()
        })
    }
}

/// Takes over all packs of a device. A damaged one costs only what it holds, but a target that
/// goes away is an error: what it still has must not count as lost. `false` when there is none.
pub fn fetch(shelf: &Shelf, device_id: &str, repo: &Repo) -> Result<bool, Trouble> {
    let dir = format!("{}/objects/pack", folder(device_id));
    let mut found = false;
    for name in shelf.list(&dir)?.iter().filter(|n| n.ends_with(".pack")) {
        let opened = shelf.read(&format!("{dir}/{name}")).map_err(Trouble::from);
        let mut pack = match opened {
            Ok(from) => Watched { from, broken: None },
            Err(t) if t.code == trouble::DISK => {
                tracing::warn!("{dir}/{name} cannot be read: {}", t.text);
                continue;
            }
            Err(t) => return Err(t),
        };
        let done = repo.unpack(&mut pack);
        if let Some(t) = pack.broken.take().map(Trouble::from)
            && t.code != trouble::DISK
        {
            return Err(t);
        }
        match done {
            Ok(()) => found = true,
            Err(e) => tracing::warn!("{dir}/{name} cannot be used: {e}"),
        }
    }
    Ok(found)
}

pub fn by_device(heads: Vec<CopyHead>) -> Vec<Vec<CopyHead>> {
    let mut map: HashMap<String, Vec<CopyHead>> = HashMap::new();
    for h in heads {
        map.entry(h.device_id.clone()).or_default().push(h);
    }
    map.into_values().collect()
}

/// Work folder for packs and copies of the database.
pub fn temp(data: &Path) -> Result<std::path::PathBuf, Trouble> {
    let dir = data.join("temp");
    fs::create_dir_all(&dir).map_err(Trouble::here)?;
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::copies::place::{Output, Place};

    /// One pack that breaks off in the middle.
    struct Breaks(io::ErrorKind);

    impl Place for Breaks {
        fn size(&self, _: &str) -> io::Result<Option<u64>> {
            Ok(Some(100))
        }
        fn list(&self, _: &str) -> io::Result<Vec<String>> {
            Ok(vec!["pack-1.pack".into()])
        }
        fn read(&self, _: &str) -> io::Result<Box<dyn Read + Send>> {
            Ok(Box::new((&b"PACK"[..]).chain(Fails(self.0))))
        }
        fn write(&self, _: &str, _: u64) -> io::Result<Box<dyn Output>> {
            Err(io::ErrorKind::Unsupported.into())
        }
        fn rename(&self, _: &str, _: &str) -> io::Result<()> {
            Err(io::ErrorKind::Unsupported.into())
        }
        fn remove(&self, _: &str) -> io::Result<()> {
            Err(io::ErrorKind::Unsupported.into())
        }
        fn room(&self) -> Option<(u64, u64)> {
            None
        }
    }

    struct Fails(io::ErrorKind);

    impl Read for Fails {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(self.0.into())
        }
    }

    #[test]
    fn a_target_that_goes_away_has_not_lost_the_history() {
        let dir = tempfile::tempdir().unwrap();
        let repo = Repo::open(dir.path()).unwrap();
        let fetch = |kind| {
            let shelf = Shelf::new(Box::new(Breaks(kind)), String::new());
            fetch(&shelf, "d", &repo).map_err(|t| t.code)
        };
        let gone = fetch(io::ErrorKind::ConnectionReset);
        assert_eq!(gone, Err(trouble::UNREACHABLE));
        // A disk with a bad spot still has the other packs.
        assert_eq!(fetch(io::ErrorKind::InvalidData), Ok(false));
    }
}
