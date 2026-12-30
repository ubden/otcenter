//! The end of a load: what is stored and what is told.

use otc_core::Severity;
use otc_store::{
    Job, JobKind, JobState, audit, device, expect_new_program, forget_identity, interrupted_jobs,
    note_program, now_ms, save_job,
};
use serde_json::{Value, json};

use super::{
    Approved, LoadWork,
    words::{Ended, LoadEnd},
};
use crate::{App, error::ApiResult, live::Live};

/// Writes the end of a load into its job.
fn close(job: &mut Job, ended: &Ended) {
    job.finished_at.get_or_insert_with(now_ms);
    job.step.clear();
    job.state = match ended.end {
        LoadEnd::Done => JobState::Done,
        _ => JobState::Failed,
    };
    if let Some((_, text)) = &ended.why {
        job.error_text.get_or_insert_with(|| text.en.clone());
    }
    LoadWork::change(job, |w| {
        w.end = Some(ended.end);
        w.restarted &= ended.end != LoadEnd::Unchanged;
        (w.code, w.text) = match ended.why.clone() {
            Some((code, text)) => (Some(code.into()), Some(text)),
            None => (None, None),
        };
    });
}

/// Stores the end: the job, the audit trail and what the history says about the board. After
/// a return or a stop it goes on saying the old version.
async fn store(app: &App, job: &Job, ended: &Ended, elf: Option<String>) -> ApiResult<()> {
    let work = LoadWork::of(job);
    let stopped_by = ended.stopped_by.clone();
    let detail = json!({
        "version": work.number, "end": ended.end, "code": work.code, "text": work.text,
        "job": job.id,
    });
    let (job, end) = (job.clone(), ended.end);
    app.db
        .run(move |c| {
            let id = job.device_id.clone().unwrap_or_default();
            let name = device(c, &id)?.name;
            let tx = c.transaction()?;
            save_job(&tx, &job)?;
            let action = if stopped_by.is_some() {
                "load.stop"
            } else if end == LoadEnd::Done {
                "load.done"
            } else {
                "load.failed"
            };
            let actor = stopped_by.as_ref().unwrap_or(&job.actor);
            audit(&tx, actor, action, &name, detail)?;
            match end {
                LoadEnd::Done => {
                    note_program(&tx, &id, elf.as_deref(), Some(&work.version))?;
                    expect_new_program(&tx, &id)?;
                }
                LoadEnd::Unknown => {
                    note_program(&tx, &id, None, None)?;
                }
                LoadEnd::Unchanged | LoadEnd::Returned => {}
            }
            if matches!(end, LoadEnd::Done | LoadEnd::Unknown) {
                forget_identity(&tx, &id)?;
            }
            tx.commit()?;
            Ok(())
        })
        .await?;
    Ok(())
}

/// Tells everybody. What a person has stopped is no event.
async fn tell(app: &App, job: Job, ended: &Ended) -> ApiResult<()> {
    let (work, device_id) = (
        LoadWork::of(&job),
        job.device_id.clone().unwrap_or_default(),
    );
    app.publish(Live::History(device_id.clone()));
    app.publish(Live::Job(job));
    let (kind, severity) = match ended.end {
        _ if ended.stopped_by.is_some() => return Ok(()),
        LoadEnd::Done => ("load.done", Severity::Info),
        LoadEnd::Unchanged => ("load.failed", Severity::Warning),
        LoadEnd::Returned => ("load.returned", Severity::Fault),
        LoadEnd::Unknown => ("load.unknown", Severity::Fault),
    };
    let findings: Vec<Value> = ended
        .why
        .iter()
        .map(|(code, text)| json!({ "code": code, "text": text }))
        .collect();
    let data = json!({
        "version": work.version, "number": work.number, "from": work.before, "findings": findings,
    });
    app.event(Some(device_id), kind, severity, data).await
}

pub async fn finish(app: &App, key: &str, a: &Approved, ended: Ended) {
    // Nobody may see the end while the device is still taken by this load.
    let Some(mut job) = app.jobs.get(key) else {
        return;
    };
    close(&mut job, &ended);
    app.loads.listeners.lock().unwrap().remove(&job.id);
    let elf = Some(a.program.elf.clone());
    // When this fails, the job stays open in the database and the next start closes it.
    if let Err(e) = store(app, &job, &ended, elf).await {
        tracing::error!("cannot store the end of a load: {} {}", e.code, e.detail);
    }
    app.jobs.leave(key);
    if let Err(e) = tell(app, job, &ended).await {
        tracing::error!("cannot report the end of a load: {} {}", e.code, e.detail);
    }
    app.monitor.soon(&a.device.id);
}

/// Closes the loads that ended with an earlier server. None of them counts as done, and none
/// is taken up again.
pub async fn recover(app: &App) -> ApiResult<()> {
    let left = app
        .db
        .run(|c| interrupted_jobs(c, &[JobKind::Load]))
        .await?;
    for mut job in left {
        let work = LoadWork::of(&job);
        if work.end.is_some() {
            continue;
        }
        let ended = Ended::interrupted(work.restarted);
        close(&mut job, &ended);
        // One that cannot be closed now must not keep the others open.
        let id = job.id.clone();
        let closed = async {
            store(app, &job, &ended, None).await?;
            tell(app, job, &ended).await
        };
        if let Err(e) = closed.await {
            tracing::error!("cannot close the load {id}: {} {}", e.code, e.detail);
        }
    }
    Ok(())
}
