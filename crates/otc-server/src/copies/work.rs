//! Bringing a second copy up to date.

use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};

use jiff::{Timestamp, tz::TimeZone};
use otc_core::Severity;
use otc_store::{
    CopyFile, CopyItem, CopyTarget, Db, JobState, RECOVERY_FILE, areas, copy_counts, copy_file,
    copy_heads, copy_items, copy_target, forget_copy_files, installation_id, instance_id,
    is_object_used, is_recovery_sound, kept_recordings, looks_like_recovery, note_copy_attempt,
    note_copy_check, note_copy_done, note_copy_files, note_copy_heads, note_copy_lost,
    note_copy_place, note_copy_taken, note_recovery, now_ms, oldest_copy_files, past, setting,
    start_copy_over, want_copy,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use super::{
    about::{About, README},
    disk, fetch, history, key_of, open_shelf,
    shelf::{Found, Pace, Shelf, earlier_key, measure},
    tell,
    trouble::{self, Trouble},
};
use crate::{App, live::Live};

const MB: u64 = 1 << 20;
const DAY_MS: i64 = 24 * 3_600_000;
/// Daily copies of the database that are kept.
const DATABASES: usize = 14;
/// A look at older files comes every week or a day later. With a twelfth each time, and
/// everything that would otherwise wait too long, each file is read within 90 days.
const PART: u64 = 12;
const OLD_MS: i64 = 81 * DAY_MS;
/// Files whose names are told.
const LISTED: usize = 20;

/// `result` of a job of the kinds `copy` and `copy_check`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(default)]
pub struct CopyWork {
    /// Id and name of the target.
    pub target: String,
    pub name: String,
    /// Files that were written there, or read again.
    pub files: u32,
    pub bytes: u64,
    /// Files that were missing or damaged here and came back from a second copy.
    pub returned: u32,
    /// Files that were damaged or missing there, and how many of them were replaced.
    pub damaged: u32,
    pub repaired: u32,
    /// Files that are gone here and there, and the first of their names.
    pub lost: u32,
    pub lost_files: Vec<String>,
    /// Why it ended early, translated like the code of an error of the API.
    pub code: Option<String>,
}

impl CopyWork {
    fn lose(&mut self, path: &str) {
        self.lost += 1;
        if self.lost_files.len() < LISTED {
            self.lost_files.push(path.into());
        }
    }
}

/// One job with one target. Runs on a thread of its own.
pub struct Run<'a> {
    pub app: &'a App,
    pub target: CopyTarget,
    pub stop: &'a AtomicBool,
    /// Bytes.
    done: Cell<u64>,
    total: Cell<u64>,
    step: Cell<&'static str>,
    shown: Cell<Option<Instant>>,
    /// Written, but not in the database yet.
    noted: RefCell<Vec<CopyFile>>,
    noted_at: Cell<Instant>,
    /// What keeps the copy from being complete, although the rest can go on.
    held: RefCell<Option<Trouble>>,
}

impl<'a> Run<'a> {
    pub fn new(app: &'a App, target: CopyTarget, stop: &'a AtomicBool) -> Self {
        Self {
            app,
            target,
            stop,
            done: Cell::default(),
            total: Cell::default(),
            step: Cell::new(""),
            shown: Cell::default(),
            noted: RefCell::default(),
            noted_at: Cell::new(Instant::now()),
            held: RefCell::default(),
        }
    }

    fn step(&self, step: &'static str) {
        self.step.set(step);
        self.show();
    }

    fn show(&self) {
        self.shown.set(Some(Instant::now()));
        let megabytes = |bytes: u64| bytes.div_ceil(MB).try_into().unwrap_or(u32::MAX);
        let (done, total) = (self.done.get(), self.total.get());
        let job = self.app.jobs.change(&key_of(&self.target.id), |j| {
            j.state = JobState::Running;
            (j.done, j.total) = (megabytes(done.min(total)), megabytes(total));
            j.step = self.step.get().into();
        });
        if let Some(job) = job {
            self.app.publish(Live::Job(job));
        }
    }

    fn moved(&self, bytes: u64) {
        self.done.set(self.done.get() + bytes);
        let due = |t: Instant| t.elapsed() > Duration::from_millis(500);
        if self.shown.get().is_none_or(due) {
            self.show();
        }
    }

    /// Runs with something to call for every piece that was read.
    fn paced<T>(&self, work: impl FnOnce(&Pace) -> T) -> T {
        work(&Pace {
            stop: self.stop,
            moved: &|bytes| self.moved(bytes),
        })
    }

    fn silent(&self) -> Pace<'_> {
        Pace {
            stop: self.stop,
            moved: &|_| {},
        }
    }

    /// Keeps in mind what has arrived. Written in groups, because thousands of small files
    /// would otherwise wait for the disk here as well.
    fn note(&self, files: impl IntoIterator<Item = CopyFile>) -> Result<(), Trouble> {
        self.noted.borrow_mut().extend(files);
        let late = self.noted_at.get().elapsed() > Duration::from_secs(2);
        match late || self.noted.borrow().len() >= 200 {
            true => self.flush(),
            false => Ok(()),
        }
    }

    pub fn flush(&self) -> Result<(), Trouble> {
        self.noted_at.set(Instant::now());
        let files = self.noted.take();
        let db = &self.app.db;
        Ok(db.run_blocking(|c| note_copy_files(c, &self.target.id, &files))?)
    }

    fn forget(&self, paths: &[String]) -> Result<(), Trouble> {
        self.flush()?;
        let db = &self.app.db;
        Ok(db.run_blocking(|c| forget_copy_files(c, &self.target.id, paths))?)
    }

    /// Goes on with the other files, but the work does not end well. The first reason is told.
    fn hold(&self, t: Trouble) {
        tracing::warn!("the copy is not complete: {} {}", t.code, t.text);
        self.held.borrow_mut().get_or_insert(t);
    }

    fn held(&self) -> Result<(), Trouble> {
        self.held.take().map_or(Ok(()), Err)
    }

    /// Stores how many files are gone here and there, and tells it when there are more now.
    fn tell_lost(&self, work: &CopyWork, lost: u32) -> Result<(), Trouble> {
        let id = &self.target.id;
        let before = (self.app.db).run_blocking(|c| note_copy_lost(c, id, lost))?;
        if lost > before {
            let files: Vec<_> = work.lost_files.iter().take(5).collect();
            let data = json!({ "way": self.target.name, "target": id, "number": lost, "files": files, "total": lost });
            tell(self.app, "copy.source_damaged", Severity::Fault, data);
        }
        Ok(())
    }

    /// Opens the target and notices when it is no longer the one it was. `false` when it is
    /// not as the last copy has left it: one of two disks that take turns, or a NAS that was
    /// set back to an earlier day.
    fn open(&mut self) -> Result<(Shelf, bool), Trouble> {
        self.step("connect");
        let (app, id) = (self.app, self.target.id.clone());
        let shelf = open_shelf(app, &self.target)?;
        let storage = storage(app)?;
        let same = disk::same_disk(&storage, Path::new(&self.target.path));
        // Without its NAS or disk, the folder is an empty one on the disk of the system.
        let was_elsewhere = self.target.files > 0 && self.target.same_disk != Some(true);
        if cfg!(unix) && was_elsewhere && same == Some(true) {
            let text = format!("nothing is mounted at {}", self.target.path);
            return Err(Trouble::new(trouble::UNREACHABLE, text));
        }
        let room = shelf.room();
        let instance = app.db.run_blocking(|c| {
            note_copy_place(c, &id, same, room)?;
            instance_id(c)
        })?;
        let about = About::read(&shelf)?;
        if let Some(about) = about.as_ref().filter(|a| a.is_of_other(&instance))
            && !self.takes_over_from(about)
        {
            return Err(about.other_writer());
        }
        if self.target.files > 0 && shelf.size("README.txt")?.is_none() {
            // The same when the backups have a file system of their own: the empty folder below a
            // mount point is on that of the system. Whoever means it switches the way off and on.
            let is_on_system = || disk::same_disk(Path::new("/"), Path::new(&self.target.path));
            if cfg!(unix)
                && was_elsewhere
                && !self.target.takes_over
                && is_on_system() == Some(true)
            {
                let text = format!("nothing is mounted at {}", self.target.path);
                return Err(Trouble::new(trouble::UNREACHABLE, text));
            }
            // Another disk under the same letter, or somebody has emptied it.
            app.db.run_blocking(|c| {
                start_copy_over(c, &id)?;
                // This attempt goes on, and may take more than a day.
                note_copy_attempt(c, &id)
            })?;
            if self.target.done_at.is_some() {
                let data = json!({ "way": self.target.name, "target": id });
                tell(app, "copy.restarted", Severity::Warning, data);
            }
            self.target = app.db.run_blocking(|c| copy_target(c, &id))?;
        }
        shelf.put_small("README.txt", README.as_bytes())?;
        let is_as_left = about
            .as_ref()
            .is_some_and(|a| Some(a.at) == self.target.shows_at);
        if let Some(about) = about {
            if about.instance != instance {
                // At once, so that the other one sees it before it writes again.
                let ours = About {
                    instance,
                    since: now_ms(),
                    computer: crate::network::computer_name(),
                    ..about
                };
                ours.write(&shelf)?;
            }
            app.db.run_blocking(|c| note_copy_taken(c, &id))?;
        }
        Ok((shelf, is_as_left))
    }

    /// Whether somebody has switched this target on since the other one wrote there. The mark
    /// holds whatever the two clocks say; the time is for the second of two disks that take turns.
    fn takes_over_from(&self, other: &About) -> bool {
        let on = past(Some(self.target.switched_on), now_ms());
        self.target.takes_over || on.is_some_and(|on| other.at.max(other.since) < on)
    }
}

pub fn storage(app: &App) -> Result<PathBuf, Trouble> {
    let dir: Option<String> = app.db.run_blocking(|c| setting(c, "storage"))?;
    dir.map(PathBuf::from)
        .ok_or_else(|| Trouble::here("there is no backup folder yet"))
}

/// Where a file of the copy lies on this computer. The names come from a database that may have
/// been brought back from a place where others can write, so they must not lead anywhere else.
pub fn home(app: &App, storage: &Path, path: &str) -> Result<PathBuf, Trouble> {
    let is_plain = |part: &str| {
        let fits = |c: u8| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_');
        !part.is_empty() && !part.starts_with('.') && part.bytes().all(fits)
    };
    if !path.split('/').all(is_plain) {
        return Err(Trouble::here(format!("{path:?} is no name of a file")));
    }
    let root = match path.split('/').next() {
        Some("plans" | "screens") => &app.dir,
        _ => storage,
    };
    let parts = path.split('/');
    Ok(parts.fold(root.into(), |dir, part| dir.join(part)))
}

/// Removes the snapshots and unsent packs of a server that ended in the middle.
pub fn sweep(app: &App) {
    for entry in std::fs::read_dir(app.dir.join("temp"))
        .into_iter()
        .flatten()
        .flatten()
    {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with("copy-") && name.ends_with(".db") {
            let _ = std::fs::remove_file(entry.path());
        } else if name.starts_with(history::PACKS) {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// A copy of the database that is removed when the work is over.
struct Snapshot {
    /// Closed before the file is removed.
    db: Option<Db>,
    path: PathBuf,
}

impl Snapshot {
    fn take(app: &App) -> Result<Self, Trouble> {
        let name = format!("copy-{}.db", otc_store::new_id());
        let path = history::temp(&app.dir)?.join(name);
        let mut snapshot = Self { db: None, path };
        app.db.snapshot_blocking(&snapshot.path)?;
        snapshot.db = Some(Db::open_copy(&snapshot.path)?);
        Ok(snapshot)
    }

    fn db(&self) -> &Db {
        self.db.as_ref().expect("open until it is dropped")
    }
}

impl Drop for Snapshot {
    fn drop(&mut self) {
        self.db = None;
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Everything that is not there yet goes there, the programs first. The database comes after
/// the programs it names, so that the copy fits together at every moment. `full` also looks
/// whether the files of earlier copies are still in their places, here and there.
pub fn copy(run: &mut Run, work: &mut CopyWork, full: bool) -> Result<(), Trouble> {
    let app = run.app;
    let (shelf, is_as_left) = run.open()?;
    let (id, storage) = (run.target.id.clone(), storage(app)?);
    let full = full || !is_as_left || run.target.full_at.is_none();
    if full {
        run.step("look");
        let gone = missing_there(run, &shelf, is_as_left)?;
        run.forget(&gone)?;
    }
    let shows_at = now_ms();
    let snapshot = Snapshot::take(app)?;
    let (images, screens) = (run.target.images, run.target.screens);
    let items = (snapshot.db()).run_blocking(|c| copy_items(c, Some(&id), images, screens))?;
    let database = std::fs::metadata(&snapshot.path).map_err(Trouble::here)?;
    run.total
        .set(items.iter().map(|i| i.size).sum::<u64>() + database.len());
    let is = |folder: &'static str| move |i: &&CopyItem| i.path.starts_with(folder);

    run.step("programs");
    for item in items
        .iter()
        .filter(|i| !is("images/")(i) && !is("screens/")(i))
    {
        send(run, work, &shelf, &storage, item)?;
    }
    run.flush()?;
    run.step("history");
    let heads = snapshot.db().run_blocking(|c| copy_heads(c, &id))?;
    for heads in history::by_device(heads) {
        send_history(run, work, &shelf, &storage, &heads, full)?;
    }
    run.step("database");
    send_recovery(run, &shelf)?;
    send_database(run, &shelf, &snapshot, shows_at)?;

    for (step, folder) in [("images", "images/"), ("screens", "screens/")] {
        run.step(step);
        for item in items.iter().filter(is(folder)) {
            send(run, work, &shelf, &storage, item)?;
        }
    }
    run.flush()?;
    if full {
        run.step("look");
        bring_back(run, work, &shelf, &snapshot, &storage)?;
        tidy(run, &shelf, &snapshot)?;
    }

    run.tell_lost(work, work.lost)?;
    run.held()?;
    let is_back = app.db.run_blocking(|c| {
        note_copy_place(c, &id, copy_target(c, &id)?.same_disk, shelf.room())?;
        note_copy_done(c, &id, shows_at, full)
    })?;
    if is_back {
        let data = json!({ "way": run.target.name, "target": id });
        tell(app, "copy.back", Severity::Info, data);
    }
    Ok(())
}

/// Files that should be at the target but have no entry there any more. On another disk the
/// databases of the same days have another content, which nobody knows here.
fn missing_there(run: &Run, shelf: &Shelf, is_as_left: bool) -> Result<Vec<String>, Trouble> {
    let mut there = HashSet::new();
    let mut folders = vec![String::new()];
    while let Some(folder) = folders.pop() {
        run.paced(|p| p.go(0))?;
        for name in shelf.list(folder.trim_end_matches('/'))? {
            match name.ends_with('/') {
                true if folder.is_empty() && matches!(&*name, "incoming/" | "damaged/") => {}
                true => folders.push(format!("{folder}{name}")),
                false => _ = there.insert(format!("{folder}{name}")),
            }
        }
    }
    let db = &run.app.db;
    let known = db.run_blocking(|c| oldest_copy_files(c, &run.target.id))?;
    let gone = known.into_iter().map(|(f, _)| f.path);
    let is_other = |p: &String| !is_as_left && p.starts_with("database/");
    Ok(gone.filter(|p| !there.contains(p) || is_other(p)).collect())
}

/// The logs of a panel are deleted here after a while, perhaps since this work began.
fn is_wanted(run: &Run, item: &CopyItem) -> Result<bool, Trouble> {
    let sha256 = item.sha256.as_deref();
    let Some(sha256) = sha256.filter(|_| item.path.starts_with("objects/")) else {
        return Ok(true);
    };
    Ok((run.app.db).run_blocking(|c| is_object_used(c, sha256))?)
}

/// Of recordings from before their hash was kept only the length is known. A damaged one must
/// not take the place of a sound one there.
fn is_as_recorded(item: &CopyItem, source: &Path) -> Result<(), Trouble> {
    if item.sha256.is_some() || !item.path.starts_with("screens/") {
        return Ok(());
    }
    let size = std::fs::metadata(source).map_err(|e| Trouble::source(source, &e))?;
    match size.len() == item.size {
        true => Ok(()),
        false => Err(Trouble::new(
            trouble::SOURCE_DAMAGED,
            format!("{}: another length than recorded", source.display()),
        )),
    }
}

/// Copies one file. When it is missing or damaged here, another second copy may have it. Returns
/// whether it lies there now.
fn send(
    run: &Run,
    work: &mut CopyWork,
    shelf: &Shelf,
    storage: &Path,
    item: &CopyItem,
) -> Result<bool, Trouble> {
    let source = home(run.app, storage, &item.path)?;
    let put = || {
        is_as_recorded(item, &source)?;
        run.paced(|p| shelf.put(&item.path, &source, item.sha256.as_deref(), p))
    };
    let mut sent = put();
    if let Err(t) = &sent
        && t.is_about_source()
    {
        tracing::warn!("cannot copy: {}", t.text);
        // A recording may have reached its age meanwhile.
        if item.path.starts_with("screens/") || !is_wanted(run, item)? {
            return Ok(false);
        }
        let pace = run.silent();
        if fetch::from_any(run.app, &item.path, item.sha256.as_deref(), &source, &pace) {
            work.returned += 1;
            sent = put();
        }
    }
    match sent {
        Ok(file) => {
            work.files += 1;
            work.bytes += file.size;
            run.note([file])?;
            Ok(true)
        }
        Err(t) if t.is_about_source() => {
            work.lose(&item.path);
            Ok(false)
        }
        // One file that nobody may read must not keep all others from a second place.
        Err(t) if t.code == trouble::SOURCE_HELD => {
            run.hold(t);
            Ok(false)
        }
        Err(t) => Err(t),
    }
}

/// `full` also looks whether the repository there still shows what it has.
fn send_history(
    run: &Run,
    work: &mut CopyWork,
    shelf: &Shelf,
    storage: &Path,
    heads: &[otc_store::CopyHead],
    full: bool,
) -> Result<(), Trouble> {
    let Some(first) = heads.first() else {
        return Ok(());
    };
    let archive = run.app.archive_in(&storage.to_string_lossy());
    if heads.iter().all(|h| h.there.as_ref() == Some(&h.commit_id)) {
        // What is there does not depend on how the history is here.
        return match archive.repo(&first.device_id) {
            Ok(repo) if full => history::point(shelf, &repo, heads),
            _ => Ok(()),
        };
    }
    let temp = history::temp(&run.app.dir)?;
    let sent = match archive.repo(&first.device_id) {
        Ok(repo) => {
            if heads.iter().any(|h| !repo.has(&h.commit_id)) {
                fetch::history(run.app, &first.device_id, &repo);
            }
            run.paced(|p| history::send(shelf, &repo, heads, &temp, p))
        }
        Err(e) => Err(Trouble::new(trouble::SOURCE_DAMAGED, e)),
    };
    match sent {
        Ok(files) => {
            work.files += files.len() as u32;
            work.bytes += files.iter().map(|f| f.size).sum::<u64>();
            run.note(files)?;
            // The files first: without them nobody may believe that the history is there.
            run.flush()?;
            let db = &run.app.db;
            Ok(db.run_blocking(|c| note_copy_heads(c, &run.target.id, heads))?)
        }
        Err(t) if t.is_about_source() => {
            tracing::warn!("cannot copy a history: {}", t.text);
            work.lose(&history::folder(&first.device_id));
            Ok(())
        }
        Err(t) => Err(t),
    }
}

/// Without the recovery file nobody can come back from the copy. It goes there only as long as
/// it is what it was when it was made: a damaged one would take the place of a good one.
fn send_recovery(run: &Run, shelf: &Shelf) -> Result<(), Trouble> {
    let (db, path) = (&run.app.db, run.app.dir.join(RECOVERY_FILE));
    let is_key = |file: &Vec<u8>| looks_like_recovery(file);
    let here = std::fs::read(&path).ok().filter(is_key);
    let there = shelf.read_small(RECOVERY_FILE)?.filter(is_key);
    let Some(here) = here else {
        // The one that is there already stays, and stays good.
        if there.is_none() {
            run.hold(Trouble::new(trouble::NO_KEY, path.display()));
        }
        return Ok(());
    };
    let is_sound = db.run_blocking(|c| is_recovery_sound(c, &here))?;
    if is_sound == Some(false) {
        run.hold(Trouble::new(trouble::NO_KEY, path.display()));
        return Ok(());
    }
    if let Some(there) = there.filter(|there| *there != here) {
        // It may be the only one that opens with the code that somebody has printed.
        shelf.put_small(&earlier_key(&there), &there)?;
    } else if is_sound.is_none() {
        // From before its hash was kept. This one goes there, and from now on it is known.
        db.run_blocking(|c| note_recovery(c, &here))?;
    }
    shelf.put_small(RECOVERY_FILE, &here)
}

/// The copy of today is replaced until the day is over; the older ones stay for two weeks.
fn send_database(
    run: &Run,
    shelf: &Shelf,
    snapshot: &Snapshot,
    shows_at: i64,
) -> Result<(), Trouble> {
    let app = run.app;
    let instance = app.db.run_blocking(|c| instance_id(c))?;
    let about = About::read(shelf)?.unwrap_or_default();
    if about.is_of_other(&instance) {
        // It was switched on somewhere else while this copy was made.
        return Err(about.other_writer());
    }
    let since = match about.instance.is_empty() {
        true => now_ms(),
        false => about.since,
    };
    let today = Timestamp::now().to_zoned_datetime(TimeZone::system());
    let today = today.strftime("%Y-%m-%d").to_string();
    let file = |day: &str| format!("database/{day}.db");
    let sent = run.paced(|p| shelf.put(&file(&today), &snapshot.path, None, p))?;
    run.note([sent])?;
    let old = outdated(databases(shelf)?, &today);

    let (installation, plant, counts) = snapshot.db().run_blocking(|c| {
        let plant = areas(c)?.into_iter().find(|a| a.parent_id.is_none());
        let plant = plant.map(|a| a.name).unwrap_or_default();
        Ok((
            setting::<String>(c, "installation")?,
            plant,
            copy_counts(c)?,
        ))
    })?;
    let about = About {
        instance,
        since,
        database: today,
        ..About::new(&installation.unwrap_or_default(), plant, shows_at, counts)
    };
    about.write(shelf)?;
    app.db
        .run_blocking(|c| note_copy_taken(c, &run.target.id))?;
    // Only now: one that cannot be deleted must not keep a return at the day named before.
    let old: Vec<String> = old.iter().map(|day| file(day)).collect();
    for path in &old {
        shelf.remove(path)?;
    }
    run.forget(&old)
}

/// The days whose copies go now. Days that are still to come were written while the clock was
/// wrong, so they go first, but the one of today never does.
fn outdated(days: Vec<String>, today: &str) -> Vec<String> {
    let surplus = days.len().saturating_sub(DATABASES);
    let (to_come, past): (Vec<_>, Vec<_>) = days.into_iter().partition(|d| d.as_str() > today);
    let all = to_come.into_iter().chain(past);
    all.filter(|d| d != today).take(surplus).collect()
}

/// The days of which there is a copy of the database, the oldest first.
fn databases(shelf: &Shelf) -> Result<Vec<String>, Trouble> {
    Ok(days(&shelf.list("database")?))
}

pub fn days(names: &[String]) -> Vec<String> {
    let days = names.iter().filter_map(|n| n.strip_suffix(".db"));
    let is_day = |d: &&str| d.len() == 10 && d.parse::<jiff::civil::Date>().is_ok();
    days.filter(is_day).map(String::from).collect()
}

/// Fetches what has disappeared here, for example after a disk error or a mistake.
fn bring_back(
    run: &Run,
    work: &mut CopyWork,
    shelf: &Shelf,
    snapshot: &Snapshot,
    storage: &Path,
) -> Result<(), Trouble> {
    let images = run.target.images;
    let all = snapshot
        .db()
        .run_blocking(|c| copy_items(c, None, images, false))?;
    for item in all {
        let here = home(run.app, storage, &item.path)?;
        if here.is_file() || !is_wanted(run, &item)? {
            continue;
        }
        run.paced(|p| p.go(0))?;
        let known = run
            .app
            .db
            .run_blocking(|c| copy_file(c, &run.target.id, &item.path))?;
        // Without an entry the loss was counted when it could not be sent.
        if let Some(file) = known {
            match fetch::one(shelf, &file.path, Some(&file.sha256), &here, &run.silent()) {
                Ok(()) => work.returned += 1,
                Err(t) if t.is_about_source() => {
                    work.lose(&item.path);
                    // The next copy would otherwise believe that it is there.
                    run.forget(std::slice::from_ref(&item.path))?;
                }
                Err(t) => return Err(t),
            }
        }
    }
    if work.returned > 0 {
        let data =
            json!({ "way": run.target.name, "target": run.target.id, "number": work.returned });
        tell(run.app, "copy.fetched", Severity::Warning, data);
    }
    Ok(())
}

/// Recordings are kept as long there as here. What unfinished copies left behind goes.
fn tidy(run: &Run, shelf: &Shelf, snapshot: &Snapshot) -> Result<(), Trouble> {
    let kept = snapshot.db().run_blocking(|c| kept_recordings(c))?;
    let kept: HashSet<String> = kept.into_iter().collect();
    let mut old = vec![];
    for name in shelf.list("screens")? {
        let id = name.strip_suffix(".vnc");
        if id.is_some_and(|id| !kept.contains(id)) {
            old.push(format!("screens/{name}"));
        }
    }
    for path in &old {
        shelf.remove(path)?;
    }
    run.forget(&old)?;
    for name in shelf
        .list("incoming")?
        .iter()
        .filter(|n| n.ends_with(".part"))
    {
        shelf.remove(&format!("incoming/{name}"))?;
    }
    Ok(())
}

/// Reads the files again that were not read for the longest time, here and there, and replaces
/// what is damaged on one side with the sound file of the other.
pub fn check(run: &mut Run, work: &mut CopyWork) -> Result<(), Trouble> {
    let ended = read_again(run, work).and_then(|()| run.held());
    // What was found counts, also when the target went away in the middle.
    let (app, id, is_complete) = (run.app, &run.target.id, ended.is_ok());
    let lost = app.db.run_blocking(|c| {
        note_copy_check(c, id, is_complete, work.damaged, work.repaired)?;
        Ok(copy_target(c, id)?.lost)
    })?;
    if work.damaged + work.returned > 0 {
        let data = json!({ "way": run.target.name, "target": id, "number": work.damaged, "repaired": work.repaired,
                           "returned": work.returned, "lost": work.lost });
        tell(app, "copy.damaged", Severity::Warning, data);
    }
    if work.lost > 0 {
        run.tell_lost(work, lost + work.lost)?;
    }
    ended
}

fn read_again(run: &mut Run, work: &mut CopyWork) -> Result<(), Trouble> {
    let app = run.app;
    let (shelf, is_as_left) = run.open()?;
    let (id, storage) = (run.target.id.clone(), storage(app)?);
    if !is_as_left {
        // What another disk does not have is not damaged. It follows with a copy.
        let gone = missing_there(run, &shelf, is_as_left)?;
        run.forget(&gone)?;
        app.db.run_blocking(|c| want_copy(c, &id))?;
    }
    let (files, wanted) = app.db.run_blocking(|c| {
        let files = oldest_copy_files(c, &id)?;
        Ok((files, copy_items(c, None, true, false)?))
    })?;
    let wanted: HashSet<String> = wanted.into_iter().map(|i| i.path).collect();
    let (mut part, before) = (run.target.bytes.div_ceil(PART), now_ms() - OLD_MS);
    let old = files.iter().filter(|(_, read_at)| *read_at < before);
    run.total.set(part.max(old.map(|(f, _)| f.size).sum()));
    run.step("check");
    let mut histories = HashSet::new();
    let mut held = 0;
    // One file that cannot be read or moved must not keep all behind it from being read. When
    // there are many, it is not about them.
    let mut pass_over = |path: &str, t: Trouble| {
        held += 1;
        match t.is_about_one_file() && held <= LISTED {
            true => {
                run.hold(Trouble::new(t.code, format!("{path}: {}", t.text)));
                Ok(())
            }
            false => Err(t),
        }
    };
    for (file, read_at) in files {
        if part == 0 && read_at >= before {
            break;
        }
        // Its history was sent again a moment ago.
        let device = file.path.strip_prefix("history/");
        let device = device.and_then(|d| Some(d.split_once(".git/")?.0.to_owned()));
        if device.as_ref().is_some_and(|d| histories.contains(d)) {
            continue;
        }
        let here = home(app, &storage, &file.path)?;
        let found = match run.paced(|p| shelf.verify(&file, p)) {
            Ok(found) => found,
            Err(t) => {
                pass_over(&file.path, t)?;
                continue;
            }
        };
        work.files += 1;
        work.bytes += file.size;
        part = part.saturating_sub(file.size);
        let has_original = wanted.contains(&file.path);
        let sound_here = || match measure(&here, &run.silent()) {
            Ok((_, sha256)) => Ok(sha256 == file.sha256),
            Err(t) if t.is_about_source() => Ok(false),
            Err(t) if t.code == trouble::SOURCE_HELD => {
                run.hold(t);
                Ok(true)
            }
            Err(t) => Err(t),
        };
        if found == Found::Sound {
            if has_original && !sound_here()? {
                let pace = run.silent();
                match fetch::one(&shelf, &file.path, Some(&file.sha256), &here, &pace) {
                    Ok(()) => work.returned += 1,
                    Err(t) => {
                        pass_over(&file.path, t)?;
                        continue;
                    }
                }
            }
            run.note([file])?;
            continue;
        }
        tracing::warn!("{} is damaged or missing at {}", file.path, run.target.name);
        if found == Found::Damaged
            && let Err(t) = shelf.set_aside(&file.path)
        {
            pass_over(&file.path, t)?;
            continue;
        }
        work.damaged += 1;
        run.forget(std::slice::from_ref(&file.path))?;
        if let Some(device) = device {
            let heads = app.db.run_blocking(|c| copy_heads(c, &id))?;
            let mut heads: Vec<_> = heads
                .into_iter()
                .filter(|h| h.device_id == device)
                .collect();
            heads.iter_mut().for_each(|h| h.there = None);
            let lost = work.lost;
            send_history(run, work, &shelf, &storage, &heads, false)?;
            work.repaired += u32::from(work.lost == lost && !heads.is_empty());
            histories.insert(device);
        } else if has_original {
            let item = CopyItem {
                path: file.path.clone(),
                size: file.size,
                sha256: Some(file.sha256.clone()),
            };
            work.repaired += u32::from(send(run, work, &shelf, &storage, &item)?);
        }
    }
    run.flush()
}

/// The folder of this installation at a target, made up at its first use.
pub fn installation(app: &App) -> Result<String, Trouble> {
    Ok(app.db.run_blocking(|c| installation_id(c))?)
}

#[cfg(test)]
mod tests;
