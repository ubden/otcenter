//! Backups that run in the background, one per device and a few at a time.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use otc_core::{Capture, DriverError, DriverResult, ErrorKind, Fingerprint, Progress, Severity};
use otc_store::{
    Job, JobKind, JobState, Reason, device, jobs, new_id, note_failure, note_success, now_ms,
    save_job,
};
use serde_json::json;
use tokio::sync::Semaphore;

use crate::{App, error::ApiResult, live::Live};

const PARALLEL: usize = 4;
/// How often a program that changes while it is being read is read again.
const ATTEMPTS: usize = 3;

pub struct Jobs {
    /// Unfinished jobs by device. The database learns only about the beginning and the end.
    active: Mutex<HashMap<String, Job>>,
    slots: Arc<Semaphore>,
}

impl Default for Jobs {
    fn default() -> Self {
        Self {
            active: Mutex::default(),
            slots: Arc::new(Semaphore::new(PARALLEL)),
        }
    }
}

impl Jobs {
    pub fn is_active(&self, device_id: &str) -> bool {
        self.active.lock().unwrap().contains_key(device_id)
    }

    fn change(&self, device_id: &str, f: impl FnOnce(&mut Job)) -> Option<Job> {
        let mut active = self.active.lock().unwrap();
        let job = active.get_mut(device_id)?;
        f(job);
        Some(job.clone())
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
    // Says at once when the device has no driver or address.
    app.endpoint(&d).await?;
    let job = {
        let mut active = app.jobs.active.lock().unwrap();
        if let Some(job) = active.get(device_id) {
            return Ok(job.clone());
        }
        let job = Job {
            id: new_id(),
            kind: JobKind::Backup,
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
        };
        active.insert(device_id.into(), job.clone());
        job
    };
    let stored = job.clone();
    if let Err(e) = app.db.run(move |c| save_job(c, &stored)).await {
        app.jobs.active.lock().unwrap().remove(device_id);
        return Err(e.into());
    }
    app.publish(Live::Job(job.clone()));
    let (app, device_id, note) = (app.clone(), device_id.to_string(), note.to_string());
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
}

enum Failure {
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
    let (driver, ep) = app.endpoint(&d).await?;
    let started = app.jobs.change(device_id, |j| j.state = JobState::Running);
    let Some(job) = started else {
        return Err(Failure::Own("the job is gone".into()));
    };
    app.publish(Live::Job(job.clone()));

    let mut before = fingerprint(&*driver, &ep).await?;
    let mut attempt = 1;
    let capture: Capture = loop {
        let capture = driver.capture(&ep, &reporter(app, device_id)).await?;
        let after = fingerprint(&*driver, &ep).await?;
        if after == before {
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
        .record_capture(device_id, capture, job.reason, job.actor, note)
        .await?;
    let id = device_id.to_string();
    app.db
        .run(move |c| note_success(c, &id, before.as_ref()))
        .await?;
    Ok(match version {
        Some(v) => json!({ "version": v.id, "number": v.number }),
        None => json!({ "unchanged": true }),
    })
}

fn reporter(app: &App, device_id: &str) -> Progress {
    let (app, id) = (app.clone(), device_id.to_string());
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
    let Some(job) = app.jobs.active.lock().unwrap().remove(device_id) else {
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
