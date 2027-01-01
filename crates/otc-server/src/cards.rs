//! Images of memory cards and disks: copying a card, keeping images, writing one back.
//!
//! The steps with a card run in the program `otcenter-card`, one at a time on this computer.
//! An image carries the id of the job that made it, so that a server that was interrupted
//! knows its own leftovers.

mod computer;
#[cfg(windows)]
mod helper;
mod tool;

use std::{
    future::Future,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

use axum::{body::Bytes, http::StatusCode};
use futures_util::{Stream, TryStreamExt};
use otc_store::{
    CardContent, CardFiles, CardImage, CardImageOrigin, CardRecord, Device, ImageKind, Job,
    JobKind, JobState, Reason, StoreError, add_card_image, audit, card_image, card_images, device,
    interrupted_jobs, now_ms, prove_card_image, save_job, setting,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::{io::AsyncWriteExt, sync::Notify, task::JoinHandle, time::timeout};
use ts_rs::TS;

pub use computer::{ComputerImageInput, make as make_of_computer, take as take_of_computer};
pub use tool::CardAccess;
use tool::{Card, CardState, Failure, Stage, Step, Task, Token, Tool};

use crate::{
    App, Library,
    copies::room,
    error::{ApiError, ApiResult},
    jobs::queued,
    live::Live,
};

/// Place of the one job with a card among the active jobs, where others have a device id.
const SLOT: &str = "card";
/// Stays free: the database and the other backups need room as well.
const RESERVE: u64 = 1 << 30;
const MB: u64 = 1 << 20;
/// An upload that is silent for so long was cut off, even when nobody closed the connection.
const SILENCE: Duration = Duration::from_secs(120);

#[derive(Default)]
pub struct Cards {
    access: CardAccess,
    /// Ends the job in [`SLOT`].
    stop: Mutex<Arc<Notify>>,
    computers: computer::Computers,
}

impl Cards {
    pub fn new(access: CardAccess) -> Self {
        Self {
            access,
            ..Self::default()
        }
    }
}

/// `result` of a job of the kinds `card_read`, `card_write`, `card_upload` and
/// `computer_image`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(default)]
pub struct CardWork {
    /// Name of the card or its reader, or of the uploaded file.
    pub card: String,
    pub kind: ImageKind,
    /// The program and the computer that make the image, if not this one.
    pub program: String,
    /// What was on the card at the beginning.
    pub content: Option<CardContent>,
    pub note: String,
    /// The image that was made, or the one that is written.
    pub image: Option<String>,
    /// Image of what was on the card before it was written.
    pub before: Option<String>,
    /// Writing has begun: the card is no longer what it was, and stopping is not possible.
    pub touched: bool,
    /// Everything has been written, also the start of the card, which comes last. Only reading
    /// it back was still to come.
    pub written: bool,
    /// Why it failed, translated like the code of an [`ApiError`].
    pub code: Option<String>,
}

impl CardWork {
    fn of(job: &Job) -> Self {
        serde_json::from_value(job.result.clone()).unwrap_or_default()
    }

    fn change(job: &mut Job, f: impl FnOnce(&mut Self)) {
        let mut work = Self::of(job);
        f(&mut work);
        job.result = json!(work);
    }
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct CardList {
    pub state: CardState,
    /// All disks of the computer; those that are never touched say why.
    pub cards: Vec<Card>,
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct CardLook {
    pub card: Card,
    /// Goes back to the server with the order to write this card.
    pub token: String,
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct DeviceCardImages {
    /// Newest first.
    pub images: Vec<CardImage>,
    /// What a card of this device usually contains. Writing an image with something else
    /// needs `other_kind`.
    pub usual: Option<CardContent>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum PresentContent {
    /// Becomes an image of its own before anything is written.
    #[default]
    Save,
    MayBeLost,
}

/// The order to write an image to a card. What is missing counts as "no".
#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct CardWriteInput {
    pub disk: u32,
    /// From the look at the card.
    #[serde(default)]
    pub token: String,
    /// Name of the device as typed by the person.
    #[serde(default)]
    pub device_name: String,
    /// The person has made sure that nobody gets hurt when the device starts with this card.
    #[serde(default)]
    pub safety: bool,
    #[serde(default)]
    pub present: PresentContent,
    /// The person knows that this kind of image does not belong to this device or card.
    #[serde(default)]
    pub other_kind: bool,
}

async fn storage(app: &App) -> ApiResult<PathBuf> {
    let dir: Option<String> = app.db.run(|c| setting(c, "storage")).await?;
    let dir = dir.ok_or_else(|| ApiError::conflict("not_set_up"))?;
    Ok(absolute(Path::new(&dir)))
}

/// The program for cards runs in another folder than this server.
fn absolute(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.into())
}

async fn tool(app: &App) -> ApiResult<Tool> {
    let storage = storage(app).await?;
    Ok(Tool::new(&app.cards.access, &absolute(&app.dir), &storage))
}

pub async fn files(app: &App, device_id: &str) -> ApiResult<CardFiles> {
    Ok(CardFiles::new(&storage(app).await?, device_id)?)
}

/// The program for cards exists only for Windows; the tests bring one of their own.
fn has_program(app: &App) -> bool {
    cfg!(windows) || app.cards.access.tool.is_some()
}

pub async fn list(app: &App) -> ApiResult<CardList> {
    let (state, cards) = match tool(app).await?.list().await {
        Ok(found) => found,
        Err(f) if f.code == Failure::MISSING && !has_program(app) => (CardState::Platform, vec![]),
        Err(f) if f.code == Failure::MISSING => (CardState::Missing, vec![]),
        Err(f) if f.code == Failure::TOOL => {
            tracing::warn!("the program for cards does not work: {}", f.text);
            (CardState::Broken, vec![])
        }
        Err(f) => return Err(f.into()),
    };
    Ok(CardList { state, cards })
}

pub async fn look(app: &App, disk: u32) -> ApiResult<CardLook> {
    free_slot(app).await?;
    let (card, token) = tool(app).await?.show(disk).await?;
    Ok(CardLook {
        card,
        token: token.as_str().into(),
    })
}

pub async fn images(app: &App, device_id: String) -> ApiResult<DeviceCardImages> {
    let (d, images) = app
        .db
        .run(move |c| Ok((device(c, &device_id)?, card_images(c, &device_id)?)))
        .await?;
    Ok(DeviceCardImages {
        images,
        usual: usual_content(&app.library, &d.model_id),
    })
}

/// Families whose controllers take a SIMATIC memory card.
const SIMATIC: [&str; 5] = [
    "siemens.s7-1200",
    "siemens.s7-1200-g2",
    "siemens.s7-1500",
    "siemens.s7-1500-rh",
    "siemens.et200sp-cpu",
];

/// What should be found on a card of this model, if it is something OTCenter recognises.
fn usual_content(library: &Library, model_id: &str) -> Option<CardContent> {
    let (vendor, family, _) = library.find(model_id)?;
    if SIMATIC.contains(&family.id.as_str()) {
        Some(CardContent::Simatic)
    } else if vendor.id.starts_with("raspberry") {
        Some(CardContent::Raspberry)
    } else {
        None
    }
}

/// Bytes that can still be written to this folder, where the system tells.
fn free_room(dir: &Path) -> Option<u64> {
    room(dir).map(|(free, _)| free)
}

/// Says before the work begins that there is no room for another `size` bytes.
fn enough_room(free: Option<u64>, size: u64) -> ApiResult<()> {
    let needed = size.saturating_add(RESERVE);
    let Some(free) = free.filter(|free| *free < needed) else {
        return Ok(());
    };
    let gb = |bytes: u64| bytes as f64 / (1u64 << 30) as f64;
    Err(ApiError::new(
        StatusCode::INSUFFICIENT_STORAGE,
        "card_no_room",
        format!("{:.1} GB / {:.1} GB", gb(needed), gb(free)),
    ))
}

/// Fails when a card is being copied or written, also by the program of an earlier server.
async fn free_slot(app: &App) -> ApiResult<()> {
    if app.jobs.is_active(SLOT) || tool(app).await?.is_still_working() {
        return Err(ApiError::conflict("card_busy"));
    }
    Ok(())
}

/// Takes the one place for work with a card, writes down who wanted what, and lets it begin.
///
/// On its own, because a browser that goes away takes its request with it: the place would
/// stay taken by work that nobody does.
async fn begin<W>(
    app: &App,
    job: Job,
    action: &'static str,
    d: Device,
    detail: Value,
    work: impl FnOnce(Arc<Notify>) -> W + Send + 'static,
) -> ApiResult<Job>
where
    W: Future<Output = ()> + Send + 'static,
{
    let app = app.clone();
    let begun = tokio::spawn(async move {
        free_slot(&app).await?;
        let entered = app.jobs.enter(SLOT, job.clone());
        entered.map_err(|e| e.or("card_busy"))?;
        let stop = Arc::<Notify>::default();
        *app.cards.stop.lock().unwrap() = stop.clone();
        if let Err(e) = announce(&app, &job, action, &d.name, detail).await {
            app.jobs.leave(SLOT);
            return Err(e);
        }
        tokio::spawn(work(stop));
        Ok(job)
    });
    begun.await.map_err(ApiError::internal)?
}

/// Stores a new job together with the entry in the audit trail.
async fn announce(
    app: &App,
    job: &Job,
    action: &'static str,
    name: &str,
    detail: Value,
) -> ApiResult<()> {
    let (stored, name) = (job.clone(), name.to_owned());
    app.db
        .run(move |c| {
            let tx = c.transaction()?;
            save_job(&tx, &stored)?;
            audit(&tx, &stored.actor, action, &name, detail)?;
            tx.commit()?;
            Ok(())
        })
        .await?;
    app.publish(Live::Job(job.clone()));
    Ok(())
}

/// Copies a card into a new image of the device.
pub async fn copy(
    app: &App,
    device_id: String,
    disk: u32,
    note: &str,
    actor: &str,
) -> ApiResult<Job> {
    let d = app.db.run(move |c| device(c, &device_id)).await?;
    let (tool, files) = (tool(app).await?, files(app, &d.id).await?);
    free_slot(app).await?;
    let card = tool.card(disk).await?;
    enough_room(free_room(files.dir()), card.size)?;

    let mut job = queued(JobKind::CardRead, &d.id, Reason::Manual, actor);
    let detail = json!({ "card": card.name, "size": card.size });
    job.result = json!(CardWork {
        card: card.name,
        content: card.content,
        note: checked_note(note)?,
        ..CardWork::default()
    });
    let task = Task::Read {
        disk,
        image: files.part(&job.id)?,
    };
    let (this, id) = (app.clone(), job.id.clone());
    let work = |stop: Arc<Notify>| async move {
        let ended = tool.work(task, &stop, |step| show(&this, step)).await;
        let ended = match ended {
            Ok(()) => complete(&this, &files, SLOT).await,
            Err(f) => Err(f),
        };
        if ended.is_err() {
            drop_part(&files, &id);
        }
        finish(&this, SLOT, ended).await;
    };
    begin(app, job, "card.copy", d, detail, work).await
}

/// Notes are checked before the work and not after an hour of copying.
fn checked_note(note: &str) -> ApiResult<String> {
    match note.chars().count() {
        0..=2000 => Ok(note.trim().into()),
        _ => Err(ApiError::invalid("invalid_note")),
    }
}

/// An image that has passed every gate. Only [`approve`] makes one.
///
/// This is not a `MaintenancePermit`: that one proves that the state of a *device* was saved
/// before something is sent to it. Here nothing is sent to the device, and what is on the card
/// is saved by the program itself, under the same lock under which it then writes.
struct Approved {
    task: Task,
    card: Card,
}

/// What a person has to have said, in the order in which it is asked.
fn check_words(
    d: &Device,
    image: &CardImage,
    usual: Option<CardContent>,
    input: &CardWriteInput,
) -> ApiResult<()> {
    if input.device_name.trim() != d.name {
        return Err(ApiError::invalid("card_name_mismatch"));
    }
    if !input.safety {
        return Err(ApiError::invalid("card_safety_needed"));
    }
    if !image.unreadable.is_empty() {
        return Err(ApiError::conflict("card_image_incomplete"));
    }
    if image.content != usual && !input.other_kind {
        return Err(other_kind("device"));
    }
    Ok(())
}

fn other_kind(of: &str) -> ApiError {
    ApiError::new(StatusCode::CONFLICT, "card_kind_differs", of)
}

async fn approve(
    app: &App,
    tool: &Tool,
    files: &CardFiles,
    d: &Device,
    image: &CardImage,
    input: &CardWriteInput,
    job: &Job,
) -> ApiResult<Approved> {
    // Its card carries the safety program as well.
    if app.library.is_failsafe(&d.model_id) {
        return Err(ApiError::conflict("card_failsafe"));
    }
    if image.kind != ImageKind::Raw {
        return Err(ApiError::conflict("card_image_not_bare"));
    }
    check_words(d, image, usual_content(&app.library, &d.model_id), input)?;
    let token = Token::parse(&input.token)?;
    let Some(record) = files.record(&image.id)? else {
        return Err(ApiError::conflict("file_missing"));
    };
    // The program checks the file against the values beside it, so these have to be ours.
    if (record.size, &record.sha256, &record.unreadable)
        != (image.size, &image.sha256, &image.unreadable)
    {
        return Err(ApiError::conflict("card_image_damaged"));
    }
    free_slot(app).await?;
    let (card, now) = tool.show(input.disk).await?;
    if now != token {
        return Err(ApiError::conflict("card_changed"));
    }
    // A SIMATIC card that is overwritten with something else is lost for its controller.
    let simatic = Some(CardContent::Simatic);
    if card.content == simatic && image.content != simatic && !input.other_kind {
        return Err(other_kind("card"));
    }
    if card.size < image.size {
        return Err(ApiError::conflict("card_too_small"));
    }
    let save = match input.present {
        PresentContent::Save => {
            enough_room(free_room(files.dir()), card.size)?;
            Some(files.part(&job.id)?)
        }
        PresentContent::MayBeLost => None,
    };
    let task = Task::Write {
        disk: input.disk,
        image: files.image(&image.id)?,
        token,
        save,
    };
    Ok(Approved { task, card })
}

/// Writes an image to a card, after every gate has passed.
pub async fn write(
    app: &App,
    image_id: String,
    input: CardWriteInput,
    actor: &str,
) -> ApiResult<Job> {
    let (image, d) = app
        .db
        .run(move |c| {
            let image = card_image(c, &image_id)?;
            let d = device(c, &image.device_id)?;
            Ok((image, d))
        })
        .await?;
    let (tool, files) = (tool(app).await?, files(app, &d.id).await?);
    let mut job = queued(JobKind::CardWrite, &d.id, Reason::Manual, actor);
    let Approved { task, card } = approve(app, &tool, &files, &d, &image, &input, &job).await?;
    let detail = json!({
        "image": image.id, "sha256": image.sha256, "card": card.name, "size": card.size,
        "present": input.present, "other_kind": input.other_kind,
    });
    job.result = json!(CardWork {
        card: card.name,
        content: card.content,
        image: Some(image.id),
        ..CardWork::default()
    });
    let (this, id) = (app.clone(), job.id.clone());
    let work = |stop: Arc<Notify>| async move {
        let mut begun: Option<JoinHandle<()>> = None;
        let ended = tool
            .work(task, &stop, |step| {
                show(&this, step);
                if step.stage.changes_card() && begun.is_none() {
                    begun = Some(tokio::spawn(writing(this.clone(), files.clone())));
                }
            })
            .await;
        match begun {
            Some(noted) => drop(noted.await),
            // Nothing was written, so what was saved of the card is of no use.
            None => drop_part(&files, &id),
        }
        finish(&this, SLOT, ended).await;
    };
    begin(app, job, "card.write", d, detail, work).await
}

/// From here on the card is no longer what it was. What was on it becomes an image at once,
/// and a server that stops now finds out later how far this came.
async fn writing(app: App, files: CardFiles) {
    let job = app.jobs.get(SLOT);
    if let Some(job) = job
        && let Err(e) = app.db.run(move |c| save_job(c, &job)).await
    {
        tracing::error!("cannot note that a card is being written: {e}");
    }
    if let Err(f) = register(&app, &files, SLOT).await {
        tracing::error!("cannot keep what was on the card: {} {}", f.code, f.text);
    }
}

fn megabytes(bytes: u64) -> u32 {
    bytes.div_ceil(MB).try_into().unwrap_or(u32::MAX)
}

fn show(app: &App, step: Step) {
    let job = app.jobs.change(SLOT, |j| {
        j.state = JobState::Running;
        (j.done, j.total) = (megabytes(step.done), megabytes(step.size));
        j.step = step.stage.word().into();
        if step.stage.changes_card() {
            CardWork::change(j, |w| {
                w.touched = true;
                w.written = step.stage == Stage::Verify;
            });
        }
    });
    if let Some(job) = job {
        app.publish(Live::Job(job));
    }
}

/// Turns the file that a job has made into an image of the device. `false` when there is none.
async fn register(app: &App, files: &CardFiles, key: &str) -> Result<bool, Failure> {
    let Some(job) = app.jobs.get(key) else {
        return Err(Failure::new(Failure::TOOL, "the job is gone"));
    };
    let found = adopt(app, files, &job)
        .await
        .map_err(|e| Failure::new(Failure::FILE, format!("{} {}", e.code, e.detail)))?;
    if found {
        app.jobs.change(key, note_image);
    }
    Ok(found)
}

/// Like [`register`] for a job that says it is done.
async fn complete(app: &App, files: &CardFiles, key: &str) -> Result<(), Failure> {
    match register(app, files, key).await? {
        true => Ok(()),
        false => Err(Failure::new(Failure::TOOL, "there is no complete image")),
    }
}

/// An image has the id of its job.
fn note_image(job: &mut Job) {
    let (kind, id) = (job.kind, Some(job.id.clone()));
    CardWork::change(job, |w| match kind {
        JobKind::CardWrite => w.before = id,
        _ => w.image = id,
    });
}

/// Gives a complete image its name and its row.
async fn adopt(app: &App, files: &CardFiles, job: &Job) -> ApiResult<bool> {
    let (at, id) = (files.clone(), job.id.clone());
    let record = tokio::task::spawn_blocking(move || at.finish(&id))
        .await
        .map_err(|_| StoreError::Task)??;
    let (Some(record), Some(device_id)) = (record, job.device_id.clone()) else {
        return Ok(false);
    };
    let work = CardWork::of(job);
    let image = CardImage {
        id: job.id.clone(),
        device_id: device_id.clone(),
        at: job.created_at,
        actor: job.actor.clone(),
        origin: match job.kind {
            JobKind::CardWrite => CardImageOrigin::BeforeWrite,
            JobKind::CardUpload | JobKind::ComputerImage => CardImageOrigin::Upload,
            _ => CardImageOrigin::Card,
        },
        size: record.size,
        sha256: record.sha256,
        unreadable: record.unreadable,
        card: work.card,
        kind: work.kind,
        program: work.program,
        content: work.content,
        note: work.note,
        proven_at: None,
        proven_by: None,
    };
    app.db.run(move |c| add_card_image(c, &image)).await?;
    app.publish(Live::CardImages(device_id));
    Ok(true)
}

/// Removes what a job of ours left unfinished.
fn drop_part(files: &CardFiles, id: &str) {
    if let Err(e) = files.discard(id) {
        tracing::warn!("cannot remove an unfinished image: {e}");
    }
}

async fn finish(app: &App, key: &str, ended: Result<(), Failure>) {
    app.jobs.change(key, |j| {
        j.finished_at = Some(now_ms());
        j.step.clear();
        j.state = match &ended {
            Ok(()) => JobState::Done,
            Err(f) => {
                j.error_text = Some(f.text.clone());
                CardWork::change(j, |w| {
                    w.code = Some(f.code.into());
                    // Said by the very first write, which stored nothing.
                    w.touched &= f.code != Failure::PROTECTED;
                });
                JobState::Failed
            }
        };
    });
    // The place is free before anybody can read that the work has ended.
    let Some(job) = app.jobs.leave(key) else {
        return;
    };
    let stored = job.clone();
    let saved = app
        .db
        .run(move |c| {
            let device_id = stored.device_id.as_deref().unwrap_or_default();
            // The device may have been deleted meanwhile, and its jobs with it.
            let Ok(d) = device(c, device_id) else {
                return Ok(());
            };
            let tx = c.transaction()?;
            save_job(&tx, &stored)?;
            let work = CardWork::of(&stored);
            if let (JobKind::CardWrite, Some(image)) = (stored.kind, &work.image) {
                let action = match stored.state {
                    JobState::Done => {
                        prove_card_image(&tx, image, &stored.actor)?;
                        "card.written"
                    }
                    _ => "card.write_failed",
                };
                let detail = json!({ "image": image, "card": work.card, "before": work.before,
                                     "touched": work.touched, "code": work.code });
                audit(&tx, &stored.actor, action, &d.name, detail)?;
            }
            tx.commit()?;
            Ok(())
        })
        .await;
    if let Err(e) = saved {
        tracing::error!("cannot store the result of work with a card: {e}");
    }
    if let Some(device_id) = &job.device_id {
        app.publish(Live::CardImages(device_id.clone()));
    }
    app.publish(Live::Job(job));
}

/// Asks the running job to stop. What it has made of a copy so far is removed.
pub async fn stop(app: &App, job_id: &str, actor: &str) -> ApiResult<()> {
    let is_ours = |j: &Job| j.id == job_id;
    let job = app.jobs.get(SLOT).filter(is_ours);
    let of_computer = app.jobs.get(job_id);
    let of_computer = of_computer.filter(|j| j.kind == JobKind::ComputerImage);
    let job = job
        .or(of_computer)
        .ok_or_else(|| ApiError::not_found("job"))?;
    let work = CardWork::of(&job);
    if work.touched {
        return Err(ApiError::conflict("card_writing"));
    }
    let (actor, device_id) = (actor.to_owned(), job.device_id.unwrap_or_default());
    app.db
        .run(move |c| {
            let name = device(c, &device_id)?.name;
            audit(c, &actor, "card.stop", &name, json!({ "card": work.card }))
        })
        .await?;
    if !app.cards.computers.stop(job_id) {
        app.cards.stop.lock().unwrap().notify_one();
    }
    Ok(())
}

/// At the end of the server: whether a copy still has to stop, after telling it so. A card
/// that is being written goes on without us, and [`recover`] finds out how it ended.
pub fn is_stopping(app: &App) -> bool {
    let job = app.jobs.get(SLOT).filter(|j| !CardWork::of(j).touched);
    if job.is_some() {
        app.cards.stop.lock().unwrap().notify_one();
    }
    app.cards.computers.stop_all() || job.is_some()
}

/// Receives an image that was made with another program.
pub async fn upload(
    app: &App,
    device_id: String,
    (name, note): (&str, &str),
    size: u64,
    data: impl Stream<Item = ApiResult<Bytes>> + Send + 'static,
    actor: &str,
) -> ApiResult<CardImage> {
    let d = app.db.run(move |c| device(c, &device_id)).await?;
    let name = file_name(name);
    if !ImageKind::is_possible(&name, size) {
        return Err(ApiError::invalid("invalid_card_image"));
    }
    let files = files(app, &d.id).await?;
    enough_room(free_room(files.dir()), size)?;
    let mut job = queued(JobKind::CardUpload, &d.id, Reason::Import, actor);
    job.state = JobState::Running;
    job.total = megabytes(size);
    job.result = json!(CardWork {
        card: name.clone(),
        note: checked_note(note)?,
        ..CardWork::default()
    });
    let detail = json!({ "file": CardWork::of(&job).card, "size": size });
    // On its own, because a browser that goes away takes its request with it.
    let app = app.clone();
    let received = tokio::spawn(async move {
        let key = job.id.clone();
        let entered = app.jobs.enter(&key, job.clone());
        entered.map_err(|e| e.or("card_busy"))?;
        if let Err(e) = announce(&app, &job, "card_image.upload", &d.name, detail).await {
            app.jobs.leave(&key);
            return Err(e);
        }
        let ended = match receive(&app, &files, &key, (&name, size), None, data).await {
            Ok(()) => complete(&app, &files, &key).await,
            Err(e) => Err(e),
        };
        if ended.is_err() {
            drop_part(&files, &key);
        }
        finish(&app, &key, ended.clone()).await;
        match ended {
            Ok(()) => Ok(app.db.run(move |c| card_image(c, &key)).await?),
            Err(f) => Err(ApiError::from(f)),
        }
    });
    received.await.map_err(ApiError::internal)?
}

/// A name as another computer calls it, without the folders before it.
fn file_name(name: &str) -> String {
    let name = name.rsplit(['/', '\\']).next().unwrap_or_default().trim();
    name.chars().take(200).collect()
}

/// The next piece of an upload, `None` at its end.
async fn piece(
    data: &mut (impl Stream<Item = ApiResult<Bytes>> + Unpin),
    patience: Duration,
) -> Result<Option<Bytes>, Failure> {
    let lost = |text: String| Failure::new("upload_failed", text);
    match timeout(patience, data.try_next()).await {
        Ok(piece) => piece.map_err(|e| lost(e.detail)),
        Err(_) => Err(lost("nothing has arrived for a long time".into())),
    }
}

/// Stores what arrives for this job. `sha256` is what the sender says, if it does.
async fn receive(
    app: &App,
    files: &CardFiles,
    key: &str,
    (name, size): (&str, u64),
    sha256: Option<&str>,
    data: impl Stream<Item = ApiResult<Bytes>>,
) -> Result<(), Failure> {
    let name = file_name(name);
    app.jobs.change(key, |j| {
        (j.done, j.total) = (0, megabytes(size).max(1));
        j.step.clear();
        CardWork::change(j, |w| w.card = name.clone());
    });
    let io = |e: std::io::Error| Failure::new(Failure::FILE, e.to_string());
    let own = |e: StoreError| Failure::new(Failure::FILE, e.to_string());
    let part = files.part(key).map_err(own)?;
    let mut out = tokio::fs::File::create_new(&part).await.map_err(io)?;
    let (mut hash, mut done) = (Sha256::new(), 0);
    let mut data = std::pin::pin!(data);
    while let Some(chunk) = piece(&mut data, SILENCE).await? {
        hash.update(&chunk);
        out.write_all(&chunk).await.map_err(io)?;
        done += chunk.len() as u64;
        let megabyte = megabytes(done);
        let job = app.jobs.get(key).filter(|j| j.finished_at.is_none());
        let Some(before) = job.map(|j| j.done) else {
            return Err(Failure::new(Failure::STOPPED, ""));
        };
        // A message for each percent is enough.
        if megabyte > before
            && (megabyte - before) >= megabytes(size) / 100
            && let Some(job) = app.jobs.change(key, |j| j.done = megabyte)
        {
            app.publish(Live::Job(job));
        }
    }
    if done != size {
        let text = format!("{done} of {size} bytes");
        return Err(Failure::new("upload_failed", text));
    }
    let hash: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if sha256.is_some_and(|said| !said.eq_ignore_ascii_case(&hash)) {
        return Err(Failure::new("upload_failed", "the file arrived damaged"));
    }
    out.sync_all().await.map_err(io)?;
    drop(out);
    let (path, called) = (part.clone(), name.clone());
    let kind = tokio::task::spawn_blocking(move || ImageKind::of_file(&called, &path));
    let kind = kind.await.map_err(|_| own(StoreError::Task))?.map_err(io)?;
    let kind = kind.ok_or_else(|| Failure::new("invalid_card_image", ""))?;
    let is_bare = kind == ImageKind::Raw;
    let content = match tool(app).await {
        Ok(tool) if is_bare => tool.inspect(part).await,
        _ => None,
    };
    app.jobs.change(key, |j| {
        CardWork::change(j, |w| (w.content, w.kind) = (content, kind));
    });
    let record = CardRecord {
        size,
        sha256: hash,
        unreadable: vec![],
        name: if is_bare { String::new() } else { name },
    };
    files.keep(key, &record).map_err(own)
}

/// Puts in order what a server that ended in the middle left behind: a complete image is
/// kept, an unfinished one of ours is removed.
pub async fn recover(app: App) {
    if let Err(e) = put_in_order(&app).await {
        tracing::error!(
            "cannot tidy up after interrupted work with cards: {} {}",
            e.code,
            e.detail
        );
    }
}

async fn put_in_order(app: &App) -> ApiResult<()> {
    let kinds = [
        JobKind::CardRead,
        JobKind::CardWrite,
        JobKind::CardUpload,
        JobKind::ComputerImage,
    ];
    let jobs = app.db.run(move |c| interrupted_jobs(c, &kinds)).await?;
    if jobs.is_empty() {
        return Ok(());
    }
    // A card whose writing had begun is finished without the server that wanted it.
    let tool = tool(app).await?;
    while tool.is_still_working() {
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
    for job in jobs {
        let id = job.id.clone();
        if let Err(e) = tidy(app, job).await {
            tracing::error!("cannot tidy up after {id}: {} {}", e.code, e.detail);
        }
    }
    Ok(())
}

async fn tidy(app: &App, mut job: Job) -> ApiResult<()> {
    let Some(device_id) = job.device_id.clone() else {
        return Ok(());
    };
    let files = files(app, &device_id).await?;
    if adopt(app, &files, &job).await? {
        note_image(&mut job);
        if job.kind == JobKind::CardWrite {
            // The program keeps what was on a card only when it goes on and writes, even if
            // the server did not live long enough to hear of it.
            CardWork::change(&mut job, |w| w.touched = true);
        }
        let stored = job.clone();
        app.db.run(move |c| save_job(c, &stored)).await?;
        app.publish(Live::Job(job));
    } else if !CardWork::of(&job).touched {
        drop_part(&files, &job.id);
    }
    Ok(())
}

/// Offers a file as the card of a demo device. Without the program for cards there is none.
pub async fn offer_trial(app: &App, name: &str) {
    if !has_program(app) {
        return;
    }
    let Ok(tool) = tool(app).await else { return };
    let card = tool.trial_folder().join(format!("{name}.card"));
    if card.exists() {
        return;
    }
    let made = match tokio::fs::create_dir_all(tool.trial_folder()).await {
        Ok(()) => tool.make_trial(card).await.map_err(|f| f.text),
        Err(e) => Err(e.to_string()),
    };
    if let Err(e) = made {
        tracing::warn!("there is no trial card: {e}");
    }
}

#[cfg(test)]
mod tests {
    use futures_util::StreamExt;

    use super::*;

    #[test]
    fn room_is_for_the_card_and_a_reserve() {
        let card = 32 << 30;
        assert!(enough_room(Some(card + RESERVE), card).is_ok());
        let e = enough_room(Some(card + RESERVE - 1), card).unwrap_err();
        assert_eq!((e.status.as_u16(), &*e.code), (507, "card_no_room"));
        assert!(enough_room(Some(u64::MAX - 1), u64::MAX).is_err());
        assert!(
            enough_room(None, card).is_ok(),
            "unknown is no reason to refuse"
        );
        #[cfg(windows)]
        assert!(free_room(&std::env::temp_dir()).is_some_and(|free| free > 0));
    }

    #[tokio::test]
    async fn a_silent_upload_ends() {
        let short = Duration::from_millis(20);
        let part = futures_util::stream::iter([Ok(Bytes::from_static(b"a"))]);
        let mut data = part.chain(futures_util::stream::pending());
        assert_eq!(&*piece(&mut data, short).await.unwrap().unwrap(), b"a");
        let ended = piece(&mut data, short).await.unwrap_err();
        assert_eq!(ended.code, "upload_failed");
    }

    #[test]
    fn controllers_that_take_a_simatic_card_are_known() {
        let library = Library::load().unwrap();
        let families: Vec<_> = library
            .data
            .vendors
            .iter()
            .flat_map(|v| &v.families)
            .collect();
        for id in SIMATIC {
            let family = families.iter().find(|f| f.id == id).unwrap();
            let usual = usual_content(&library, &family.models[0].id);
            assert_eq!(usual, Some(CardContent::Simatic), "{id}");
        }
        assert_eq!(usual_content(&library, "siemens.comfort.tp900"), None);
    }
}
