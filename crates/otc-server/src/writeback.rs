//! Writes a stored program back into its device.
//!
//! The order never changes: a person confirms the name of the device and that the machine is
//! safe; what the device holds now is read and stored; the device is written; it is read once
//! more and compared. When the present program cannot be read, nothing is written, unless the
//! person says that there is nothing to save, as in a new controller.
//!
//! How a device is written depends on the way to its program: over its own protocol where a
//! [`Writer`] exists, or with the maker's program on an engineering computer
//! ([`crate::tools`]). Everything else is told as "no way".

use otc_core::{
    Artifact, Capture, Condition, Credentials, Driver, DriverError, Endpoint, Fingerprint,
    Identity, MaintenancePermit, PermitGates, Proof, Severity, Text, Writer,
    bridge::{Purpose, Stored},
};
use otc_drivers::{
    ftp::{self, SchneiderWriter},
    node_red::{self, writer::NodeRedWriter},
    siemens_web::{self, SiemensWebWriter},
};
use otc_store::{
    Device, Job, JobKind, JobState, Reason, StoreError, Stream, Version, VersionFile, audit,
    check_soon, device, interrupted_jobs, last_version, note_success, now_ms, save_job,
    says_the_same, set_version_print, status, version, version_files, version_print,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::time::sleep;
use ts_rs::TS;

use crate::{
    App,
    error::{ApiError, ApiResult},
    jobs::{self, Failure, Read, queued, reporter},
    live::Live,
    tools,
};

/// How often a device is asked again that was just written.
const LOOKS: u32 = 5;

/// How a program gets into the device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum WriteBackWay {
    /// The maker's program on an engineering computer loads it.
    Program,
    /// OTCenter speaks to the device itself.
    Protocol,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct WriteBackDoubt {
    pub code: String,
    pub detail: String,
}

/// What would be written, and every reason against it.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct WriteBackLook {
    pub number: u32,
    pub way: Option<WriteBackWay>,
    /// The program on the engineering computer, and the name of that computer.
    pub program: String,
    pub computer: String,
    /// What a person has to know before agreeing.
    pub warnings: Vec<Text>,
    /// Nothing is written while there is one of these.
    pub doubts: Vec<WriteBackDoubt>,
    /// Nobody can tell whether the version comes from this very model; a person has to.
    pub ask_same_device: bool,
}

/// Without `Debug`, because of the password.
#[derive(Clone, Deserialize, TS)]
#[ts(export)]
pub struct WriteBackInput {
    /// The name of the device, typed by the person.
    pub device_name: String,
    /// The machine stands and nobody is in danger.
    pub safety: bool,
    /// The version belongs to this model, although nothing proves it.
    #[serde(default)]
    pub same_device: bool,
    /// The device is new or empty, so its present state need not be saved.
    #[serde(default)]
    pub nothing_to_save: bool,
    #[serde(default)]
    pub note: String,
    /// An account that may write, for this restore only. The stored one often may only read,
    /// and that is how it should be. Empty for the stored one; neither is kept.
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum WriteBackEnd {
    Done,
    /// It failed before anything was written.
    Unchanged,
    /// It failed while it was writing, so nobody knows what the device holds.
    Unknown,
}

/// What reading the device again has shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum WriteBackCheck {
    /// Every file is the same, or its readable content.
    Same,
    Different,
    /// The files differ, as the maker's program writes them anew each time, and nobody can
    /// read what is in them.
    Unclear,
    /// The device could not be read again.
    Unread,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum WriteBackPhase {
    /// What the device holds now is read and stored.
    #[default]
    Saving,
    Writing,
    /// The device is read once more and compared.
    Checking,
}

/// `result` of a job of the kind `restore`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WriteBackWork {
    pub version: String,
    pub number: u32,
    #[serde(default)]
    pub way: Option<WriteBackWay>,
    /// The version with the state before.
    pub before: Option<u32>,
    #[serde(default)]
    pub phase: WriteBackPhase,
    /// From here on the device may have changed.
    pub writing: bool,
    pub end: Option<WriteBackEnd>,
    pub check: Option<WriteBackCheck>,
    /// What is left to a person now, such as starting the controller again.
    #[serde(default)]
    pub after: Option<Text>,
    /// The last line of the maker's program, such as the mode in which it left the CPU.
    #[serde(default)]
    pub said: String,
}

impl WriteBackWork {
    fn of(job: &Job) -> Self {
        serde_json::from_value(job.result.clone()).unwrap_or_default()
    }
}

/// The device, the version and the way between them.
struct Case {
    device: Device,
    version: Version,
    files: Vec<VersionFile>,
    /// By what the device said last, the version comes from the same model.
    is_same: Option<bool>,
    look: WriteBackLook,
}

fn writer(driver: &str, saved: &str) -> Option<Box<dyn Writer>> {
    match driver {
        node_red::DRIVER_ID => Some(Box::new(NodeRedWriter::new(saved))),
        siemens_web::DRIVER_ID => Some(Box::new(SiemensWebWriter)),
        ftp::SCHNEIDER_ID => Some(Box::new(SchneiderWriter)),
        _ => None,
    }
}

/// Whether the version was read from the same kind of device. `None` when nobody knows.
fn is_same_model(now: Option<&Identity>, then: Option<&Identity>) -> Option<bool> {
    let (now, then) = (now?, then?);
    let same = |a: &Option<String>, b: &Option<String>| {
        let plain = |t: &Option<String>| {
            let t: String = t.as_deref()?.split_whitespace().collect();
            (!t.is_empty()).then(|| t.to_lowercase())
        };
        Some(plain(a)? == plain(b)?)
    };
    same(&now.order_code, &then.order_code).or_else(|| same(&now.model, &then.model))
}

async fn examine(app: &App, version_id: &str) -> ApiResult<Case> {
    let id = version_id.to_owned();
    let (v, files, d, state) = app
        .db
        .run(move |c| {
            let v = version(c, &id)?;
            let d = device(c, &v.device_id)?;
            let state = status(c, &d.id)?;
            Ok((version_files(c, &id)?, v, d, state))
        })
        .await
        .map(|(files, v, d, state)| (v, files, d, state))?;
    let mut doubts = vec![];
    let mut doubt = |code: &str, detail: String| {
        doubts.push(WriteBackDoubt {
            code: code.into(),
            detail,
        })
    };
    let mut look = WriteBackLook {
        number: v.number,
        way: None,
        program: String::new(),
        computer: String::new(),
        warnings: vec![],
        doubts: vec![],
        ask_same_device: false,
    };
    let driver = d.program_driver().unwrap_or_default().to_owned();
    if driver == tools::DRIVER_ID {
        let (_, ep) = app.program_endpoint(&d).await?;
        match tools::way(app, &ep, Purpose::Write).await {
            Ok(way) => {
                look.way = Some(WriteBackWay::Program);
                if !app.tools.is_there(&way.bridge.id) {
                    doubt("restore_computer_away", way.bridge.name.clone());
                }
                (look.program, look.computer) = (way.tool, way.bridge.name);
            }
            Err(DriverError::Unsupported(_)) => doubt("restore_no_way", String::new()),
            Err(e) => doubt("restore_no_program", e.to_string()),
        }
        if !v.missing.is_empty() {
            doubt("restore_partial", String::new());
        }
    } else if let Some(w) = writer(&driver, "") {
        look.way = Some(WriteBackWay::Protocol);
        look.warnings = w.warnings();
        // A file that lay in a project folder is not what this protocol takes.
        let has_it = files.iter().any(|f| f.path == w.takes());
        if v.stream != Stream::Device || !has_it {
            doubt("restore_partial", String::new());
        }
        if state
            .as_ref()
            .is_none_or(|s| s.condition == Condition::Offline)
        {
            doubt("restore_offline", String::new());
        }
    } else {
        doubt("restore_no_way", String::new());
    }
    if app.library.is_failsafe(&d.model_id) {
        doubt("restore_failsafe", String::new());
    }
    let now = state.as_ref().and_then(|s| s.identity.as_ref());
    let is_same = is_same_model(now, v.identity.as_ref());
    match is_same {
        Some(true) => {}
        Some(false) => doubt("restore_other_model", String::new()),
        None => look.ask_same_device = true,
    }
    if app.jobs.is_active(&d.id) {
        doubt("restore_busy", String::new());
    }
    look.doubts = doubts;
    Ok(Case {
        device: d,
        version: v,
        files,
        is_same,
        look,
    })
}

pub async fn look(app: &App, version_id: &str) -> ApiResult<WriteBackLook> {
    Ok(examine(app, version_id).await?.look)
}

/// Whether a stored program is being written into this device.
pub fn is_running(app: &App, device_id: &str) -> bool {
    let job = app.jobs.get(device_id);
    job.is_some_and(|j| j.kind == JobKind::Restore)
}

/// Checks everything once more and begins. The job ends with a [`WriteBackWork`].
pub async fn start(
    app: &App,
    version_id: &str,
    input: WriteBackInput,
    actor: &str,
) -> ApiResult<Job> {
    let case = examine(app, version_id).await?;
    if input.device_name.trim() != case.device.name {
        return Err(ApiError::invalid("restore_name_mismatch"));
    }
    if !input.safety {
        return Err(ApiError::invalid("restore_safety_needed"));
    }
    if case.look.ask_same_device && !input.same_device {
        return Err(ApiError::invalid("restore_model_needed"));
    }
    if let Some(d) = case.look.doubts.first() {
        return Err(ApiError::new(
            axum::http::StatusCode::CONFLICT,
            &d.code,
            d.detail.clone(),
        ));
    }
    let mut job = queued(JobKind::Restore, &case.device.id, Reason::Manual, actor);
    job.state = JobState::Running;
    job.result = json!(WriteBackWork {
        version: case.version.id.clone(),
        number: case.version.number,
        way: case.look.way,
        ..WriteBackWork::default()
    });
    let app = app.clone();
    // On its own: a browser that goes away must not leave the device busy.
    let begun = tokio::spawn(async move {
        let key = case.device.id.clone();
        let entered = app.jobs.enter(&key, job.clone());
        entered.map_err(|e| e.or("restore_busy"))?;
        let (stored, name) = (job.clone(), case.device.name.clone());
        let detail = json!({
            "version": case.version.number, "way": case.look.way, "program": case.look.program,
            "computer": case.look.computer, "nothing_to_save": input.nothing_to_save,
            "note": input.note.chars().take(300).collect::<String>(), "job": job.id,
        });
        let noted = app.db.run(move |c| {
            let tx = c.transaction()?;
            save_job(&tx, &stored)?;
            audit(&tx, &stored.actor, "program.restore", &name, detail)?;
            tx.commit()?;
            Ok(())
        });
        if let Err(e) = noted.await {
            app.jobs.leave(&key);
            return Err(e.into());
        }
        app.publish(Live::Job(job.clone()));
        tokio::spawn(async move {
            let result = carry_out(&app, &case, &input).await;
            if let Err(e) = finish(&app, &case, result).await {
                tracing::error!("cannot store the end of a restore: {} {}", e.code, e.detail);
            }
        });
        Ok(job)
    });
    begun.await.map_err(ApiError::internal)?
}

/// Changes the note about the running restore, here and in the database: a server that ends
/// in the middle has to know afterwards what it does not know.
///
/// It is stored first. What cannot be stored has not begun, and nothing is written then.
async fn note(app: &App, case: &Case, f: impl FnOnce(&mut WriteBackWork)) -> ApiResult<()> {
    let key = &case.device.id;
    let job = app.jobs.get(key);
    let mut job = job.ok_or_else(|| ApiError::internal("the job is gone"))?;
    let mut work = WriteBackWork::of(&job);
    f(&mut work);
    let result = json!(work);
    job.result = result.clone();
    app.db.run(move |c| save_job(c, &job)).await?;
    show(app, key, result);
    Ok(())
}

/// The same once the device was written. What it holds is known then, and a full disk must not
/// make a doubt of it.
async fn note_anyway(app: &App, case: &Case, f: impl Fn(&mut WriteBackWork)) {
    let Err(e) = note(app, case, &f).await else {
        return;
    };
    tracing::error!("cannot store how far a restore is: {} {}", e.code, e.detail);
    if let Some(job) = app.jobs.get(&case.device.id) {
        let mut work = WriteBackWork::of(&job);
        f(&mut work);
        show(app, &case.device.id, json!(work));
    }
}

fn show(app: &App, key: &str, result: serde_json::Value) {
    if let Some(job) = app.jobs.change(key, |j| j.result = result) {
        app.publish(Live::Job(job));
    }
}

async fn carry_out(
    app: &App,
    case: &Case,
    input: &WriteBackInput,
) -> Result<WriteBackCheck, Failure> {
    let id = &case.device.id;
    let lock = app.monitor.lock(id);
    let _guard = lock.lock().await;
    let actor = app.jobs.get(id).map(|j| j.actor).unwrap_or_default();
    let progress = reporter(app, id);

    let (driver, ep) = app.program_endpoint(&case.device).await?;
    let own = with_account(&ep, input);
    // There is nothing to save, such as after a restore that was cut off.
    let is_waiting = match case.look.way {
        Some(WriteBackWay::Protocol) => match writer(&driver.info().id, "") {
            Some(w) => w.is_waiting(&own).await?,
            None => false,
        },
        _ => false,
    };

    let mut saved = None;
    // Only a new controller has nothing to save. What speaks a protocol of its own tells
    // what it holds, and the writer wants to know that.
    let is_new = input.nothing_to_save && case.look.way == Some(WriteBackWay::Program);
    if !is_new && !is_waiting {
        let way = (&*driver, &ep);
        let why = Reason::BeforeRestore;
        // A program that cannot be read now could never come back.
        let read = jobs::read(app, &case.device, way, why, &actor, String::new()).await?;
        let device = id.clone();
        let print = read.print.clone();
        let last = app.db.run(move |c| {
            note_success(c, &device, print.as_ref())?;
            let last = last_version(c, &device, Stream::Device)?;
            Ok(last.map(|v| v.number))
        });
        let last = last.await?;
        note(app, case, |w| w.before = last).await?;
        saved = read.print;
    }

    note(app, case, |w| w.phase = WriteBackPhase::Writing).await?;
    match case.look.way {
        Some(WriteBackWay::Program) => {
            let files = case
                .files
                .iter()
                .map(|f| Stored {
                    path: f.path.clone(),
                    sha256: f.sha256.clone(),
                    size: f.size,
                })
                .collect();
            note(app, case, |w| w.writing = true).await?;
            let said = tools::write(app, &case.device, &ep, files, &progress).await?;
            note_anyway(app, case, |w| w.said = said.clone()).await;
        }
        Some(WriteBackWay::Protocol) => {
            let print = saved.map(|p| p.value).unwrap_or_default();
            let writer = writer(&driver.info().id, &print)
                .ok_or_else(|| ApiError::conflict("restore_no_way"))?;
            let job = app.jobs.get(id).map(|j| j.id).unwrap_or_default();
            let now = driver.identify(&ep).await?;
            let is_same = is_same_model(Some(&now), case.version.identity.as_ref());
            // Without its program it does not even tell its type.
            let is_same = is_same.or(case.is_same);
            let permit = MaintenancePermit::issue(PermitGates {
                job_id: job,
                device_id: id.clone(),
                typed_name_matches: input.device_name.trim() == case.device.name,
                safety_acknowledged: input.safety,
                // Reading it would have ended this otherwise.
                current_state_saved: true,
                identity_matches: is_same.unwrap_or(input.same_device),
                no_safety_program: !app.library.is_failsafe(&case.device.model_id),
            })?;
            let capture = capture_of(app, case).await?;
            note(app, case, |w| w.writing = true).await?;
            writer.restore(&own, &capture, &permit, &progress).await?;
            note_anyway(app, case, |w| w.after = writer.afterwards()).await;
        }
        None => return Err(ApiError::conflict("restore_no_way").into()),
    }

    note_anyway(app, case, |w| w.phase = WriteBackPhase::Checking).await;
    Ok(check(app, case, &actor, &input.note).await)
}

/// The connection with the account of this restore, if there is one.
fn with_account(ep: &Endpoint, input: &WriteBackInput) -> Endpoint {
    let mut own = ep.clone();
    if !input.username.trim().is_empty() {
        own.credentials = Some(Credentials {
            username: input.username.trim().into(),
            password: input.password.clone(),
        });
    }
    own
}

/// The version as a driver once read it.
async fn capture_of(app: &App, case: &Case) -> ApiResult<Capture> {
    let blobs = app.archive().await?.blobs;
    let files = case.files.clone();
    let artifacts = tokio::task::spawn_blocking(move || {
        files
            .into_iter()
            .map(|f| {
                Ok(Artifact {
                    bytes: blobs.get(&f.sha256)?,
                    class: f.class,
                    path: f.path,
                })
            })
            .collect::<Result<Vec<_>, StoreError>>()
    });
    let mut included: Vec<_> = case.files.iter().map(|f| f.class).collect();
    included.dedup();
    Ok(Capture {
        included,
        identity: case.version.identity.clone().unwrap_or_default(),
        artifacts: artifacts.await.map_err(|_| StoreError::Task)??,
        missing: case.version.missing.clone(),
        restorable: case.version.restorable,
    })
}

/// Reads the device again and compares it with what was to be written.
async fn check(app: &App, case: &Case, actor: &str, note: &str) -> WriteBackCheck {
    let Ok((driver, ep)) = app.program_endpoint(&case.device).await else {
        return WriteBackCheck::Unread;
    };
    let way = (&*driver, &ep);
    let note: String = note.chars().take(500).collect();
    if case.look.way == Some(WriteBackWay::Protocol)
        && writer(&driver.info().id, "").is_some_and(|w| w.proof() == Proof::Checksum)
    {
        let judged = check_sums(app, case, way, actor, note).await;
        return judged.unwrap_or(WriteBackCheck::Unread);
    }
    let read = jobs::read(app, &case.device, way, Reason::Restore, actor, note).await;
    let Ok(Read { print, .. }) = read else {
        return WriteBackCheck::Unread;
    };
    let id = case.device.id.clone();
    let now = app.db.run(move |c| {
        note_success(c, &id, print.as_ref())?;
        match last_version(c, &id, Stream::Device)? {
            Some(v) => version_files(c, &v.id),
            None => Ok(vec![]),
        }
    });
    match now.await {
        Ok(now) => match case.look.way {
            // Only these files were written; the others tell about the device.
            Some(WriteBackWay::Protocol) => {
                let writer = writer(&driver.info().id, "");
                let part = |all: &[VersionFile]| {
                    let is_part = |f: &&VersionFile| {
                        let writer = writer.as_ref();
                        writer.is_some_and(|w| w.proves(&f.path))
                    };
                    all.iter().filter(is_part).cloned().collect::<Vec<_>>()
                };
                compare(&part(&case.files), &part(&now))
            }
            _ => compare(&case.files, &now),
        },
        Err(_) => WriteBackCheck::Unread,
    }
}

/// Compares what the device tells about its program with what it told on the day of the backup.
/// Reading it as a whole once more would prove nothing, because the file is another one each
/// time, and it would keep the machine standing.
async fn check_sums(
    app: &App,
    case: &Case,
    (driver, ep): (&dyn Driver, &Endpoint),
    actor: &str,
    note: String,
) -> ApiResult<WriteBackCheck> {
    let mut now = jobs::fingerprint(driver, ep).await;
    for _ in 0..LOOKS {
        // Shortly after its restart a device may still be busy.
        if !now.as_ref().is_err_and(DriverError::is_transient) {
            break;
        }
        sleep(ep.timeout).await;
        now = jobs::fingerprint(driver, ep).await;
    }
    let of_version = case.version.id.clone();
    let then = app.db.run(move |c| version_print(c, &of_version)).await?;
    let check = judge(then.as_ref(), &now);
    let id = case.device.id.clone();
    if check == WriteBackCheck::Different {
        app.db.run(move |c| check_soon(c, &id)).await?;
        return Ok(check);
    }
    // The device has taken this very file.
    let capture = capture_of(app, case).await?;
    app.record_capture(&id, capture, Reason::Restore, actor.into(), note)
        .await?;
    let now = now.ok().flatten();
    app.db
        .run(move |c| {
            // From now on another program is one that somebody else has loaded.
            note_success(c, &id, now.as_ref())?;
            if let (Some(print), Some(v)) = (&now, last_version(c, &id, Stream::Device)?) {
                set_version_print(c, &v.id, print)?;
            }
            Ok(())
        })
        .await?;
    Ok(check)
}

fn judge(
    then: Option<&Fingerprint>,
    now: &Result<Option<Fingerprint>, DriverError>,
) -> WriteBackCheck {
    match (then, now) {
        (_, Err(_)) => WriteBackCheck::Unread,
        (Some(then), Ok(Some(now))) if then.method == now.method => match then.value == now.value {
            true => WriteBackCheck::Same,
            false => WriteBackCheck::Different,
        },
        _ => WriteBackCheck::Unclear,
    }
}

fn compare(wanted: &[VersionFile], now: &[VersionFile]) -> WriteBackCheck {
    let bytes = |list: &[VersionFile]| {
        let mut all: Vec<_> = list
            .iter()
            .map(|f| (f.path.clone(), f.sha256.clone()))
            .collect();
        all.sort();
        all
    };
    if bytes(wanted) == bytes(now) {
        return WriteBackCheck::Same;
    }
    if says_the_same(wanted, now) {
        return WriteBackCheck::Same;
    }
    // A project from a folder need not have the names that the maker's program gives.
    let is_read_twice = |f: &VersionFile| {
        let same = |n: &&VersionFile| n.path == f.path && n.text_hash.is_some();
        f.text_hash.is_some() && now.iter().find(same).is_some()
    };
    match wanted.iter().any(is_read_twice) {
        true => WriteBackCheck::Different,
        false => WriteBackCheck::Unclear,
    }
}

async fn finish(app: &App, case: &Case, result: Result<WriteBackCheck, Failure>) -> ApiResult<()> {
    let id = &case.device.id;
    let failed = match &result {
        Ok(_) => None,
        Err(Failure::Device(e)) => Some((Some(e.kind()), e.to_string())),
        Err(Failure::Own(text)) => Some((None, text.clone())),
    };
    let Some(mut job) = app.jobs.get(id) else {
        return Ok(());
    };
    let mut work = WriteBackWork::of(&job);
    work.check = result.as_ref().ok().copied();
    // Whoever writes says one of these only while nothing has been written yet.
    let nothing_written = matches!(
        &result,
        Err(Failure::Device(
            DriverError::Precondition(_)
                | DriverError::Blocked(_)
                | DriverError::Unsupported(_)
                | DriverError::Protected(_)
                | DriverError::Unreachable(_)
                | DriverError::Auth
        ))
    );
    work.end = Some(match &result {
        Ok(_) => WriteBackEnd::Done,
        Err(_) if work.writing && !nothing_written => WriteBackEnd::Unknown,
        Err(_) => WriteBackEnd::Unchanged,
    });
    if let Some((kind, text)) = failed {
        (job.error_kind, job.error_text) = (kind, Some(text));
    }
    let closed = close(app, job, work).await;
    // Whatever became of the record, the device is free again.
    app.jobs.leave(id);
    app.publish(Live::History(id.clone()));
    app.monitor.soon(id);
    closed
}

/// Stores and tells the end.
async fn close(app: &App, mut job: Job, work: WriteBackWork) -> ApiResult<()> {
    let end = work.end.unwrap_or(WriteBackEnd::Unknown);
    job.finished_at.get_or_insert_with(now_ms);
    job.step.clear();
    job.state = match end {
        WriteBackEnd::Done => JobState::Done,
        _ => JobState::Failed,
    };
    job.result = json!(work);
    let data = json!({
        "version": work.version, "number": work.number, "from": work.before, "check": work.check,
        "error": job.error_kind,
    });
    let stored = job.clone();
    let detail = json!({
        "version": work.number, "from": work.before, "check": work.check, "end": end,
        "error": job.error_text, "job": job.id, "said": work.said,
    });
    let stored = app
        .db
        .run(move |c| {
            let id = stored.device_id.clone().unwrap_or_default();
            // The device may have been deleted meanwhile, and its jobs with it.
            let Ok(d) = device(c, &id) else {
                return Ok(());
            };
            let tx = c.transaction()?;
            save_job(&tx, &stored)?;
            let action = match end {
                WriteBackEnd::Done => "program.restored",
                _ => "program.restore_failed",
            };
            audit(&tx, &stored.actor, action, &d.name, detail)?;
            if end == WriteBackEnd::Unknown {
                check_soon(&tx, &id)?;
            }
            tx.commit()?;
            Ok(())
        })
        .await;
    let (kind, severity) = match (end, work.check) {
        (WriteBackEnd::Done, Some(WriteBackCheck::Different)) => {
            ("program.restored_other", Severity::Warning)
        }
        (WriteBackEnd::Done, Some(WriteBackCheck::Same)) => ("program.restored", Severity::Info),
        // Written without an error, but nobody could compare.
        (WriteBackEnd::Done, _) => ("program.restored_open", Severity::Warning),
        (WriteBackEnd::Unchanged, _) => ("program.restore_failed", Severity::Warning),
        (WriteBackEnd::Unknown, _) => ("program.restore_unknown", Severity::Fault),
    };
    let device_id = job.device_id.clone();
    // Whoever looks at it learns the end even if it could not be stored.
    app.publish(Live::Job(job));
    stored?;
    app.event(device_id, kind, severity, data).await
}

/// Closes the restores that ended with an earlier server.
pub async fn recover(app: &App) -> ApiResult<()> {
    let left = app
        .db
        .run(|c| interrupted_jobs(c, &[JobKind::Restore]))
        .await?;
    for job in left {
        let mut work = WriteBackWork::of(&job);
        if work.end.is_some() {
            continue;
        }
        work.end = Some(match (work.writing, work.phase) {
            // It was written to its end; only nobody has compared it any more.
            (true, WriteBackPhase::Checking) => {
                work.check = Some(WriteBackCheck::Unread);
                WriteBackEnd::Done
            }
            (true, _) => WriteBackEnd::Unknown,
            (false, _) => WriteBackEnd::Unchanged,
        });
        if let Err(e) = close(app, job, work).await {
            tracing::error!("cannot close a restore: {} {}", e.code, e.detail);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use otc_core::ArtifactClass;

    fn file(path: &str, sha: &str, text: Option<&str>) -> VersionFile {
        VersionFile {
            path: path.into(),
            class: ArtifactClass::EditableSource,
            format: "x".into(),
            size: 1,
            sha256: sha.into(),
            text_hash: text.map(Into::into),
            protected: false,
        }
    }

    #[test]
    fn a_file_that_is_written_anew_is_judged_by_its_text() {
        let wanted = [file("a.ACD", "1", None), file("a.L5X", "2", Some("t"))];
        assert_eq!(compare(&wanted, &wanted), WriteBackCheck::Same);
        let again = [file("a.ACD", "9", None), file("a.L5X", "8", Some("t"))];
        assert_eq!(compare(&wanted, &again), WriteBackCheck::Same);
        let other = [file("a.ACD", "9", None), file("a.L5X", "8", Some("u"))];
        assert_eq!(compare(&wanted, &other), WriteBackCheck::Different);
        let closed = [file("a.ACD", "9", None)];
        assert_eq!(compare(&closed, &wanted[..1]), WriteBackCheck::Unclear);
    }

    #[test]
    fn checksums_are_compared_only_with_their_own_kind() {
        let print = |method: &str, value: &str| Fingerprint {
            method: method.into(),
            value: value.into(),
            confidence: otc_core::Confidence::Exact,
            parts: Default::default(),
        };
        let then = print("sums", "1");
        let now = |method, value| Ok(Some(print(method, value)));
        assert_eq!(judge(Some(&then), &now("sums", "1")), WriteBackCheck::Same);
        assert_eq!(
            judge(Some(&then), &now("sums", "2")),
            WriteBackCheck::Different
        );
        assert_eq!(
            judge(Some(&then), &now("other", "1")),
            WriteBackCheck::Unclear
        );
        assert_eq!(judge(None, &now("sums", "1")), WriteBackCheck::Unclear);
        assert_eq!(judge(Some(&then), &Ok(None)), WriteBackCheck::Unclear);
        let silent = Err(DriverError::Timeout);
        assert_eq!(judge(Some(&then), &silent), WriteBackCheck::Unread);
    }

    #[test]
    fn a_version_of_another_model_is_recognised() {
        let id = |model: &str, code: &str| Identity {
            model: Some(model.into()).filter(|m: &String| !m.is_empty()),
            order_code: Some(code.into()).filter(|c: &String| !c.is_empty()),
            ..Identity::default()
        };
        let cpu = id("CPU 1511-1 PN", "6ES7 511-1AK02-0AB0");
        let same = |other: &Identity| is_same_model(Some(&cpu), Some(other));
        assert_eq!(same(&id("", "6ES7511-1AK02-0AB0")), Some(true));
        assert_eq!(
            same(&id("CPU 1511-1 PN", "6ES7 511-1AL03-0AB0")),
            Some(false)
        );
        assert_eq!(same(&id("CPU 1511-1 PN", "")), Some(true));
        assert_eq!(same(&id("", "")), None);
        assert_eq!(is_same_model(Some(&cpu), None), None);
    }
}
