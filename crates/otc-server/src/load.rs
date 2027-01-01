//! Loads a stored program into a board over the network: the one place where OTCenter changes
//! a device.
//!
//! The steps are those of chapter 3 of `docs/protokol/otc-dugumu.md`. [`look`](look::look)
//! says what fits and what does not. [`start`] asks for every gate, signs the job and lets the
//! board fetch the file; nothing has changed until then. Only [`restart`], the second word of
//! the same person, puts the new program to work. A load is done when the board says that it
//! runs the new program and has confirmed it, and in no other case.
//!
//! Before the restart is ordered the job notes it in the database, so that a server that ends
//! in the middle knows afterwards what it does not know.

mod depot;
mod end;
mod key;
mod library;
mod look;
mod program;
mod settings;
mod steps;
mod words;

use std::{collections::HashMap, sync::Mutex, time::Duration};

use axum::body::Bytes;
use axum::http::StatusCode;
use otc_core::{MaintenancePermit, PermitGates, Text};
use otc_drivers::mqtt::load::{Job as Contract, Loader, Order, Patience, Running, can_return};
use otc_store::{
    Device, Job, JobKind, JobState, Reason, StoreError, StoreResult, audit, device,
    next_load_number, now_ms, save_job,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::sync::oneshot;
use ts_rs::TS;

use crate::{
    App,
    error::{ApiError, ApiResult},
    jobs::queued,
    live::Live,
};
use depot::{Depot, Place};
use look::Case;
use program::LoadProgram;
use words::LoadEnd;

pub use depot::{Parcel, ROUTE as FILE_ROUTE};
pub use end::recover;
pub use key::{JobKey, LoadTrust, trust};
pub use library::library;
pub use look::{LoadLook, look, look_again, running, seen};
pub use program::FORMAT as PROGRAM;
pub use settings::{SETTINGS_FILE, settings};

/// How long the steps of a load may take.
#[derive(Debug, Clone, Copy)]
pub struct LoadPace {
    pub patience: Patience,
    /// For the board to begin the download.
    pub address: Duration,
    /// From the start to the order to restart.
    pub job: Duration,
}

impl Default for LoadPace {
    fn default() -> Self {
        Self {
            patience: Patience::default(),
            address: Duration::from_secs(5 * 60),
            job: Duration::from_secs(15 * 60),
        }
    }
}

/// What a person can say to a load that is under way.
enum Word {
    Restart,
    /// With the name of the person.
    Stop(String),
}

/// A load that still listens.
struct Listener {
    /// The board holds the program and waits for the restart.
    ready: bool,
    word: oneshot::Sender<Word>,
}

#[derive(Default)]
pub struct Loads {
    depot: Depot,
    pace: LoadPace,
    /// By the id of the job.
    listeners: Mutex<HashMap<String, Listener>>,
}

impl Loads {
    pub fn new(pace: LoadPace) -> Self {
        Self {
            pace,
            ..Self::default()
        }
    }

    /// The file behind a one-time address.
    pub fn take(&self, token: &str) -> Option<Parcel> {
        self.depot.take(token)
    }

    fn listen(&self, job: &str) -> oneshot::Receiver<Word> {
        let (word, said) = oneshot::channel();
        let listener = Listener { ready: false, word };
        self.listeners.lock().unwrap().insert(job.into(), listener);
        said
    }

    fn is_ready(&self, job: &str) {
        if let Some(l) = self.listeners.lock().unwrap().get_mut(job) {
            l.ready = true;
        }
    }

    /// Only one word counts: whoever comes after it is too late.
    fn say(&self, job: &str, word: Word) -> ApiResult<()> {
        let mut listeners = self.listeners.lock().unwrap();
        let listener = listeners
            .remove(job)
            .ok_or_else(|| ApiError::conflict("load_restarting"))?;
        if matches!(word, Word::Restart) && !listener.ready {
            listeners.insert(job.into(), listener);
            return Err(ApiError::conflict("load_not_ready"));
        }
        let gone = |_| ApiError::conflict("load_too_late");
        listener.word.send(word).map_err(gone)
    }
}

/// `result` of a job of the kind `load`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(default)]
pub struct LoadWork {
    /// The version that is loaded, and its number.
    pub version: String,
    pub number: u32,
    /// Project and version as the program names itself.
    pub program: String,
    /// Number of the version that the board ran before.
    pub before: Option<u32>,
    /// The board goes back to its old program by itself when the new one does not hold.
    pub can_return: bool,
    /// The restart has to be ordered before; milliseconds.
    pub until: i64,
    /// The restart was ordered. From here on the load cannot be stopped.
    pub restarted: bool,
    /// What the board runs in the end; `null` while the load goes on.
    pub end: Option<LoadEnd>,
    /// Why the load is not done, and what to do now.
    pub code: Option<String>,
    pub text: Option<Text>,
}

impl LoadWork {
    fn of(job: &Job) -> Self {
        serde_json::from_value(job.result.clone()).unwrap_or_default()
    }

    fn change(job: &mut Job, f: impl FnOnce(&mut Self)) {
        let mut work = Self::of(job);
        f(&mut work);
        job.result = json!(work);
    }
}

/// The order to load a version. What is missing counts as "no".
#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct LoadInput {
    /// Id of the version.
    pub version: String,
    /// Name of the device as typed by the person.
    #[serde(default)]
    pub device_name: String,
    /// The person has made sure that nobody gets hurt while the board restarts.
    #[serde(default)]
    pub safety: bool,
    /// The person knows that this board cannot go back to its old program.
    #[serde(default)]
    pub no_return: bool,
}

/// Place of the load of a device among the active jobs, where backups have its bare id.
fn key_of(device_id: &str) -> String {
    format!("load:{device_id}")
}

/// Fails while a program is written into this device. Its record has to stay as it is until
/// the end of the load is written down. To be asked in the same database work that changes
/// the record: [`prepare`] looks at it once more after the device is taken.
pub fn idle(app: &App, device_id: &str) -> StoreResult<()> {
    match app.jobs.is_active(&key_of(device_id)) {
        true => Err(StoreError::Conflict("load_busy")),
        false if crate::writeback::is_running(app, device_id) => {
            Err(StoreError::Conflict("restore_busy"))
        }
        false => Ok(()),
    }
}

/// A load that has passed every gate. Only [`approve`] makes one.
struct Approved {
    permit: MaintenancePermit,
    loader: Loader,
    device: Device,
    board: Running,
    program: LoadProgram,
    file: Bytes,
    server: String,
    no_return: bool,
}

fn approve(app: &App, case: Case, input: &LoadInput, job: &Job) -> ApiResult<Approved> {
    let typed = input.device_name.trim() == case.device.name;
    if !typed {
        return Err(ApiError::invalid("load_name_mismatch"));
    }
    if !input.safety {
        return Err(ApiError::invalid("load_safety_needed"));
    }
    if let Some(doubt) = case.doubts.into_iter().next() {
        return Err(doubt);
    }
    let (Some((program, file)), Some(board), Some(server)) =
        (case.program, case.board, case.server)
    else {
        return Err(ApiError::internal("a load without doubts is incomplete"));
    };
    if !can_return(&board.chip) && !input.no_return {
        return Err(ApiError::conflict("load_no_return"));
    }
    let recorded = case.recorded.as_deref().unwrap_or_default();
    let permit = MaintenancePermit::issue(PermitGates {
        job_id: job.id.clone(),
        device_id: case.device.id.clone(),
        typed_name_matches: typed,
        safety_acknowledged: input.safety,
        current_state_saved: case.saved,
        identity_matches: recorded.eq_ignore_ascii_case(&board.mac),
        no_safety_program: !app.library.is_failsafe(&case.device.model_id),
    })?;
    Ok(Approved {
        loader: Loader::new(&case.endpoint, &permit)?.with_patience(app.loads.pace.patience),
        permit,
        device: case.device,
        board,
        program,
        file,
        server,
        no_return: input.no_return,
    })
}

/// Checks everything once more, signs the job and lets the board fetch the program. The load
/// then waits for [`restart`].
pub async fn start(app: &App, device_id: &str, input: LoadInput, actor: &str) -> ApiResult<Job> {
    let case = look::examine(app, device_id, &input.version).await?;
    let mut job = queued(JobKind::Load, &case.device.id, Reason::Manual, actor);
    let (number, before) = (case.version.number, case.running.as_ref());
    let mut work = LoadWork {
        version: case.version.id.clone(),
        number,
        before: before.and_then(|r| r.number),
        ..LoadWork::default()
    };
    let approved = approve(app, case, &input, &job)?;
    let p = &approved.program;
    work.program = format!("{} {}", p.project, p.version).trim().into();
    work.can_return = can_return(&approved.board.chip);
    work.until = now_ms() + app.loads.pace.job.as_millis() as i64;
    job.state = JobState::Running;
    (job.total, job.step) = (bytes_of(p.size), "fetching".into());
    job.result = json!(work);

    // On its own, because a browser that goes away takes its request with it: the device
    // would stay taken by a load that nobody does.
    let app = app.clone();
    let begun = tokio::spawn(async move {
        let key = key_of(&approved.device.id);
        let entered = app.jobs.enter(&key, job.clone());
        entered.map_err(|e| e.or("load_busy"))?;
        match prepare(&app, &job, &approved).await {
            Ok((order, place)) => {
                let said = app.loads.listen(&job.id);
                app.publish(Live::Job(job.clone()));
                tokio::spawn(steps::run(app, key, approved, order, place, said));
                Ok(job)
            }
            Err(e) => {
                app.jobs.leave(&key);
                Err(e)
            }
        }
    });
    begun.await.map_err(ApiError::internal)?
}

fn bytes_of(size: u64) -> u32 {
    u32::try_from(size).unwrap_or(u32::MAX)
}

/// Puts the file on offer, signs the job for this one board and writes down who wants what.
async fn prepare(app: &App, job: &Job, a: &Approved) -> ApiResult<(Order, Place)> {
    let key = JobKey::of(app).await?;
    let seen = a.device.clone();
    let n = app.db.run(move |c| {
        if device(c, &seen.id)? != seen {
            return Err(StoreError::Conflict("load_device_changed"));
        }
        next_load_number(c, &seen.id)
    });
    let n = n.await?;
    let place = app
        .loads
        .depot
        .offer(a.file.clone(), app.loads.pace.address)?;
    let (p, work) = (&a.program, LoadWork::of(job));
    let order = key.sign(Contract {
        device: a.loader.board().into(),
        mac: a.board.mac.clone(),
        chip: p.chip.clone(),
        project: p.project.clone(),
        version: p.version.clone(),
        elf: p.elf.clone(),
        size: p.size,
        sha256: p.sha256.clone(),
        url: format!("{}{}", a.server, place.path),
        until: (work.until / 1000).try_into().unwrap_or(0),
        n,
    });
    let invalid = |e: otc_core::DriverError| {
        ApiError::new(StatusCode::CONFLICT, "load_invalid", e.to_string())
    };
    let order = order.map_err(invalid)?;

    let (stored, name) = (job.clone(), a.device.name.clone());
    let detail = json!({
        "version": work.number, "program": work.program, "from": work.before,
        "sha256": p.sha256, "chip": a.board.chip, "mac": a.board.mac,
        "no_return": a.no_return, "job": job.id,
    });
    app.db
        .run(move |c| {
            let tx = c.transaction()?;
            save_job(&tx, &stored)?;
            audit(&tx, &stored.actor, "load.start", &name, detail)?;
            tx.commit()?;
            Ok(())
        })
        .await?;
    Ok((order, place))
}

/// The unfinished load of this device, if it is the one that is meant.
fn active(app: &App, device_id: &str, job_id: &str) -> ApiResult<Job> {
    let job = app.jobs.get(&key_of(device_id));
    job.filter(|j| j.id == job_id)
        .ok_or_else(|| ApiError::not_found("job"))
}

/// The second word of the person who started the load. Whoever has made the machine safe
/// also has to be the one who lets the board restart.
pub fn restart(app: &App, device_id: &str, job_id: &str, actor: &str) -> ApiResult<()> {
    if active(app, device_id, job_id)?.actor != actor {
        return Err(ApiError::conflict("load_not_yours"));
    }
    app.loads.say(job_id, Word::Restart)
}

/// Ends a load before the restart. Everybody who may load may also stop.
pub fn stop(app: &App, device_id: &str, job_id: &str, actor: &str) -> ApiResult<()> {
    active(app, device_id, job_id)?;
    app.loads.say(job_id, Word::Stop(actor.into()))
}
