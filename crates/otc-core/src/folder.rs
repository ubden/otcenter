//! Watching a project folder. Shared by the server and the bridge.
//!
//! Folders are read again and again instead of asking the system for notifications,
//! because those do not arrive reliably from network shares.

use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};

/// A file as the folder listing shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Found {
    /// Relative path with forward slashes.
    pub path: String,
    pub size: u64,
    pub modified_ms: i64,
}

pub const MAX_FILES: usize = 20_000;
pub const MAX_TOTAL: u64 = 20 * 1024 * 1024 * 1024;
const MAX_DEPTH: usize = 30;

/// Lock files, temporary files and data that is not part of a project.
fn is_noise(name: &str) -> bool {
    let name = name.to_lowercase();
    name.starts_with("~$")
        || [".git", ".svn", "thumbs.db", "desktop.ini", ".ds_store"].contains(&name.as_str())
        || [".tmp", ".temp", ".lock", ".lck", ".swp"]
            .iter()
            .any(|e| name.ends_with(e))
}

/// `*` stands for any characters and `?` for one; upper and lower case are equal.
fn matches_one(pattern: &[char], name: &[char]) -> bool {
    let (mut p, mut n, mut star) = (0, 0, None);
    while n < name.len() {
        if p < pattern.len() && pattern[p] == '*' {
            star = Some((p, n));
            p += 1;
        } else if p < pattern.len() && (pattern[p] == '?' || pattern[p] == name[n]) {
            p += 1;
            n += 1;
        } else if let Some((at, from)) = star {
            star = Some((at, from + 1));
            p = at + 1;
            n = from + 1;
        } else {
            return false;
        }
    }
    pattern[p..].iter().all(|c| *c == '*')
}

/// Whether the file name fits one of the patterns, such as `*.L5X;*.ACD`.
pub fn matches(patterns: &str, name: &str) -> bool {
    let lower = |s: &str| s.trim().to_lowercase().chars().collect::<Vec<_>>();
    let name = lower(name);
    let mut any = false;
    for p in patterns
        .split([';', ','])
        .map(lower)
        .filter(|p| !p.is_empty())
    {
        if matches_one(&p, &name) {
            return true;
        }
        any = true;
    }
    !any
}

/// Lists the files of a folder, or the one file `root` names. Links are not followed.
pub fn scan(root: &Path, patterns: &str) -> io::Result<Vec<Found>> {
    scan_up_to(root, patterns, MAX_TOTAL)
}

/// Like [`scan`], with another limit for all files together: the image of a disk is larger than
/// any project.
pub fn scan_up_to(root: &Path, patterns: &str, most: u64) -> io::Result<Vec<Found>> {
    let meta = fs::metadata(root)?;
    let mut found = vec![];
    if meta.is_file() {
        let name = root.file_name().unwrap_or_default().to_string_lossy();
        found.push(describe(name.into_owned(), &meta));
        return Ok(found);
    }
    walk(root, "", patterns, 0, &mut found)?;
    found.sort_by(|a, b| a.path.cmp(&b.path));
    if found.iter().map(|f| f.size).sum::<u64>() > most {
        return Err(io::Error::other(format!(
            "the folder holds more than {} GB",
            most >> 30
        )));
    }
    Ok(found)
}

fn describe(path: String, meta: &fs::Metadata) -> Found {
    let modified = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
    Found {
        path,
        size: meta.len(),
        modified_ms: modified
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as i64),
    }
}

fn walk(
    dir: &Path,
    below: &str,
    patterns: &str,
    depth: usize,
    found: &mut Vec<Found>,
) -> io::Result<()> {
    if depth > MAX_DEPTH {
        return Err(io::Error::other("the folder is nested too deeply"));
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if is_noise(&name) {
            continue;
        }
        let path = if below.is_empty() {
            name.clone()
        } else {
            format!("{below}/{name}")
        };
        let kind = entry.file_type()?;
        if kind.is_dir() {
            walk(&entry.path(), &path, patterns, depth + 1, found)?;
        } else if kind.is_file() && matches(patterns, &name) {
            // The listing of a share can be older than the file, so ask the file itself.
            found.push(describe(path, &fs::metadata(entry.path())?));
            if found.len() > MAX_FILES {
                return Err(io::Error::other("the folder holds more than 20000 files"));
            }
        }
    }
    Ok(())
}

/// Where a listed file lies.
pub fn locate(root: &Path, found: &Found) -> PathBuf {
    if root.is_file() {
        root.to_path_buf()
    } else {
        root.join(&found.path)
    }
}

/// Whether the vendor's program still holds the file open (Windows sharing violation).
pub fn is_in_use(e: &io::Error) -> bool {
    matches!(e.raw_os_error(), Some(32 | 33)) && cfg!(windows)
}

/// Decides when a folder has come to rest, so that a half-saved project is not taken.
#[derive(Debug, Default)]
pub struct Settling {
    last: Option<(Vec<Found>, Instant)>,
    taken: Option<Vec<Found>>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Rest {
    /// Nothing changed since the last time it was taken.
    Unchanged,
    /// Files changed a moment ago.
    Moving,
    /// Take it now, then call [`Settling::taken`].
    Ready,
}

impl Settling {
    pub fn observe(&mut self, files: &[Found], now: Instant, quiet: Duration) -> Rest {
        if self.taken.as_deref() == Some(files) {
            self.last = None;
            return Rest::Unchanged;
        }
        match &self.last {
            Some((last, since)) if last == files => {
                if now.duration_since(*since) >= quiet {
                    Rest::Ready
                } else {
                    Rest::Moving
                }
            }
            before => {
                // At the first look, files untouched for long enough need no waiting.
                let newest = files.iter().map(|f| f.modified_ms).max().unwrap_or(0);
                let age = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |d| d.as_millis() as i64)
                    - newest;
                let rested =
                    before.is_none() && self.taken.is_none() && age >= quiet.as_millis() as i64;
                // Whoever cannot take it at once finds it ready the next time, too.
                let since = now.checked_sub(quiet).filter(|_| rested).unwrap_or(now);
                self.last = Some((files.to_vec(), since));
                if rested { Rest::Ready } else { Rest::Moving }
            }
        }
    }

    /// Whether these very files are stored already.
    pub fn is_taken(&self, files: &[Found]) -> bool {
        self.taken.as_deref() == Some(files)
    }

    /// The files in this state are stored.
    pub fn taken(&mut self, files: Vec<Found>) {
        self.taken = Some(files);
        self.last = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patterns_select_project_files() {
        assert!(matches("", "x.bin"));
        assert!(matches("*.L5X; *.acd", "Line1.l5x"));
        assert!(matches("*.ap1?", "Hat.ap19"));
        assert!(matches("a*b*c", "aXXbYYbZc"));
        assert!(!matches("*.L5X", "Line1.L5X.bak"));
        assert!(!matches("*.ap1?", "Hat.ap1"));
    }

    #[test]
    fn a_folder_is_listed_without_lock_files_and_links() {
        let dir = std::env::temp_dir().join(format!("otc-folder-{}", std::process::id()));
        fs::create_dir_all(dir.join("System/PEData")).unwrap();
        fs::create_dir_all(dir.join(".git")).unwrap();
        for f in [
            "Hat.ap19",
            "System/PEData/x.plf",
            "~$Hat.doc",
            "a.lck",
            ".git/config",
        ] {
            fs::write(dir.join(f), b"12345").unwrap();
        }
        let list = scan(&dir, "").unwrap();
        let names: Vec<_> = list.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(names, ["Hat.ap19", "System/PEData/x.plf"]);
        assert_eq!(fs::read(locate(&dir, &list[1])).unwrap(), b"12345");
        assert!(scan_up_to(&dir, "", 9).is_err() && scan_up_to(&dir, "", 10).is_ok());
        let one = scan(&dir.join("Hat.ap19"), "").unwrap();
        assert_eq!(
            (one.len(), one[0].path.as_str(), one[0].size),
            (1, "Hat.ap19", 5)
        );
        assert_eq!(locate(&dir.join("Hat.ap19"), &one[0]), dir.join("Hat.ap19"));
        assert!(scan(&dir.join("none"), "").is_err());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_folder_is_taken_only_when_it_has_come_to_rest() {
        let quiet = Duration::from_secs(60);
        let start = Instant::now();
        let at = |s: u64| start + Duration::from_secs(s);
        let file = |size, modified_ms| {
            vec![Found {
                path: "a".into(),
                size,
                modified_ms,
            }]
        };
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;

        let mut s = Settling::default();
        assert_eq!(s.observe(&file(1, 0), at(0), quiet), Rest::Ready);
        assert_eq!(s.observe(&file(1, 0), at(1), quiet), Rest::Ready);
        s.taken(file(1, 0));
        assert_eq!(s.observe(&file(1, 0), at(10), quiet), Rest::Unchanged);
        assert_eq!(s.observe(&file(2, now_ms), at(20), quiet), Rest::Moving);
        assert_eq!(s.observe(&file(3, now_ms), at(70), quiet), Rest::Moving);
        assert_eq!(s.observe(&file(3, now_ms), at(100), quiet), Rest::Moving);
        assert_eq!(s.observe(&file(3, now_ms), at(130), quiet), Rest::Ready);
        // Not taken because reading failed: it stays ready.
        assert_eq!(s.observe(&file(3, now_ms), at(140), quiet), Rest::Ready);

        let mut fresh = Settling::default();
        assert_eq!(fresh.observe(&file(1, now_ms), at(0), quiet), Rest::Moving);
    }
}
