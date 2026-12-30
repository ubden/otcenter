//! Second copies of all backups on another disk or another computer: where they lie, when they
//! are made, and the way back.

mod about;
mod disk;
mod fetch;
mod history;
mod place;
mod probe;
mod restore;
mod rounds;
mod share;
mod shelf;
mod trouble;
mod work;

use std::{
    collections::HashMap,
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::Instant,
};

use otc_core::{ErrorKind, Severity};
use otc_store::{
    CopyTarget, INTERRUPTED, Job, JobKind, JobState, Reason, StoreError, add_event, audit,
    copy_target, note_check_failed, note_copy_attempt, note_copy_failed, now_ms, past, save_job,
};
use serde_json::{Value, json};

pub use disk::room;
pub use fetch::Helper;
pub use probe::{save, test};
pub use restore::{
    RestoreFound, RestoreInput, RestoreLook, RestorePhase, RestoreState, Restores, look, restore,
};
pub use rounds::run;
pub use shelf::recorded;
use trouble::Trouble;
use work::{CopyWork, Run};

use crate::{
    App,
    error::{ApiError, ApiResult},
    jobs::queued,
    live::Live,
};

#[derive(Default)]
pub struct Copies {
    /// Ends the work with a target.
    stops: Mutex<HashMap<String, Arc<AtomicBool>>>,
    /// Looks at older files that somebody has stopped.
    put_off: Mutex<HashMap<String, Instant>>,
    fetches: fetch::Fetches,
    /// The server is ending. What is stopped now has not been put off by anybody.
    ending: AtomicBool,
    /// Work whose result is not stored yet.
    at_work: AtomicUsize,
    pub restores: Restores,
}

impl Copies {
    /// At the end of the server: running work stops soon and goes on at the next start.
    pub fn pause(&self) {
        self.ending.store(true, Ordering::SeqCst);
        for stop in self.stops.lock().unwrap().values() {
            stop.store(true, Ordering::Relaxed);
        }
    }

    pub fn is_at_work(&self) -> bool {
        self.at_work.load(Ordering::SeqCst) > 0
    }

    fn is_ending(&self) -> bool {
        self.ending.load(Ordering::SeqCst)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Task {
    /// `full` also looks for files that have disappeared.
    Copy {
        full: bool,
    },
    Check,
}

/// Place of the one job with this target among the active jobs.
fn key_of(target_id: &str) -> String {
    format!("copy:{target_id}")
}

pub fn is_busy(app: &App, target_id: &str) -> bool {
    app.jobs.is_active(&key_of(target_id))
}

/// Stores an event and shows it, for threads that wait for the database.
fn tell(app: &App, kind: &'static str, severity: Severity, data: Value) {
    let stored = app
        .db
        .run_blocking(|c| add_event(c, None, kind, severity, data));
    match stored {
        Ok(e) => app.publish(Live::Event(e)),
        Err(e) => tracing::error!("cannot store an event: {e}"),
    }
}

/// Signs in where it is needed and opens the folder that the user has chosen.
fn open_place(
    path: &str,
    username: &str,
    password: &str,
) -> Result<Box<dyn place::Place>, Trouble> {
    let share = share::share_of(path).filter(|_| !username.is_empty());
    let login = share.map(|s| share::Login::open(&s, username, password));
    let folder = place::Folder::open(Path::new(path), login.transpose()?);
    let folder = folder.map_err(|e| {
        let top = Path::new(path).ancestors().last();
        // The disk or the share is there, only the folder is not.
        match top.is_some_and(|t| t.is_dir()) && !Path::new(path).exists() {
            true => Trouble::new(trouble::NO_FOLDER, path),
            false => e.into(),
        }
    })?;
    Ok(Box::new(folder))
}

/// The folder of this installation at a target.
fn open_shelf(app: &App, t: &CopyTarget) -> Result<shelf::Shelf, Trouble> {
    let password = match &t.secret_id {
        Some(id) => app.db.run_blocking(|c| app.vault.get(c, id))?,
        None => String::new(),
    };
    let place = open_place(&t.path, &t.username, &password)?;
    Ok(shelf::Shelf::of(place, &work::installation(app)?))
}

/// Begins work with a target, or returns the work that is going on there.
pub async fn start(app: &App, target_id: &str, task: Task, actor: &str) -> ApiResult<Job> {
    let (app, id, actor) = (app.clone(), target_id.to_owned(), actor.to_owned());
    // Not part of the request: a browser that goes away must not leave the target busy.
    let begun = tokio::task::spawn_blocking(move || begin(&app, &id, task, &actor));
    begun.await.map_err(ApiError::internal)?
}

fn begin(app: &App, id: &str, task: Task, actor: &str) -> ApiResult<Job> {
    let kind = match task {
        Task::Copy { .. } => JobKind::Copy,
        Task::Check => JobKind::CopyCheck,
    };
    let reason = match actor {
        "" => Reason::Schedule,
        _ => Reason::Manual,
    };
    let mut job = queued(kind, "", reason, actor);
    job.device_id = None;
    let mut work = CopyWork {
        target: id.into(),
        ..CopyWork::default()
    };
    job.result = json!(work);
    let key = key_of(id);
    let stop = Arc::<AtomicBool>::default();
    {
        // Together: whoever sees the job can stop it.
        let mut stops = app.copies.stops.lock().unwrap();
        if let Err(refused) = app.jobs.enter(&key, job.clone()) {
            return refused.there();
        }
        stops.insert(id.into(), stop.clone());
    }
    let leave = || {
        app.copies.stops.lock().unwrap().remove(id);
        app.jobs.leave(&key)
    };
    let begun = app.db.run_blocking(|c| {
        let tx = c.transaction()?;
        // Only now that the place is taken: until then somebody may still change the target,
        // see `save` in `probe.rs`.
        let target = copy_target(&tx, id)?;
        if !target.enabled {
            return Err(StoreError::Conflict("copy_off"));
        }
        work.name = target.name.clone();
        job.result = json!(work);
        save_job(&tx, &job)?;
        if let Task::Copy { .. } = task {
            note_copy_attempt(&tx, id)?;
        }
        match task {
            _ if actor.is_empty() => {}
            Task::Copy { .. } => audit(&tx, actor, "copy.start", &target.name, json!({}))?,
            Task::Check => audit(&tx, actor, "copy.check", &target.name, json!({}))?,
        }
        tx.commit()?;
        Ok(target)
    });
    let target = match begun {
        Ok(target) => target,
        Err(e) => {
            leave();
            return Err(e.into());
        }
    };
    app.jobs.change(&key, |j| j.result = job.result.clone());
    // Before the work begins, or its end could be told first.
    app.publish(Live::Job(job.clone()));
    if app.copies.is_ending() {
        stop.store(true, Ordering::Relaxed);
    }
    let this = app.clone();
    // Not a thread of the runtime, which would wait for hours when the server ends.
    let thread = std::thread::Builder::new().name("second copy".into());
    app.copies.at_work.fetch_add(1, Ordering::SeqCst);
    let spawned = thread.spawn(move || {
        carry_out(&this, target, task, work, &stop);
        this.copies.at_work.fetch_sub(1, Ordering::SeqCst);
    });
    if let Err(e) = spawned {
        app.copies.at_work.fetch_sub(1, Ordering::SeqCst);
        if let Some(mut job) = leave() {
            job.state = JobState::Failed;
            job.finished_at = Some(now_ms());
            app.publish(Live::Job(job));
        }
        return Err(ApiError::internal(e));
    }
    Ok(job)
}

fn carry_out(app: &App, target: CopyTarget, task: Task, mut work: CopyWork, stop: &AtomicBool) {
    let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut run = Run::new(app, target.clone(), stop);
        let ended = match task {
            Task::Copy { full } => work::copy(&mut run, &mut work, full),
            Task::Check => work::check(&mut run, &mut work),
        };
        // What has arrived is not sent again, however this ended.
        ended.and(run.flush())
    }));
    let ended = done.unwrap_or_else(|_| Err(Trouble::here("the work ended unexpectedly")));
    if let Err(e) = finish(app, &target, task, work, ended, stop) {
        tracing::error!("cannot store the result of a second copy: {e}");
    }
}

fn finish(
    app: &App,
    target: &CopyTarget,
    task: Task,
    mut work: CopyWork,
    ended: Result<(), Trouble>,
    stop: &AtomicBool,
) -> Result<(), StoreError> {
    // From here on nobody can stop it, so the flag is read after this.
    app.copies.stops.lock().unwrap().remove(&target.id);
    let is_stopped = ended.is_err() && stop.load(Ordering::Relaxed);
    let is_cut_off = is_stopped && app.copies.is_ending();
    // What else went wrong after a stop does not matter: a connection may take a minute to fail.
    let trouble = ended.err().map(|t| match is_stopped {
        true => Trouble::stopped(),
        false => t,
    });
    work.code = trouble.as_ref().map(|t| t.code.into());
    let key = key_of(&target.id);
    app.jobs.change(&key, |j| {
        j.finished_at = Some(now_ms());
        j.step.clear();
        j.result = json!(work);
        j.state = match &trouble {
            None => JobState::Done,
            Some(_) if is_cut_off => {
                j.error_text = Some(INTERRUPTED.into());
                JobState::Failed
            }
            Some(t) => {
                j.error_text = Some(t.text.clone());
                j.error_kind = (t.code == trouble::UNREACHABLE).then_some(ErrorKind::Unreachable);
                JobState::Failed
            }
        };
    });
    // The place is free before anybody can read that the work has ended.
    let Some(job) = app.jobs.leave(&key) else {
        return Ok(());
    };
    if is_stopped && !is_cut_off && task == Task::Check {
        let mut put_off = app.copies.put_off.lock().unwrap();
        put_off.insert(target.id.clone(), Instant::now());
    }
    let stored = app.db.run_blocking(|c| {
        save_job(c, &job)?;
        match &trouble {
            Some(_) if is_cut_off || is_stopped && task == Task::Check => Ok(()),
            Some(t) if task == Task::Check => {
                tracing::warn!("check at {}: {} {}", target.name, t.code, t.text);
                let wait = rounds::check_again(target, now_ms());
                note_check_failed(c, &target.id, (t.code, &t.text), wait)
            }
            Some(t) => {
                tracing::warn!("second copy at {}: {} {}", target.name, t.code, t.text);
                let wait = rounds::wait_until(target, is_stopped, now_ms());
                note_copy_failed(c, &target.id, (t.code, &t.text), is_stopped, wait)
            }
            None => Ok(()),
        }
    });
    app.publish(Live::Job(job));
    app.publish(Live::Copies);
    stored
}

/// Asks work with a target to stop. `false` when this is no such job.
pub async fn stop(app: &App, job_id: &str, actor: &str) -> ApiResult<bool> {
    let Some(job) = app.jobs.find(job_id) else {
        return Ok(false);
    };
    if !matches!(job.kind, JobKind::Copy | JobKind::CopyCheck) {
        return Ok(false);
    }
    let work: CopyWork = serde_json::from_value(job.result).unwrap_or_default();
    match app.copies.stops.lock().unwrap().get(&work.target) {
        Some(stop) => stop.store(true, Ordering::Relaxed),
        // It has just ended by itself.
        None => return Ok(false),
    }
    let (actor, now) = (actor.to_owned(), now_ms());
    app.db
        .run(move |c| {
            // What a person wants holds even if the server ends before the work does.
            if job.kind == JobKind::Copy
                && let Ok(target) = copy_target(c, &work.target)
                // The copy may be complete already.
                && past(target.done_at, now).is_none_or(|at| at < job.created_at)
            {
                let wait = rounds::wait_until(&target, true, now);
                note_copy_failed(c, &target.id, (trouble::STOPPED, ""), true, wait)?;
            }
            audit(c, &actor, "copy.stop", &work.name, json!({}))
        })
        .await?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use otc_store::{CopyKind, CopyTargetInput, note_copy_done, save_copy_target};

    use super::*;
    use crate::{CardAccess, Config, LoadPace};

    /// Work with a target that is going on, as [`begin`] leaves it, but without its thread.
    struct Bench {
        _dir: tempfile::TempDir,
        app: App,
        target: String,
        job: Job,
        stop: Arc<AtomicBool>,
        task: Task,
    }

    impl Bench {
        async fn new(task: Task) -> Self {
            let dir = tempfile::tempdir().unwrap();
            let config = Config {
                dir: dir.path().into(),
                loads: LoadPace::default(),
            };
            let app = App::open_with(config, CardAccess::default()).await;
            let app = app.map_err(|e| e.to_string()).unwrap();
            let input = CopyTargetInput {
                name: "NAS".into(),
                kind: CopyKind::Folder,
                path: r"\\nas\yedek".into(),
                username: String::new(),
                password: None,
                images: false,
                screens: false,
                daily_at: 180,
                enabled: true,
            };
            let made = |c: &mut _| save_copy_target(c, &app.vault, None, &input);
            let target = app.db.run_blocking(made).unwrap().id;
            let kind = match task {
                Task::Check => JobKind::CopyCheck,
                Task::Copy { .. } => JobKind::Copy,
            };
            let mut job = queued(kind, "", Reason::Manual, "admin");
            job.device_id = None;
            let work = CopyWork {
                target: target.clone(),
                ..CopyWork::default()
            };
            job.result = json!(work);
            app.jobs.enter(&key_of(&target), job.clone()).unwrap();
            let stop = Arc::<AtomicBool>::default();
            let mut stops = app.copies.stops.lock().unwrap();
            stops.insert(target.clone(), stop.clone());
            drop(stops);
            Self {
                _dir: dir,
                app,
                target,
                job,
                stop,
                task,
            }
        }

        async fn copy() -> Self {
            Self::new(Task::Copy { full: true }).await
        }

        async fn press_stop(&self) -> bool {
            stop(&self.app, &self.job.id, "admin").await.unwrap()
        }

        fn target(&self) -> CopyTarget {
            let get = |c: &mut _| copy_target(c, &self.target);
            self.app.db.run_blocking(get).unwrap()
        }

        fn note_done(&self) {
            let note = |c: &mut _| note_copy_done(c, &self.target, now_ms(), true);
            self.app.db.run_blocking(note).unwrap();
        }

        /// Returns the job as it was stored.
        fn end(&self, ended: Result<(), Trouble>) -> Job {
            let work = serde_json::from_value(self.job.result.clone()).unwrap();
            let target = self.target();
            finish(&self.app, &target, self.task, work, ended, &self.stop).unwrap();
            let jobs = self.app.db.run_blocking(|c| otc_store::jobs(c, 10));
            jobs.unwrap().pop().unwrap()
        }
    }

    fn unreachable() -> Result<(), Trouble> {
        Err(Trouble::new(trouble::UNREACHABLE, "the network is gone"))
    }

    #[tokio::test]
    async fn a_stop_holds_whatever_the_work_ends_with() {
        let no_key = Err(Trouble::new(trouble::NO_KEY, "recovery.key"));
        let unexpected = Err(Trouble::here("the work ended unexpectedly"));
        for ended in [unreachable(), no_key, unexpected, Err(Trouble::stopped())] {
            let b = Bench::copy().await;
            assert!(b.press_stop().await);
            let job = b.end(ended);
            assert_eq!(job.state, JobState::Failed);
            assert_eq!(job.result["code"], trouble::STOPPED);
            assert_eq!(job.error_kind, None);
            let t = b.target();
            assert_eq!(t.error_code.as_deref(), Some(trouble::STOPPED));
            assert_eq!(t.failures, 0);
            assert_eq!(t.wait_until, rounds::wait_until(&t, true, now_ms()));
        }
    }

    #[tokio::test]
    async fn without_a_stop_the_reason_is_told_and_it_is_tried_soon() {
        let b = Bench::copy().await;
        let job = b.end(unreachable());
        assert_eq!(job.result["code"], trouble::UNREACHABLE);
        let t = b.target();
        assert_eq!(t.error_code.as_deref(), Some(trouble::UNREACHABLE));
        assert_eq!(t.failures, 1);
        assert!(t.wait_until <= now_ms() + 5 * 60 * 1000);
    }

    #[tokio::test]
    async fn a_stopped_check_is_put_off_and_is_no_failure() {
        let b = Bench::new(Task::Check).await;
        assert!(b.press_stop().await);
        assert_eq!(b.end(unreachable()).result["code"], trouble::STOPPED);
        let t = b.target();
        assert_eq!((t.error_code, t.failures, t.wait_until), (None, 0, 0));
        let put_off = b.app.copies.put_off.lock().unwrap();
        assert!(put_off.contains_key(&b.target));
    }

    #[tokio::test]
    async fn a_check_that_fails_is_no_failure_of_the_copies() {
        let b = Bench::new(Task::Check).await;
        let job = b.end(unreachable());
        assert_eq!(job.result["code"], trouble::UNREACHABLE);
        let t = b.target();
        assert_eq!((t.error_code, t.failures, t.wait_until), (None, 0, 0));
        assert_eq!(t.check_error_code.as_deref(), Some(trouble::UNREACHABLE));
        assert_eq!(t.check_failures, 1);
        assert!(t.check_wait_until > now_ms());
        b.note_done();
        assert!(
            b.target().check_error_code.is_some(),
            "a copy tells nothing"
        );
    }

    #[tokio::test]
    async fn a_target_that_is_off_is_not_busy_afterwards() {
        let b = Bench::copy().await;
        b.end(Ok(()));
        let off = |c: &mut otc_store::Connection| {
            Ok(c.execute("UPDATE copy_target SET enabled = 0", [])?)
        };
        b.app.db.run_blocking(off).unwrap();
        let begun = start(&b.app, &b.target, Task::Check, "admin").await;
        assert_eq!(begun.unwrap_err().code, "copy_off");
        assert!(!is_busy(&b.app, &b.target));
        assert!(b.app.copies.stops.lock().unwrap().is_empty());
        let begun = start(&b.app, "nobody", Task::Check, "").await;
        assert_eq!(begun.unwrap_err().code, "not_found");
    }

    /// Otherwise a change that is saved at the same moment would be missed by both.
    #[tokio::test]
    async fn work_takes_its_place_before_it_reads_the_target() {
        let b = Bench::copy().await;
        b.end(Ok(()));
        let begun = b.app.db.run_blocking(|c| {
            let (app, id) = (b.app.clone(), b.target.clone());
            let work = std::thread::spawn(move || begin(&app, &id, Task::Check, ""));
            let from = Instant::now();
            while !is_busy(&b.app, &b.target) {
                assert!(from.elapsed().as_secs() < 10, "it waits for the database");
                std::thread::yield_now();
            }
            c.execute("UPDATE copy_target SET enabled = 0", [])?;
            Ok(work)
        });
        let begun = begun.unwrap().join().unwrap();
        assert_eq!(begun.unwrap_err().code, "copy_off");
    }

    /// A copy that never ends leaves nothing else for the alarm to go by.
    #[tokio::test]
    async fn the_beginning_of_a_copy_is_noted() {
        let b = Bench::copy().await;
        b.end(Ok(()));
        let nowhere = b._dir.path().join("nowhere").display().to_string();
        let set = "UPDATE copy_target SET path = ?1";
        let set = |c: &mut otc_store::Connection| Ok(c.execute(set, [nowhere])?);
        b.app.db.run_blocking(set).unwrap();
        begin(&b.app, &b.target, Task::Copy { full: true }, "").unwrap();
        assert!(b.target().trying_since.is_some());
        while is_busy(&b.app, &b.target) {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    }

    #[tokio::test]
    async fn a_target_does_not_change_under_its_work() {
        let b = Bench::copy().await;
        let mut input = CopyTargetInput {
            name: "NAS".into(),
            kind: CopyKind::Folder,
            path: r"\\nas\yeni".into(),
            username: String::new(),
            password: None,
            images: false,
            screens: false,
            daily_at: 180,
            enabled: true,
        };
        // The copy has begun after the first look, while the new place was tried.
        let stored = probe::store(&b.app, Some(&b.target), &input);
        assert_eq!(stored.unwrap_err().code, "copy_busy");
        assert_eq!(b.target().path, r"\\nas\yedek");
        b.end(Ok(()));
        input.path = r"\\nas\sonra".into();
        probe::store(&b.app, Some(&b.target), &input).unwrap();
        assert_eq!(b.target().path, input.path);
    }

    #[tokio::test]
    async fn a_finished_copy_stays_one() {
        // Stop comes too late, or the work did not look at it any more.
        for is_late in [true, false] {
            let b = Bench::copy().await;
            if is_late {
                b.note_done();
            }
            assert!(b.press_stop().await);
            if !is_late {
                b.note_done();
            }
            let job = b.end(Ok(()));
            assert_eq!((job.state, job.error_text), (JobState::Done, None));
            assert_eq!(job.result["code"], Value::Null);
            let t = b.target();
            assert_eq!((t.error_code, t.wait_until), (None, 0));
            assert!(t.done_at.is_some());
        }
    }

    #[tokio::test]
    async fn the_end_of_the_server_is_nobodys_wish() {
        let b = Bench::copy().await;
        b.app.copies.pause();
        let job = b.end(unreachable());
        assert_eq!(job.error_text.as_deref(), Some(INTERRUPTED));
        let t = b.target();
        assert_eq!((t.error_code, t.failures, t.wait_until), (None, 0, 0));

        // But what somebody has wanted before that holds.
        let b = Bench::copy().await;
        assert!(b.press_stop().await);
        b.app.copies.pause();
        let job = b.end(unreachable());
        assert_eq!(job.error_text.as_deref(), Some(INTERRUPTED));
        let t = b.target();
        assert_eq!(t.error_code.as_deref(), Some(trouble::STOPPED));
        assert_eq!(t.wait_until, rounds::wait_until(&t, true, now_ms()));
    }

    /// The error is being stored already, and would come after the wish.
    #[tokio::test]
    async fn work_that_is_over_cannot_be_stopped() {
        let b = Bench::copy().await;
        b.app.copies.stops.lock().unwrap().remove(&b.target);
        assert!(!b.press_stop().await);
        assert_eq!(b.target().error_code, None);
    }
}
