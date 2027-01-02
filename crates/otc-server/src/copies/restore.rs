//! The way back: a whole installation from a second copy on a new computer.
//!
//! Everything is copied and checked first. Only then the database and the key change, in one
//! step, so a restore that ends early leaves an installation that is still empty. It can be
//! started again and skips what is already there.

use std::{
    collections::HashSet,
    io::Write,
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};

use jiff::{civil::Date, tz::TimeZone};
use otc_core::Severity;
use otc_store::{
    Archive, Db, RECOVERY_FILE, StoreError, Vault, add_event, audit, copied_sha256, copy_heads,
    copy_items, has_users, settle_restored, versions,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use super::{
    about::About,
    disk, fetch, history, open_place,
    place::Place,
    probe::is_inside,
    share::{share_of, tidy},
    shelf::{FOLDER, Pace, Shelf, is_earlier_key, measure, read_through},
    trouble::{self, Trouble},
    work::{days, home},
};
use crate::{
    App,
    error::{ApiError, ApiResult},
};

const MB: u64 = 1 << 20;
const LISTED: usize = 20;

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct RestoreLook {
    /// The folder that was chosen as target, or one of those in it.
    pub path: String,
    /// Account on the other computer; empty for a disk of this one.
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
}

/// An installation of which there is a copy.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct RestoreFound {
    pub installation: String,
    /// Where it lies below the folder that was looked at. Only this tells two copies of one
    /// installation apart, such as a folder that somebody has duplicated.
    pub folder: String,
    pub plant: String,
    /// Name of the computer it ran on.
    pub computer: String,
    /// Last time that this copy was complete.
    pub at: i64,
    pub devices: u32,
    pub versions: u32,
    /// Size of all programs.
    pub size: u64,
    /// Days of which there is a copy of the database, the newest first.
    pub days: Vec<String>,
    /// The one that was written last. It is not the first of `days` when the clock was wrong
    /// for a while.
    pub day: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct RestoreInput {
    pub path: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
    pub installation: String,
    /// `folder` of what was found. `null` takes the newest copy of the installation.
    #[serde(default)]
    pub folder: Option<String>,
    /// `null` takes the one that was written last.
    #[serde(default)]
    pub day: Option<String>,
    /// Backup folder on this computer; empty uses the suggestion.
    #[serde(default)]
    pub storage: String,
    pub recovery_code: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum RestorePhase {
    #[default]
    Idle,
    Running,
    /// The installation is back. The accounts are those from the copy.
    Done,
    /// Nothing has changed here. It can be started again and goes on.
    Failed,
}

#[derive(Debug, Clone, Default, Serialize, TS)]
#[ts(export)]
pub struct RestoreState {
    pub phase: RestorePhase,
    /// One of `database`, `files`, `history` and `finish`.
    pub step: String,
    /// Megabytes.
    pub done: u32,
    pub total: u32,
    pub files: u32,
    /// Programs and histories that the copy does not have or that are damaged there, and the
    /// first of their names.
    pub missing: u32,
    pub missing_files: Vec<String>,
    /// Images of memory cards and recordings of screens that were not part of the copy, or are
    /// damaged there.
    pub missing_images: u32,
    pub missing_screens: u32,
    /// Those of `files` of which nobody knows what their content was.
    pub not_compared: u32,
    /// Why it failed, translated like the code of an error of the API.
    pub code: Option<String>,
    pub detail: String,
}

#[derive(Default)]
pub struct Restores {
    state: Mutex<RestoreState>,
    stop: AtomicBool,
}

impl Restores {
    pub fn state(&self) -> RestoreState {
        self.state.lock().unwrap().clone()
    }

    pub fn is_running(&self) -> bool {
        self.state.lock().unwrap().phase == RestorePhase::Running
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }

    fn change(&self, f: impl FnOnce(&mut RestoreState)) {
        f(&mut self.state.lock().unwrap());
    }

    /// Takes the one place for a restore.
    fn enter(&self) -> ApiResult<()> {
        let mut state = self.state.lock().unwrap();
        if state.phase == RestorePhase::Running {
            return Err(ApiError::conflict("restore_running"));
        }
        *state = RestoreState {
            phase: RestorePhase::Running,
            step: "database".into(),
            ..RestoreState::default()
        };
        self.stop.store(false, Ordering::Relaxed);
        Ok(())
    }
}

fn open(at: &RestoreLook) -> ApiResult<Box<dyn Place>> {
    let path = &*tidy(&at.path);
    let is_device = path.starts_with(r"\\") && share_of(path).is_none();
    if !Path::new(path).is_absolute() || is_device {
        return Err(ApiError::invalid("invalid_path"));
    }
    Ok(open_place(path, at.username.trim(), &at.password)?)
}

/// What a copy says about itself. When that cannot be read, its databases still show that it is
/// one, and its folder has the name of the installation.
fn about(place: &dyn Place, root: &str, base: &str) -> Result<Option<About>, Trouble> {
    let path = format!("{base}{}", About::FILE);
    let mut text = vec![];
    let read = place
        .read(&path)
        .and_then(|from| std::io::Read::read_to_end(&mut std::io::Read::take(from, MB), &mut text));
    match read.map_err(Trouble::from) {
        Ok(_) => match serde_json::from_slice::<About>(&text) {
            Ok(about) if !about.installation.is_empty() => return Ok(Some(about)),
            _ => tracing::warn!("{path} cannot be read"),
        },
        Err(t) => tracing::debug!("{path}: {}", t.text),
    }
    let names = match place
        .list(&format!("{base}database"))
        .map_err(Trouble::from)
    {
        Ok(names) => names,
        // Such as a folder of Windows on a disk.
        Err(t) if t.code == trouble::DENIED => return Ok(None),
        Err(t) => return Err(t),
    };
    let Some(day) = days(&names).pop().and_then(|d| d.parse::<Date>().ok()) else {
        return Ok(None);
    };
    let whole = format!("{root}/{base}");
    let name = whole.trim_end_matches('/').rsplit(['/', '\\']).next();
    let noon = day.at(12, 0, 0, 0).to_zoned_datetime(TimeZone::system());
    Ok(Some(About {
        installation: name.unwrap_or_default().into(),
        at: noon.map_or(0, |t| t.timestamp().as_millisecond()),
        ..About::default()
    }))
}

/// A copy of an installation.
struct Copy {
    /// Where it lies. Empty, or ends with `/`.
    base: String,
    about: About,
    /// Of the copies of the database, the oldest first and never empty.
    days: Vec<String>,
}

impl Copy {
    /// The day that was written last. Its name is not always the highest, see [`About`].
    fn day(&self) -> String {
        let last = self.days.iter().find(|d| **d == self.about.database);
        last.or(self.days.last()).cloned().unwrap_or_default()
    }
}

/// The copies in a folder, the newest first.
fn found(place: &dyn Place, root: &str) -> Result<Vec<Copy>, Trouble> {
    let mut bases = vec![String::new()];
    for above in [String::new(), format!("{FOLDER}/")] {
        let names = place.list(above.trim_end_matches('/'))?;
        let folders = names.into_iter().filter(|n| n.ends_with('/'));
        bases.extend(folders.map(|n| format!("{above}{n}")));
    }
    let mut list = vec![];
    for base in bases {
        let Some(about) = about(place, root, &base)? else {
            continue;
        };
        let days = days(&place.list(&format!("{base}database"))?);
        if !days.is_empty() {
            list.push(Copy { base, about, days });
        }
    }
    list.sort_by_key(|f| std::cmp::Reverse(f.about.at));
    Ok(list)
}

/// What is in a folder, the newest first.
pub async fn look(at: RestoreLook) -> ApiResult<Vec<RestoreFound>> {
    let looked = tokio::task::spawn_blocking(move || {
        let list = found(&*open(&at)?, at.path.trim())?;
        let told = list.into_iter().map(|f| RestoreFound {
            day: f.day(),
            installation: f.about.installation,
            folder: f.base,
            plant: f.about.plant,
            computer: f.about.computer,
            at: f.about.at,
            devices: f.about.devices,
            versions: f.about.versions,
            size: f.about.size,
            days: f.days.into_iter().rev().collect(),
        });
        Ok(told.collect())
    });
    looked.await.map_err(ApiError::internal)?
}

/// Opens the recovery file of a copy. An earlier one lies there as well when another one took
/// its place, and may be the one that belongs to the printed code.
fn open_recovery(shelf: &Shelf, code: &str) -> ApiResult<(Vec<u8>, Vault)> {
    let mut failed = ApiError::conflict("restore_no_key");
    let mut unread = None;
    let names = shelf.list("").map_err(Trouble::from)?;
    let earlier = names.iter().filter(|n| is_earlier_key(n));
    for name in std::iter::once(RECOVERY_FILE).chain(earlier.map(String::as_str)) {
        let file = match shelf.read_small(name) {
            Ok(Some(file)) => file,
            Ok(None) => continue,
            // A bad spot under one of them says nothing about the others.
            Err(e) => {
                unread.get_or_insert(Trouble::from(e));
                continue;
            }
        };
        match Vault::from_recovery(&file, code) {
            Ok(vault) => return Ok((file, vault)),
            Err(StoreError::Crypto(_)) => failed = ApiError::invalid("wrong_recovery_code"),
            Err(e) => return Err(e.into()),
        }
    }
    Err(unread.map_or(failed, ApiError::from))
}

/// A restore whose input has been checked.
struct Restore {
    shelf: Shelf,
    vault: Vault,
    recovery: Vec<u8>,
    day: String,
    storage: PathBuf,
    /// For the audit trail.
    from: String,
    about: About,
}

fn prepare(app: &App, input: &RestoreInput) -> ApiResult<Restore> {
    let at = RestoreLook {
        path: input.path.clone(),
        username: input.username.clone(),
        password: input.password.clone(),
    };
    let place = open(&at)?;
    let is_chosen = |f: &Copy| {
        let folder = input.folder.as_ref();
        f.about.installation == input.installation && folder.is_none_or(|b| *b == f.base)
    };
    let copy = found(&*place, at.path.trim())?.into_iter().find(is_chosen);
    let copy = copy.ok_or_else(|| ApiError::not_found("installation"))?;
    let day = match &input.day {
        Some(day) if copy.days.contains(day) => day.clone(),
        Some(_) => return Err(ApiError::not_found("database")),
        None => copy.day(),
    };
    let ours = Path::new(at.path.trim()).join(&copy.base);
    let shelf = Shelf::new(place, copy.base);
    let (recovery, vault) = open_recovery(&shelf, &input.recovery_code)?;
    let storage = crate::api::prepare_storage(&input.storage, app.dir.join("backups"))?;
    let storage = PathBuf::from(storage);
    // A copy that cannot be written to cannot hold the new folder either.
    if is_inside(&storage, &ours).unwrap_or(false) || is_inside(&ours, &storage).unwrap_or(false) {
        return Err(ApiError::conflict(trouble::INSIDE));
    }
    Ok(Restore {
        shelf,
        vault,
        recovery,
        day,
        storage,
        from: at.path,
        about: copy.about,
    })
}

/// Checks the input and begins. `serves` when this is a running server, which then goes on
/// with the restored installation.
pub async fn restore(app: &App, input: RestoreInput, serves: bool) -> ApiResult<RestoreState> {
    if app.db.run(|c| has_users(c)).await? {
        return Err(ApiError::conflict("already_set_up"));
    }
    app.copies.restores.enter()?;
    let (this, runtime) = (app.clone(), tokio::runtime::Handle::current());
    let begun = tokio::task::spawn_blocking(move || {
        let app = this;
        let begun = prepare(&app, &input).and_then(|r| {
            let app = app.clone();
            let thread = std::thread::Builder::new().name("restore".into());
            let spawned = thread.spawn(move || {
                let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    carry_out(&app, &r)?;
                    if serves {
                        runtime.block_on(app.settle());
                        let _ = app.network.changed.send(());
                        app.publish(crate::live::Live::Resync);
                    }
                    Ok(())
                }));
                let done = done.unwrap_or_else(|_| Err(Trouble::here("it ended unexpectedly")));
                end(&app, done);
            });
            spawned.map(drop).map_err(ApiError::internal)
        });
        if begun.is_err() {
            app.copies.restores.change(|s| *s = RestoreState::default());
        }
        begun
    });
    begun.await.map_err(ApiError::internal)??;
    Ok(app.copies.restores.state())
}

fn end(app: &App, done: Result<(), Trouble>) {
    app.copies.restores.change(|s| match done {
        Ok(()) => s.phase = RestorePhase::Done,
        Err(t) => {
            tracing::warn!("the restore has ended: {} {}", t.code, t.text);
            s.phase = RestorePhase::Failed;
            s.code = Some(t.code.into());
            s.detail = t.text;
        }
    });
}

fn carry_out(app: &App, r: &Restore) -> Result<(), Trouble> {
    let restores = &app.copies.restores;
    let temp = history::temp(&app.dir)?.join("restore.db");
    // Many small files make a megabyte together.
    let sum = AtomicU64::new(0);
    let moved = |bytes: u64| {
        let sum = sum.fetch_add(bytes, Ordering::Relaxed) + bytes;
        restores.change(|s| s.done = (sum / MB) as u32);
    };
    let pace = Pace {
        stop: &restores.stop,
        moved: &moved,
    };
    let staged = fetch_database(r, &temp, &pace)?;
    let items = staged.run_blocking(|c| {
        let mut items = copy_items(c, None, true, true)?;
        // The hash of some is known only from when they were copied.
        for item in items.iter_mut().filter(|i| i.sha256.is_none()) {
            item.sha256 = copied_sha256(c, &item.path)?;
        }
        Ok(items)
    })?;
    let mut total: u64 = items.iter().map(|i| i.size).sum();
    let show_total = |total: u64| restores.change(|s| s.total = (total / MB) as u32);
    restores.change(|s| s.step = "files".into());
    show_total(total);

    let mut images = HashSet::new();
    let mut miss = |path: &str| {
        restores.change(|s| match path.split('/').next() {
            Some("screens") => s.missing_screens += 1,
            // An image and its check values are one.
            Some("images") => {
                let is_new = images.insert(path.trim_end_matches(".json").to_owned());
                s.missing_images += u32::from(is_new);
            }
            _ => {
                s.missing += 1;
                if s.missing_files.len() < LISTED {
                    s.missing_files.push(path.into());
                }
            }
        });
    };
    let mut open = vec![];
    let mut needed = 0;
    for item in items {
        pace.go(0)?;
        let here = home(app, &r.storage, &item.path)?;
        // Left by a restore that ended early.
        let is_there = here.is_file()
            && match (&item.sha256, measure(&here, &pace)) {
                (Some(sha256), Ok((_, found))) => found == *sha256,
                (None, Ok(_)) => false,
                (_, Err(t)) if t.is_about_source() => false,
                (_, Err(t)) => return Err(t),
            };
        if is_there {
            moved(item.size);
            continue;
        }
        // Images are often left out on purpose. They need no room then, and nobody waits for them.
        let is_extra = item.path.starts_with("images/") || item.path.starts_with("screens/");
        if is_extra && r.shelf.size(&item.path)?.is_none() {
            miss(&item.path);
            total -= item.size;
            show_total(total);
            continue;
        }
        needed += item.size;
        open.push((item, here));
    }
    if let Some((free, _)) = disk::room(&r.storage).filter(|room| room.0 < needed) {
        let gb = |bytes: u64| bytes as f64 / (1u64 << 30) as f64;
        let text = format!("{:.1} GB needed, {:.1} GB free", gb(needed), gb(free));
        return Err(Trouble::new("restore_no_room", text));
    }
    for (item, here) in open {
        pace.go(0)?;
        match fetch::one(&r.shelf, &item.path, item.sha256.as_deref(), &here, &pace) {
            Ok(()) => restores.change(|s| {
                s.files += 1;
                s.not_compared += u32::from(item.sha256.is_none());
            }),
            Err(t) if !t.is_about_source() => return Err(t),
            Err(_) => miss(&item.path),
        }
    }

    restores.change(|s| s.step = "history".into());
    let archive = Archive::new(&r.storage);
    let heads = staged.run_blocking(|c| copy_heads(c, ""))?;
    for heads in history::by_device(heads) {
        pace.go(0)?;
        let id = &heads[0].device_id;
        let repo = archive.repo(id)?;
        let list = staged.run_blocking(|c| versions(c, id))?;
        let is_complete = || list.iter().all(|v| repo.has(&v.commit_id));
        if !is_complete() {
            history::fetch(&r.shelf, id, &repo)?;
        }
        if !is_complete() {
            miss(&history::folder(id));
        }
        for h in heads.iter().filter(|h| repo.has(&h.commit_id)) {
            repo.set_branch(history::branch(h.stream), &h.commit_id)?;
        }
    }

    restores.change(|s| s.step = "finish".into());
    let ended = restores.state();
    let missing = ended.missing;
    staged.run_blocking(|c| {
        settle_restored(c, &r.storage.to_string_lossy(), &r.recovery)?;
        let detail = json!({
            "from": r.from, "computer": r.about.computer, "day": r.day, "missing": missing,
            "missing_images": ended.missing_images, "missing_screens": ended.missing_screens,
            "not_compared": ended.not_compared,
        });
        audit(c, "console", "restore", &r.about.plant, detail)?;
        let severity = match missing {
            0 => Severity::Info,
            _ => Severity::Warning,
        };
        let data = json!({ "way": r.day, "number": missing });
        add_event(c, None, "restore.done", severity, data)
    })?;
    // Closing it brings everything into the one file.
    drop(staged);
    let key = || app.vault.become_other(&app.dir, &r.vault, &r.recovery);
    app.db.replace_with(&temp, key)?;
    let _ = std::fs::remove_file(&temp);
    Ok(())
}

/// Copies the database to this computer, checks it and brings it up to date.
fn fetch_database(r: &Restore, temp: &Path, pace: &Pace) -> Result<Db, Trouble> {
    let damaged = |e: &dyn std::fmt::Display| {
        Trouble::new("restore_database_damaged", format!("{}: {e}", r.day))
    };
    for end in ["", "-wal", "-shm"] {
        let mut path = temp.as_os_str().to_owned();
        path.push(end);
        let _ = std::fs::remove_file(path);
    }
    let mut from = r.shelf.read(&format!("database/{}.db", r.day))?;
    let mut to = std::fs::File::create(temp).map_err(Trouble::here)?;
    read_through(&mut *from, Trouble::from, |piece| {
        to.write_all(piece).map_err(Trouble::here)?;
        pace.go(0)
    })?;
    drop(to);
    let is_sound = Db::open_copy(temp).and_then(|db| db.is_sound());
    match is_sound {
        Ok(true) => {}
        Ok(false) => return Err(damaged(&"the check found errors")),
        Err(e) => return Err(damaged(&e)),
    }
    let db = Db::open(temp).map_err(|e| match e {
        StoreError::Conflict(code) => Trouble::new(code, ""),
        e => damaged(&e),
    })?;
    match db.run_blocking(|c| has_users(c))? {
        true => Ok(db),
        false => Err(damaged(&"it has no users")),
    }
}

// Only Windows lets a test hold a file so that nobody else can read it.
#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use crate::copies::{place::Folder, shelf::earlier_key};

    /// The file that is held stands for one that the disk cannot read any more.
    #[test]
    fn a_recovery_file_that_cannot_be_read_hides_no_other() {
        use std::os::windows::fs::OpenOptionsExt;
        let [here, there] = [(); 2].map(|()| tempfile::tempdir().unwrap());
        let vault = Vault::open(here.path()).unwrap();
        let code = vault.create_recovery_code(here.path()).unwrap();
        let good = std::fs::read(here.path().join(RECOVERY_FILE)).unwrap();
        std::fs::write(there.path().join(RECOVERY_FILE), &good).unwrap();
        let shelf = Shelf::new(
            Box::new(Folder::open(there.path(), None).unwrap()),
            String::new(),
        );
        assert!(open_recovery(&shelf, &code).is_ok());

        let mut alone = std::fs::OpenOptions::new();
        let alone = alone.read(true).share_mode(0);
        let _held = alone.open(there.path().join(RECOVERY_FILE)).unwrap();
        let e = open_recovery(&shelf, &code).err().unwrap();
        assert_ne!(e.code, "wrong_recovery_code");
        assert_ne!(e.code, "restore_no_key", "there is one");
        std::fs::write(there.path().join(earlier_key(&good)), &good).unwrap();
        assert!(open_recovery(&shelf, &code).is_ok());
    }
}
