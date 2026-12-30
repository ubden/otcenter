//! Bringing back single files that are missing or damaged here.

use std::{
    collections::HashMap,
    fs,
    io::Write,
    path::Path,
    sync::{Mutex, Weak, atomic::AtomicBool},
    time::{Duration, Instant},
};

use otc_core::Severity;
use otc_store::{Blobs, CopyTarget, Repo, Rescue, copy_file, copy_targets, object_path};
use serde_json::json;

use super::{
    history as repos, open_shelf,
    shelf::{Pace, Shelf, read_through},
    tell,
    trouble::{self, Trouble},
};
use crate::{App, app::Inner};

/// A target that did not answer is left alone for so long; somebody is waiting for the file.
const REST: Duration = Duration::from_secs(60);
/// A disk that dies loses many files at once. That is one message and not a thousand.
const TOLD: Duration = Duration::from_secs(600);

/// Which targets did not answer lately, and which ones have helped.
#[derive(Default)]
pub struct Fetches {
    silent: Mutex<HashMap<String, Instant>>,
    told: Mutex<HashMap<String, Instant>>,
}

/// Whether this is the first time for a while.
fn is_new(list: &Mutex<HashMap<String, Instant>>, id: &str, pause: Duration) -> bool {
    let mut list = list.lock().unwrap();
    list.retain(|_, at| at.elapsed() < pause);
    list.insert(id.into(), Instant::now()).is_none()
}

/// Gets one file and puts it into its place here, once its content has proved to be right.
/// Without a hash nobody can tell.
pub fn one(
    shelf: &Shelf,
    path: &str,
    sha256: Option<&str>,
    here: &Path,
    pace: &Pace,
) -> Result<(), Trouble> {
    if shelf.size(path)?.is_none() {
        return Err(Trouble::new(trouble::SOURCE_MISSING, path));
    }
    let dir = here.parent().unwrap_or(here);
    fs::create_dir_all(dir).map_err(Trouble::here)?;
    let mut temp = tempfile::NamedTempFile::new_in(dir).map_err(Trouble::here)?;
    let copied = shelf
        .read(path)
        .map_err(Trouble::from)
        .and_then(|mut from| {
            read_through(&mut *from, Trouble::from, |piece| {
                temp.write_all(piece).map_err(Trouble::here)?;
                pace.go(piece.len())
            })
        });
    let (_, found) = copied.map_err(|t| match t.code {
        // The disk there cannot read it any more.
        trouble::DISK => Trouble::new(trouble::SOURCE_DAMAGED, t.text),
        _ => t,
    })?;
    if sha256.is_some_and(|s| s != found) {
        return Err(Trouble::new(trouble::SOURCE_DAMAGED, path));
    }
    temp.as_file().sync_all().map_err(Trouble::here)?;
    temp.persist(here).map_err(|e| Trouble::here(e.error))?;
    Ok(())
}

/// Asks one target after the other, also those that are switched off: reading harms nobody.
fn ask(app: &App, mut work: impl FnMut(&CopyTarget, &Shelf) -> Result<bool, Trouble>) -> bool {
    let targets = app.db.run_blocking(|c| copy_targets(c)).unwrap_or_default();
    for t in targets {
        if app
            .copies
            .fetches
            .silent
            .lock()
            .unwrap()
            .get(&t.id)
            .is_some_and(|at| at.elapsed() < REST)
        {
            continue;
        }
        match open_shelf(app, &t).and_then(|shelf| work(&t, &shelf)) {
            Ok(true) => {
                if is_new(&app.copies.fetches.told, &t.id, TOLD) {
                    let data = json!({ "way": t.name, "target": t.id });
                    tell(app, "copy.fetched", Severity::Warning, data);
                }
                return true;
            }
            Ok(false) => {}
            Err(e) if e.is_about_source() => {}
            Err(e) => {
                tracing::warn!("{} cannot help: {} {}", t.name, e.code, e.text);
                is_new(&app.copies.fetches.silent, &t.id, REST);
            }
        }
    }
    false
}

/// Puts a file back from the first target that has it.
pub fn from_any(app: &App, path: &str, sha256: Option<&str>, here: &Path, pace: &Pace) -> bool {
    ask(app, |t, shelf| {
        // A target can hold more than is known, such as after a restore.
        let known = app.db.run_blocking(|c| copy_file(c, &t.id, path))?;
        let known = known.map(|f| f.sha256);
        match sha256.or(known.as_deref()) {
            Some(sha256) => one(shelf, path, Some(sha256), here, pace).map(|()| true),
            None => Ok(false),
        }
    })
}

/// Puts back what is missing of the history of a device.
pub fn history(app: &App, device_id: &str, repo: &Repo) -> bool {
    ask(app, |_, shelf| repos::fetch(shelf, device_id, repo))
}

/// Helps the archive of an app that may have ended meanwhile.
pub struct Helper(pub Weak<Inner>);

impl Rescue for Helper {
    fn object(&self, sha256: &str, to: &Blobs) -> bool {
        let (Some(app), Ok(here)) = (App::again(&self.0), to.path(sha256)) else {
            return false;
        };
        let pace = Pace {
            stop: &AtomicBool::new(false),
            moved: &|_| {},
        };
        from_any(&app, &object_path(sha256), Some(sha256), &here, &pace)
    }

    fn history(&self, device_id: &str, to: &Repo) -> bool {
        App::again(&self.0).is_some_and(|app| history(&app, device_id, to))
    }
}
