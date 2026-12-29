//! Follows project folders that the server itself can reach.

use std::{
    collections::HashMap,
    path::Path,
    time::{Duration, Instant},
};

use otc_core::folder::{Rest, Settling, is_in_use, locate, scan};
use otc_store::{Reason, StoreError, Watch, WatchState, set_watch_state, watches};

use crate::{App, error::ApiResult, history::Original, live::Live};

/// How long a folder must stay untouched before it is stored.
pub const QUIET: Duration = Duration::from_secs(60);

const ERROR_PAUSE: Duration = Duration::from_secs(300);

pub async fn run(app: App) {
    let mut tick = tokio::time::interval(Duration::from_secs(15));
    let mut settling: HashMap<String, Settling> = HashMap::new();
    // Reading thousands of files again every few seconds would not cure an error.
    let mut paused: HashMap<String, Instant> = HashMap::new();
    loop {
        tick.tick().await;
        let list = match app.db.run(|c| watches(c)).await {
            Ok(list) => list,
            Err(e) => {
                tracing::error!("cannot read the watched folders: {e}");
                continue;
            }
        };
        settling.retain(|id, _| list.iter().any(|w| w.id == *id));
        paused.retain(|_, until| *until > Instant::now());
        for w in list.into_iter().filter(|w| w.bridge_id.is_none()) {
            if paused.contains_key(&w.id) {
                continue;
            }
            let state = settling.entry(w.id.clone()).or_default();
            if let Err(e) = visit(&app, &w, state, QUIET).await {
                tracing::warn!("watched folder {}: {} {}", w.path, e.code, e.detail);
                let detail = if e.detail.is_empty() {
                    &e.code
                } else {
                    &e.detail
                };
                let _ = report(&app, &w, WatchState::Error, detail, false).await;
                paused.insert(w.id.clone(), Instant::now() + ERROR_PAUSE);
            }
        }
    }
}

/// Shows the state in the interface, but only when it differs from what is shown.
pub async fn report(
    app: &App,
    w: &Watch,
    state: WatchState,
    detail: &str,
    changed: bool,
) -> ApiResult<()> {
    let is_new = changed || state != w.state || detail != w.detail;
    let (id, detail) = (w.id.clone(), detail.to_string());
    app.db
        .run(move |c| set_watch_state(c, &id, state, &detail, changed))
        .await?;
    if is_new {
        app.publish(Live::History(w.device_id.clone()));
    }
    Ok(())
}

/// Looks at one folder and stores it when it changed and has come to rest.
pub async fn visit(app: &App, w: &Watch, state: &mut Settling, quiet: Duration) -> ApiResult<()> {
    let look = |w: &Watch| {
        let (path, pattern) = (w.path.clone(), w.pattern.clone());
        tokio::task::spawn_blocking(move || scan(Path::new(&path), &pattern))
    };
    let found = match look(w).await.map_err(|_| StoreError::Task)? {
        Ok(found) if found.is_empty() => {
            return report(app, w, WatchState::Error, "empty", false).await;
        }
        Ok(found) => found,
        Err(e) => return report(app, w, WatchState::Error, &e.to_string(), false).await,
    };
    match state.observe(&found, Instant::now(), quiet) {
        Rest::Unchanged => return report(app, w, WatchState::Ok, "", false).await,
        Rest::Moving => return report(app, w, WatchState::Waiting, "", false).await,
        Rest::Ready => {}
    }
    let archive = app.archive().await?;
    let (root, prefix, files) = (w.path.clone(), w.prefix.clone(), found.clone());
    let stored = tokio::task::spawn_blocking(move || {
        files
            .iter()
            .map(|f| {
                let (sha256, size) = archive.blobs.put_file(&locate(Path::new(&root), f))?;
                Ok(Original {
                    path: format!("{prefix}/{}", f.path),
                    class: None,
                    sha256,
                    size,
                })
            })
            .collect::<Result<Vec<_>, StoreError>>()
    })
    .await
    .map_err(|_| StoreError::Task)?;
    let originals = match stored {
        Ok(list) => list,
        Err(StoreError::Io(e)) if is_in_use(&e) => {
            return report(app, w, WatchState::Waiting, "in_use", false).await;
        }
        Err(e) => return Err(e.into()),
    };
    // Someone may have saved while the files were being copied.
    if look(w).await.map_err(|_| StoreError::Task)?.ok().as_ref() != Some(&found) {
        return report(app, w, WatchState::Waiting, "", false).await;
    }
    let version = app
        .record_project(
            &w.device_id,
            Some(&w.prefix),
            originals,
            Reason::Folder,
            String::new(),
            String::new(),
        )
        .await?;
    state.taken(found);
    report(app, w, WatchState::Ok, "", version.is_some()).await
}
