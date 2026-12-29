//! The way of a load from the signed job to its end. It runs on its own, whatever happens to
//! the browser that started it.

use std::time::Duration;

use otc_core::Progress;
use otc_drivers::mqtt::load::{Offer, Order, Ready, Stopped};
use otc_store::{audit, now_ms, save_job};
use serde_json::json;
use tokio::{sync::oneshot, time::timeout};

use super::{Approved, LoadWork, Word, depot::Place, end::finish, words::Ended};
use crate::{
    App,
    error::{ApiError, ApiResult},
    live::Live,
};

pub async fn run(
    app: App,
    key: String,
    a: Approved,
    order: Order,
    place: Place,
    said: oneshot::Receiver<Word>,
) {
    let lock = app.monitor.lock(&a.device_id);
    // Held until the end is stored: monitoring would report the restart as a lost connection
    // and the new program as one that somebody else has loaded.
    let (ended, _guard) = match bring(&app, &key, &a, order, place, said).await {
        Ok(ready) => {
            let guard = lock.lock().await;
            (put_to_work(&app, &key, &a, ready).await, Some(guard))
        }
        Err(ended) => (ended, None),
    };
    finish(&app, &key, &a, ended).await;
}

/// Shows a step to everybody who watches.
fn show(app: &App, key: &str, done: u32, total: u32, step: &str) {
    let job = app.jobs.change(key, |j| {
        (j.done, j.total, j.step) = (done, total, step.into());
    });
    if let Some(job) = job {
        app.publish(Live::Job(job));
    }
}

fn progress(app: &App, key: &str) -> Progress {
    let (app, key) = (app.clone(), key.to_owned());
    Progress::new(move |done, total, step| show(&app, &key, done, total, step))
}

/// Brings the program into the free half of the board and waits for the order to restart.
async fn bring(
    app: &App,
    key: &str,
    a: &Approved,
    order: Order,
    place: Place,
    mut said: oneshot::Receiver<Word>,
) -> Result<Ready, Ended> {
    let fetched = || place.fetched();
    let offer = Offer {
        order: &order,
        board: &a.board,
        no_return_accepted: a.no_return,
        fetched: &fetched,
    };
    let progress = progress(app, key);
    let ready = tokio::select! {
        biased;
        word = &mut said => return Err(stopped(word)),
        ready = a.loader.offer(&a.permit, offer, &progress) => ready?,
    };
    drop(place);
    let Some(job) = app.jobs.get(key) else {
        return Err(Stopped::TooLate.into());
    };
    app.loads.is_ready(&job.id);
    show(app, key, job.total, job.total, "ready");

    let left = LoadWork::of(&job).until.saturating_sub(now_ms());
    let left = Duration::from_millis(left.try_into().unwrap_or(0));
    match timeout(left, said).await {
        Ok(Ok(Word::Restart)) => Ok(ready),
        Ok(word) => Err(stopped(word)),
        Err(_) => Err(Stopped::TooLate.into()),
    }
}

/// Without a word nobody has agreed to anything.
fn stopped(word: Result<Word, oneshot::error::RecvError>) -> Ended {
    match word {
        Ok(Word::Stop(by)) => Ended::stopped(by),
        _ => Stopped::TooLate.into(),
    }
}

async fn put_to_work(app: &App, key: &str, a: &Approved, ready: Ready) -> Ended {
    if let Err(e) = note_restart(app, key, &a.device_name).await {
        tracing::error!("cannot note a restart: {} {}", e.code, e.detail);
        return Ended::not_noted();
    }
    let restarted = match ready.restart(&a.permit).await {
        Ok(restarted) => restarted,
        Err(e) => return e.into(),
    };
    match restarted.finish(&a.permit, &progress(app, key)).await {
        Ok(()) => Ended::done(),
        Err(e) => e.into(),
    }
}

/// From here on nobody can say what the board runs until it says so itself. This has to be
/// on the disk before the order goes out.
async fn note_restart(app: &App, key: &str, name: &str) -> ApiResult<()> {
    let job = app.jobs.change(key, |j| {
        (j.done, j.total, j.step) = (0, 2, "restarting".into());
        LoadWork::change(j, |w| w.restarted = true);
    });
    let job = job.ok_or_else(|| ApiError::not_found("job"))?;
    app.publish(Live::Job(job.clone()));
    let name = name.to_owned();
    app.db
        .run(move |c| {
            let tx = c.transaction()?;
            save_job(&tx, &job)?;
            let detail = json!({ "version": LoadWork::of(&job).number, "job": job.id });
            audit(&tx, &job.actor, "load.restart", &name, detail)?;
            tx.commit()?;
            Ok(())
        })
        .await?;
    Ok(())
}
