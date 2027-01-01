//! Work in the background: backups, one per device and a few at a time, and the list of
//! everything that is running.

use std::{
    collections::{HashMap, hash_map::Entry},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use otc_core::{
    Access, Capability, Capture, Driver, DriverError, DriverResult, Endpoint, ErrorKind,
    Fingerprint, Function, Progress, Severity, UNATTENDED,
};
use otc_store::{
    Device, Job, JobKind, JobState, Reason, Stream, Version, device, jobs, last_version, new_id,
    note_failure, note_success, now_ms, save_job, set_version_print,
};
use serde_json::json;
use tokio::sync::Semaphore;

use crate::{ApiError, App, error::ApiResult, live::Live, tools};

const PARALLEL: usize = 4;
/// How often a program that changes while it is being read is read again.
const ATTEMPTS: usize = 3;

pub struct Jobs {
    /// Unfinished jobs; those of backups have the id of their device as key. The database
    /// learns only about the beginning and the end.
    active: Mutex<HashMap<String, Job>>,
    slots: Arc<Semaphore>,
    /// An update is about to stop this server, so nothing new may begin.
    closed: AtomicBool,
    /// The server is about to end and only waits for work that must not break off.
    ending: AtomicBool,
}

impl Default for Jobs {
    fn default() -> Self {
        Self {
            active: Mutex::default(),
            slots: Arc::new(Semaphore::new(PARALLEL)),
            closed: AtomicBool::default(),
            ending: AtomicBool::default(),
        }
    }
}

/// Why a job may not begin.
#[derive(Debug)]
pub enum Refused {
    /// There is an unfinished one with the same key.
    Busy(Box<Job>),
    Updating,
    Ending,
}

impl Refused {
    /// For work that is asked for twice without harm: the job that is there already.
    pub fn there(self) -> ApiResult<Job> {
        match self {
            Self::Busy(job) => Ok(*job),
            Self::Updating => Err(updating()),
            Self::Ending => Err(ending()),
        }
    }

    /// For work of which there can only be one. `busy` says that.
    pub fn or(self, busy: &str) -> ApiError {
        match self {
            Self::Busy(_) => ApiError::conflict(busy),
            Self::Updating => updating(),
            Self::Ending => ending(),
        }
    }
}

fn updating() -> ApiError {
    ApiError::conflict(Jobs::UPDATING)
}

fn ending() -> ApiError {
    ApiError::conflict(Jobs::ENDING)
}

impl Jobs {
    /// The code for everything that an update keeps from beginning.
    pub const UPDATING: &str = "update_installing";
    const ENDING: &str = "server_stopping";

    /// From here on no new job begins. Whatever has begun before can be seen.
    pub fn close(&self) {
        let _active = self.active.lock().unwrap();
        self.closed.store(true, Ordering::SeqCst);
    }

    pub fn open(&self) {
        self.closed.store(false, Ordering::SeqCst);
    }

    /// The same for a server that ends. There is no way back.
    pub fn end(&self) {
        let _active = self.active.lock().unwrap();
        self.ending.store(true, Ordering::SeqCst);
    }

    pub fn is_closed(&self) -> bool {
        self.closed.load(Ordering::SeqCst) || self.ending.load(Ordering::SeqCst)
    }

    pub fn why_closed(&self) -> &'static str {
        match self.ending.load(Ordering::SeqCst) {
            true => Self::ENDING,
            false => Self::UPDATING,
        }
    }

    pub fn is_active(&self, key: &str) -> bool {
        self.active.lock().unwrap().contains_key(key)
    }

    pub fn any(&self, test: impl Fn(&Job) -> bool) -> bool {
        self.active.lock().unwrap().values().any(test)
    }

    /// Whether work with a card or an image of this device is going on.
    pub fn has_card_work(&self, device_id: &str) -> bool {
        let active = self.active.lock().unwrap();
        active.values().any(|j| {
            !matches!(
                j.kind,
                JobKind::Backup | JobKind::Load | JobKind::Data | JobKind::Restore
            ) && j.device_id.as_deref() == Some(device_id)
        })
    }

    pub fn get(&self, key: &str) -> Option<Job> {
        self.active.lock().unwrap().get(key).cloned()
    }

    pub fn find(&self, id: &str) -> Option<Job> {
        let active = self.active.lock().unwrap();
        active.values().find(|j| j.id == id).cloned()
    }

    /// Whether a board is starting with a new program and its answer is still to come.
    pub fn is_restarting(&self) -> bool {
        let active = self.active.lock().unwrap();
        active
            .values()
            .any(|j| j.kind == JobKind::Load && j.step == "restarting")
    }

    /// Whether the server itself is writing a stored program into a device. If it ended now, it
    /// would leave half of it there. A maker's program on another computer goes on alone.
    pub fn is_writing_back(&self) -> bool {
        !self.writing_back().is_empty()
    }

    /// How far these are.
    pub fn writing_back(&self) -> Vec<(String, u32, String)> {
        let active = self.active.lock().unwrap();
        let mut list: Vec<_> = active
            .values()
            .filter(|j| {
                let has = |key: &str, value: serde_json::Value| j.result.get(key) == Some(&value);
                j.kind == JobKind::Restore
                    && has("writing", true.into())
                    && has("way", "protocol".into())
                    && has("phase", "writing".into())
            })
            .map(|j| (j.id.clone(), j.done, j.step.clone()))
            .collect();
        list.sort();
        list
    }

    pub fn change(&self, key: &str, f: impl FnOnce(&mut Job)) -> Option<Job> {
        let mut active = self.active.lock().unwrap();
        let job = active.get_mut(key)?;
        f(job);
        Some(job.clone())
    }

    /// Fails while an unfinished job has this key, and during an update.
    pub fn enter(&self, key: &str, job: Job) -> Result<(), Refused> {
        match self.active.lock().unwrap().entry(key.into()) {
            Entry::Occupied(there) => Err(Refused::Busy(Box::new(there.get().clone()))),
            Entry::Vacant(_) if self.ending.load(Ordering::SeqCst) => Err(Refused::Ending),
            Entry::Vacant(_) if self.is_closed() => Err(Refused::Updating),
            Entry::Vacant(place) => {
                place.insert(job);
                Ok(())
            }
        }
    }

    pub fn leave(&self, key: &str) -> Option<Job> {
        self.active.lock().unwrap().remove(key)
    }
}

/// A new job that has not begun.
pub fn queued(kind: JobKind, device_id: &str, reason: Reason, actor: &str) -> Job {
    Job {
        id: new_id(),
        kind,
        device_id: Some(device_id.into()),
        reason,
        actor: actor.into(),
        state: JobState::Queued,
        done: 0,
        total: 0,
        step: String::new(),
        error_kind: None,
        error_text: None,
        result: json!({}),
        created_at: now_ms(),
        finished_at: None,
    }
}

/// The newest jobs, with the progress of those that are running.
pub async fn list(app: &App, limit: u32) -> ApiResult<Vec<Job>> {
    let mut list = app.db.run(move |c| jobs(c, limit)).await?;
    let active = app.jobs.active.lock().unwrap();
    for job in &mut list {
        if let Some(now) = active.values().find(|a| a.id == job.id) {
            *job = now.clone();
        }
    }
    Ok(list)
}

/// Queues a backup, or returns the one that is already waiting or running.
pub async fn start_backup(
    app: &App,
    device_id: &str,
    reason: Reason,
    actor: &str,
    note: &str,
) -> ApiResult<Job> {
    let id = device_id.to_string();
    let d = app.db.run(move |c| device(c, &id)).await?;
    // Says at once when the device has no driver or address, or a driver without programs.
    // The complete backup of a CPU contains its program, too.
    let (driver, _) = app.program_endpoint(&d).await?;
    let gives = |c: &Capability| {
        matches!(c.function, Function::ProgramRead | Function::Image)
            && matches!(c.access, Access::Automatic | Access::Bridge)
    };
    let info = driver.info();
    if !info.capabilities.iter().any(gives) {
        return Err(ApiError::conflict("program_not_read"));
    }
    if info.is_held_back(Function::ProgramRead, d.program_options()) {
        return Err(ApiError::conflict("backup_held_back"));
    }
    let job = queued(JobKind::Backup, device_id, reason, actor);
    let (app, device_id, note) = (app.clone(), device_id.to_string(), note.to_string());
    // Runs on its own: a browser that goes away in the middle must not leave the device busy.
    let begun = tokio::spawn(async move {
        if let Err(refused) = app.jobs.enter(&device_id, job.clone()) {
            return refused.there();
        }
        let stored = job.clone();
        if let Err(e) = app.db.run(move |c| save_job(c, &stored)).await {
            app.jobs.leave(&device_id);
            return Err(e.into());
        }
        app.publish(Live::Job(job.clone()));
        tokio::spawn(async move {
            let _slot = app.jobs.slots.clone().acquire_owned().await;
            let result = backup(&app, &device_id, note).await;
            if let Err(e) = finish(&app, &device_id, result).await {
                tracing::error!(
                    "cannot store the result of a backup: {} {}",
                    e.code,
                    e.detail
                );
            }
        });
        Ok(job)
    });
    begun.await.map_err(ApiError::internal)?
}

pub enum Failure {
    Device(DriverError),
    Own(String),
}

impl From<DriverError> for Failure {
    fn from(e: DriverError) -> Self {
        Self::Device(e)
    }
}

impl From<crate::ApiError> for Failure {
    fn from(e: crate::ApiError) -> Self {
        Self::Own(format!("{} {}", e.code, e.detail).trim().to_string())
    }
}

impl From<otc_store::StoreError> for Failure {
    fn from(e: otc_store::StoreError) -> Self {
        crate::ApiError::from(e).into()
    }
}

/// `None` when the device offers no fingerprint.
pub async fn fingerprint(
    driver: &dyn otc_core::Driver,
    ep: &otc_core::Endpoint,
) -> DriverResult<Option<Fingerprint>> {
    match driver.fingerprint(ep).await {
        Ok(f) => Ok(Some(f)),
        Err(DriverError::Unsupported(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

async fn backup(app: &App, device_id: &str, note: String) -> Result<serde_json::Value, Failure> {
    let lock = app.monitor.lock(device_id);
    let _guard = lock.lock().await;
    let id = device_id.to_string();
    let d = app.db.run(move |c| device(c, &id)).await?;
    let (driver, mut ep) = app.program_endpoint(&d).await?;
    let started = app.jobs.change(device_id, |j| j.state = JobState::Running);
    let Some(job) = started else {
        return Err(Failure::Own("the job is gone".into()));
    };
    if job.reason != Reason::Manual {
        ep.options.insert(UNATTENDED.into(), "on".into());
    }
    app.publish(Live::Job(job.clone()));
    let read = read(app, &d, (&*driver, &ep), job.reason, &job.actor, note).await?;
    let id = device_id.to_string();
    app.db
        .run(move |c| note_success(c, &id, read.print.as_ref()))
        .await?;
    Ok(match read.version {
        Some(v) => json!({ "version": v.id, "number": v.number }),
        None => json!({ "unchanged": true }),
    })
}

pub struct Read {
    /// `None` when the program is the one that is stored already.
    pub version: Option<Version>,
    pub print: Option<Fingerprint>,
}

/// Reads the program of a device and stores it. Whoever calls this holds the lock of the
/// device.
pub async fn read(
    app: &App,
    d: &Device,
    (driver, ep): (&dyn Driver, &Endpoint),
    reason: Reason,
    actor: &str,
    note: String,
) -> Result<Read, Failure> {
    let actor = actor.to_owned();
    // Where a person has to allow the reading, the device is asked once. It makes the copy itself
    // in one piece, so a change around it does no harm: the next look notices it.
    let info = driver.info();
    let once = info
        .options
        .iter()
        .any(|o| o.permits == Some(Function::ProgramRead));
    if info.id == tools::DRIVER_ID {
        let (files, said) = tools::read(app, d, ep, &reporter(app, &d.id)).await?;
        // Some devices tell over the network that their program is another one, although
        // nobody can read it there. That decides when it is read the next time.
        let print = match app.endpoint(d).await {
            Ok((own, ep)) => fingerprint(&*own, &ep).await.ok().flatten(),
            Err(_) => None,
        };
        // What the program had to leave out is known now and never again.
        let note = [note, said].into_iter().filter(|t| !t.is_empty());
        let note = note.collect::<Vec<_>>().join(" · ");
        let by_text = tools::is_by_text(ep);
        let version = app
            .record_read(&d.id, files, reason, actor, note, by_text)
            .await?;
        return Ok(Read { version, print });
    }
    let mut before = fingerprint(driver, ep).await?;
    let mut attempt = 1;
    let capture: Capture = loop {
        let capture = driver.capture(ep, &reporter(app, &d.id)).await?;
        let after = fingerprint(driver, ep).await?;
        if after == before || once {
            break capture;
        }
        // Blocks from before and after an edit together would be a program that never existed.
        if attempt == ATTEMPTS {
            return Err(DriverError::Precondition(
                "the program keeps changing while it is being read".into(),
            )
            .into());
        }
        before = after;
        attempt += 1;
    };
    let version = app
        .record_capture(&d.id, capture, reason, actor, note)
        .await?;
    if let Some(print) = before.clone() {
        let id = d.id.clone();
        app.db
            .run(move |c| match last_version(c, &id, Stream::Device)? {
                Some(v) => set_version_print(c, &v.id, &print),
                None => Ok(()),
            })
            .await?;
    }
    Ok(Read {
        version,
        print: before,
    })
}

/// Shows the progress of the job with this key.
pub fn reporter(app: &App, key: &str) -> Progress {
    let (app, id) = (app.clone(), key.to_string());
    let sent = Mutex::new(None::<Instant>);
    Progress::new(move |done, total, step| {
        let job = app.jobs.change(&id, |j| {
            (j.done, j.total, j.step) = (done, total, step.to_string());
        });
        let mut sent = sent.lock().unwrap();
        let due = sent.is_none_or(|t| t.elapsed() > Duration::from_millis(200));
        if let Some(job) = job
            && (due || done == total)
        {
            *sent = Some(Instant::now());
            app.publish(Live::Job(job));
        }
    })
}

async fn finish(
    app: &App,
    device_id: &str,
    result: Result<serde_json::Value, Failure>,
) -> ApiResult<()> {
    let failed = match &result {
        Ok(_) => None,
        Err(Failure::Device(e)) => Some((e.kind(), e.to_string())),
        Err(Failure::Own(text)) => Some((ErrorKind::Io, text.clone())),
    };
    app.jobs.change(device_id, |j| {
        j.finished_at = Some(now_ms());
        j.step.clear();
        match (&result, &failed) {
            (Ok(value), _) => {
                j.state = JobState::Done;
                j.result = value.clone();
            }
            (_, failed) => {
                j.state = JobState::Failed;
                j.error_kind = failed.as_ref().map(|f| f.0);
                j.error_text = failed.as_ref().map(|f| f.1.clone());
            }
        }
    });
    let Some(job) = app.jobs.leave(device_id) else {
        return Ok(());
    };
    let (stored, id, failure) = (job.clone(), device_id.to_string(), failed.clone());
    let is_news = app
        .db
        .run(move |c| {
            // The device may have been deleted meanwhile, and its jobs with it.
            if device(c, &id).is_err() {
                return Ok(false);
            }
            save_job(c, &stored)?;
            match failure {
                Some((kind, text)) => note_failure(c, &id, kind, &text),
                None => Ok(false),
            }
        })
        .await?;
    app.publish(Live::Job(job));
    app.publish(Live::History(device_id.into()));
    if let Some((kind, _)) = failed.filter(|_| is_news) {
        app.event(
            Some(device_id.into()),
            "backup.failed",
            Severity::Warning,
            json!({ "error": kind }),
        )
        .await?;
    }
    Ok(())
}
