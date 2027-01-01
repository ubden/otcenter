//! Images that a program on another computer makes, usually of the disk of that computer.
//!
//! OTCenter cannot copy the disk of a running computer from outside. The owner of the computer
//! sets up a program for it in the bridge there; OTCenter asks for it by name, takes the file
//! it leaves, and keeps it like every other image of the device.

use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering::SeqCst},
    },
};

use axum::body::Bytes;
use futures_util::{Stream, StreamExt, future::ready};
use otc_core::{DriverError, Progress, bridge::Purpose};
use otc_store::{Job, JobKind, JobState, Reason, bridge, device};
use serde::Deserialize;
use serde_json::json;
use tokio::sync::Notify;
use ts_rs::TS;

use super::{
    CardWork, announce, checked_note, complete, drop_part, enough_room, files, finish, free_room,
    receive, tool::Failure,
};
use crate::{
    App,
    error::{ApiError, ApiResult},
    jobs::queued,
    live::Live,
    tools,
};

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct ComputerImageInput {
    /// The bridge on that computer, and one of its programs for images.
    pub bridge: String,
    pub tool: String,
    #[serde(default)]
    pub note: String,
}

#[derive(Default)]
struct Ongoing {
    /// Ends the work.
    stop: Notify,
    /// The work has failed or was stopped; no more of the file is taken.
    over: AtomicBool,
    /// Held by whoever writes the file. After an interruption the bridge begins anew while the
    /// server may not know yet that the first attempt is over.
    writing: tokio::sync::Mutex<()>,
}

/// The images that are made now, by the id of their job.
#[derive(Default)]
pub struct Computers(Mutex<HashMap<String, Arc<Ongoing>>>);

impl Computers {
    fn get(&self, job: &str) -> Option<Arc<Ongoing>> {
        self.0.lock().unwrap().get(job).cloned()
    }

    /// `false` when no such work goes on.
    pub fn stop(&self, job: &str) -> bool {
        self.get(job).map(|o| o.stop.notify_one()).is_some()
    }

    /// Ends all of them and says whether there were any.
    pub fn stop_all(&self) -> bool {
        let all = self.0.lock().unwrap();
        all.values().for_each(|o| o.stop.notify_one());
        !all.is_empty()
    }
}

fn is_of(device: &str) -> impl Fn(&Job) -> bool {
    move |j| j.kind == JobKind::ComputerImage && j.device_id.as_deref() == Some(device)
}

/// Asks the bridge for an image and keeps what it sends.
pub async fn make(
    app: &App,
    device_id: String,
    input: ComputerImageInput,
    actor: &str,
) -> ApiResult<Job> {
    let ComputerImageInput {
        bridge: id,
        tool,
        note,
    } = input;
    let (d, b) = app
        .db
        .run(move |c| Ok((device(c, &device_id)?, bridge(c, &id)?)))
        .await?;
    let is_offered =
        |t: &otc_core::bridge::ToolOffer| t.name == tool && t.purpose == Purpose::Image;
    if !b.tools.iter().any(is_offered) {
        return Err(ApiError::conflict("image_tool_gone"));
    }
    if !app.tools.is_there(&b.id) {
        return Err(ApiError::conflict("image_computer_away"));
    }
    if app.jobs.any(is_of(&d.id)) {
        return Err(ApiError::conflict("image_busy"));
    }
    let mut job = queued(JobKind::ComputerImage, &d.id, Reason::Manual, actor);
    let program = format!("{tool} · {}", b.name);
    let detail = json!({ "program": program });
    job.result = json!(CardWork {
        program,
        note: checked_note(&note)?,
        ..CardWork::default()
    });
    let files = files(app, &d.id).await?;
    let entered = app.jobs.enter(&job.id, job.clone());
    entered.map_err(|e| e.or("image_busy"))?;
    if let Err(e) = announce(app, &job, "card_image.computer", &d.name, detail).await {
        app.jobs.leave(&job.id);
        return Err(e);
    }
    let ongoing = Arc::<Ongoing>::default();
    let key = job.id.clone();
    app.cards
        .computers
        .0
        .lock()
        .unwrap()
        .insert(key.clone(), ongoing.clone());

    let run = tools::image_order(&key, &d, tool);
    let app = app.clone();
    tokio::spawn(async move {
        let progress = {
            let (app, key) = (app.clone(), key.clone());
            Progress::new(move |_, _, text| {
                let job = app.jobs.change(&key, |j| {
                    j.state = JobState::Running;
                    // While the file arrives, its size says more than the last words.
                    if j.total == 0 {
                        j.step = text.into();
                    }
                });
                if let Some(job) = job {
                    app.publish(Live::Job(job));
                }
            })
        };
        let ended = tokio::select! {
            end = app.tools.ask(&b.id, run, &progress) => match end {
                Ok(end) => match end.failure {
                    Some(f) => Err(Failure::new("image_program_failed", f.text)),
                    None => complete(&app, &files, &key).await,
                },
                Err(DriverError::Unreachable(text)) => Err(Failure::new("image_computer_gone", text)),
                Err(e) => Err(Failure::new("image_program_failed", e.to_string())),
            },
            () = ongoing.stop.notified() => Err(Failure::new(Failure::STOPPED, "")),
        };
        app.cards.computers.0.lock().unwrap().remove(&key);
        if ended.is_err() {
            ongoing.over.store(true, SeqCst);
            let _alone = ongoing.writing.lock().await;
            drop_part(&files, &key);
        }
        finish(&app, &key, ended).await;
    });
    Ok(job)
}

/// The file that the program has left on its computer.
pub async fn take(
    app: &App,
    job_id: &str,
    (name, size, sha256): (&str, u64, &str),
    data: impl Stream<Item = ApiResult<Bytes>> + Send + 'static,
) -> ApiResult<()> {
    let gone = || ApiError::not_found("run");
    let ongoing = app.cards.computers.get(job_id).ok_or_else(gone)?;
    let device_id = app.jobs.get(job_id).and_then(|j| j.device_id);
    let files = files(app, &device_id.ok_or_else(gone)?).await?;
    enough_room(free_room(files.dir()), size)?;
    let _alone = ongoing.writing.lock().await;
    let goes_on = || !ongoing.over.load(SeqCst);
    if !goes_on() {
        return Err(gone());
    }
    let data = data.take_while(|_| ready(goes_on()));
    // What an attempt has left that was cut off.
    drop_part(&files, job_id);
    let received = receive(app, &files, job_id, (name, size), Some(sha256), data).await;
    if received.is_err() {
        drop_part(&files, job_id);
    }
    Ok(received?)
}
