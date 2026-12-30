//! Sessions on the screens of panels: who may look, who waits, and the way through the server.

use std::{
    collections::HashMap,
    io,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};

use axum::{
    body::Bytes,
    extract::ws::{CloseFrame, Message, WebSocket},
};
use futures_util::{SinkExt, StreamExt, stream::SplitSink};
use otc_core::ScreenMethod;
use otc_store::{
    Device, Recorded, Role, ScreenCheck, ScreenEnding, ScreenPolicy, ScreenSession, ScreenSettings,
    StoreResult, User, audit, end_screen_session, expire_recordings, new_id, now_ms, open_screens,
    save_screen_check, screen_settings, session_user, start_screen_session,
};
use otc_vnc::{End, Recorder, Session};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt, DuplexStream, duplex, split},
    sync::{Notify, watch},
    time::{interval, timeout},
};
use ts_rs::TS;

use crate::{App, error::ApiResult, jobs::Jobs, live::Live, reach::reach};

/// Everybody who is on a screen or waits for one.
#[derive(Default)]
pub struct Screens {
    seats: Mutex<HashMap<String, Vec<Seat>>>,
    changed: watch::Sender<()>,
}

struct Seat {
    shown: ScreenSeat,
    stop: Arc<Stop>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct ScreenSeat {
    pub id: String,
    pub user: String,
    pub control: bool,
    /// Otherwise it waits for a free place.
    pub active: bool,
    pub since: i64,
}

#[derive(Default)]
struct Stop {
    ending: Mutex<Option<ScreenEnding>>,
    notify: Notify,
}

impl Stop {
    fn now(&self, why: ScreenEnding) {
        self.ending.lock().unwrap().get_or_insert(why);
        self.notify.notify_one();
    }

    fn ending(&self) -> ScreenEnding {
        self.ending.lock().unwrap().unwrap_or(ScreenEnding::Stopped)
    }
}

/// Gives the place to `id` when it is its turn: the panel takes `limit` connections, and
/// only one person may control it. Whoever cannot start yet does not hold up the others.
fn claim(list: &mut [Seat], id: &str, limit: usize) -> bool {
    let active = || list.iter().filter(|s| s.shown.active);
    if active().count() >= limit {
        return false;
    }
    let controlled = active().any(|s| s.shown.control);
    let next = list
        .iter_mut()
        .find(|s| !s.shown.active && !(s.shown.control && controlled));
    match next {
        Some(s) if s.shown.id == id => {
            s.shown.active = true;
            s.shown.since = now_ms();
            true
        }
        _ => false,
    }
}

impl Screens {
    pub fn list(&self, device_id: &str) -> Vec<ScreenSeat> {
        let seats = self.seats.lock().unwrap();
        seats
            .get(device_id)
            .map(|l| l.iter().map(|s| s.shown.clone()).collect())
            .unwrap_or_default()
    }

    /// Ends a session or takes somebody out of the queue. Returns whose it was.
    pub fn stop(&self, device_id: &str, seat: &str, user: &User) -> Option<bool> {
        let seats = self.seats.lock().unwrap();
        let s = seats.get(device_id)?.iter().find(|s| s.shown.id == seat)?;
        let allowed = user.role >= Role::Engineer || s.shown.user == user.username;
        if allowed {
            s.stop.now(ScreenEnding::Stopped);
        }
        Some(allowed)
    }
}

/// A place on a screen or in its queue; leaving happens by dropping it.
struct Place {
    app: App,
    device: String,
    id: String,
    stop: Arc<Stop>,
}

impl Place {
    fn enter(app: &App, device: &str, user: &str, control: bool) -> Self {
        let (id, stop) = (new_id(), Arc::<Stop>::default());
        let shown = ScreenSeat {
            id: id.clone(),
            user: user.into(),
            control,
            active: false,
            since: now_ms(),
        };
        let mut seats = app.screens.seats.lock().unwrap();
        seats.entry(device.into()).or_default().push(Seat {
            shown,
            stop: stop.clone(),
        });
        Self {
            app: app.clone(),
            device: device.into(),
            id,
            stop,
        }
    }

    fn claim(&self, limit: usize) -> bool {
        let mut seats = self.app.screens.seats.lock().unwrap();
        let list = seats.get_mut(&self.device);
        let mine = list.is_some_and(|l| claim(l, &self.id, limit));
        drop(seats);
        if mine {
            self.changed();
        }
        mine
    }

    fn changed(&self) {
        self.app.screens.changed.send_replace(());
        self.app.publish(Live::Screen(self.device.clone()));
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut seats = self.app.screens.seats.lock().unwrap();
        if let Some(list) = seats.get_mut(&self.device) {
            list.retain(|s| s.shown.id != self.id);
            if list.is_empty() {
                seats.remove(&self.device);
            }
        }
        drop(seats);
        self.changed();
    }
}

/// What the library knows about the model, for a device nobody has set up yet.
pub fn defaults(app: &App, d: &Device) -> ScreenSettings {
    let access = app
        .library
        .find(&d.model_id)
        .and_then(|(_, f, _)| f.screen.as_ref());
    ScreenSettings {
        method: access.map_or(ScreenMethod::None, |a| a.method),
        host: String::new(),
        port: access.and_then(|a| a.port),
        url: String::new(),
        seats: access.and_then(|a| a.max_clients).unwrap_or(1).into(),
        has_view_password: false,
        has_control_password: false,
        view_secret: None,
        control_secret: None,
    }
}

pub async fn settings(app: &App, d: &Device) -> ApiResult<ScreenSettings> {
    let id = d.id.clone();
    let own = app.db.run(move |c| screen_settings(c, &id)).await?;
    Ok(own.unwrap_or_else(|| defaults(app, d)))
}

/// First message of the browser.
#[derive(Debug, Deserialize, TS)]
#[ts(export)]
pub struct ScreenRequest {
    pub control: bool,
    #[serde(default)]
    pub reason: String,
}

/// What the browser hears before the picture starts. After `open` only screen data follows.
#[derive(Debug, Serialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum ScreenMessage {
    Waiting {
        seats: Vec<ScreenSeat>,
    },
    Connecting,
    Open {
        session: ScreenSession,
        recorded: bool,
    },
    /// The panel could not be opened.
    Failed {
        check: ScreenCheck,
    },
    /// The server does not allow it.
    Denied {
        code: String,
    },
}

/// Close codes the browser explains to the user.
fn close_code(ending: ScreenEnding) -> u16 {
    match ending {
        ScreenEnding::Left => 1000,
        ScreenEnding::Panel => 4001,
        ScreenEnding::Idle => 4002,
        ScreenEnding::Stopped => 4003,
        ScreenEnding::SignedOut => 4004,
        ScreenEnding::Misuse => 4005,
        ScreenEnding::Interrupted => 4006,
    }
}

async fn tell(socket: &mut WebSocket, m: &ScreenMessage) -> bool {
    match serde_json::to_string(m) {
        Ok(text) => socket.send(Message::Text(text.into())).await.is_ok(),
        Err(_) => false,
    }
}

async fn deny(mut socket: WebSocket, code: &str) {
    tell(&mut socket, &ScreenMessage::Denied { code: code.into() }).await;
    let _ = socket.send(Message::Close(None)).await;
}

/// Finishes when the browser is gone.
async fn gone(socket: &mut WebSocket) {
    while let Some(Ok(_)) = socket.recv().await {}
}

pub async fn serve(app: App, user: User, token: String, device: Device, mut socket: WebSocket) {
    let first = timeout(Duration::from_secs(10), socket.recv()).await;
    let Ok(Some(Ok(Message::Text(text)))) = first else {
        return;
    };
    let Ok(request) = serde_json::from_str::<ScreenRequest>(&text) else {
        return deny(socket, "invalid_request").await;
    };
    let reason: String = request.reason.trim().chars().take(300).collect();
    if request.control && user.role < Role::Operator {
        return deny(socket, "forbidden").await;
    }
    if request.control && reason.is_empty() {
        return deny(socket, "reason_needed").await;
    }
    let settings = match settings(&app, &device).await {
        Ok(s) if s.method == ScreenMethod::Vnc => s,
        Ok(_) => return deny(socket, "no_vnc").await,
        Err(e) => return deny(socket, &e.code).await,
    };

    let mut changed = app.screens.changed.subscribe();
    let place = Place::enter(&app, &device.id, &user.username, request.control);
    let mut announced = false;
    while !place.claim(settings.seats as usize) {
        if !announced {
            announced = true;
            place.changed();
        }
        let seats = app.screens.list(&device.id);
        if !tell(&mut socket, &ScreenMessage::Waiting { seats }).await {
            return;
        }
        tokio::select! {
            _ = changed.changed() => {}
            _ = gone(&mut socket) => return,
            _ = place.stop.notify.notified() => return deny(socket, "stopped").await,
        }
    }

    // Only now that the seat is taken: an update either sees it or is seen here.
    if request.control && app.jobs.is_closed() {
        drop(place);
        return deny(socket, Jobs::UPDATING).await;
    }
    if !tell(&mut socket, &ScreenMessage::Connecting).await {
        return;
    }
    let reached = tokio::select! {
        r = reach(&app, &device, &settings, request.control) => r,
        _ = gone(&mut socket) => return,
    };
    let (panel, info) = match reached {
        Ok((panel, info, check)) => {
            remember(&app, &device.id, check).await;
            (panel, info)
        }
        Err(check) => {
            remember(&app, &device.id, check.clone()).await;
            tell(&mut socket, &ScreenMessage::Failed { check }).await;
            let _ = socket.send(Message::Close(None)).await;
            return;
        }
    };

    let (control, who, name, id, why) = (
        request.control,
        user.username.clone(),
        device.name.clone(),
        device.id.clone(),
        reason,
    );
    let begun = app
        .db
        .run(move |c| {
            let s = start_screen_session(c, &id, &who, control, &why)?;
            let action = if control {
                "screen.control"
            } else {
                "screen.view"
            };
            audit(
                c,
                &who,
                action,
                &name,
                json!({ "id": id, "session": s.id, "reason": why }),
            )?;
            Ok((s, ScreenPolicy::load(c)?))
        })
        .await;
    let (session, policy) = match begun {
        Ok(x) => x,
        Err(e) => {
            tracing::error!("cannot store a screen session: {e}");
            return deny(socket, "internal").await;
        }
    };
    let mut recorder = None;
    if control && policy.record {
        let path = recording(&app, &session.id);
        let made = async {
            tokio::fs::create_dir_all(app.dir.join(FOLDER)).await?;
            Recorder::create(&path, &info).await
        };
        match made.await {
            Ok(r) => recorder = Some(r),
            Err(e) => tracing::error!("cannot record a screen session: {e}"),
        }
    }
    let open = ScreenMessage::Open {
        session: session.clone(),
        recorded: recorder.is_some(),
    };
    let mut ending = ScreenEnding::Left;
    let mut closing = None;
    if tell(&mut socket, &open).await {
        let stop = place.stop.clone();
        let (ours, theirs) = duplex(256 * 1024);
        let work = async {
            let mut ours = ours;
            if otc_vnc::greet(&mut ours, &info).await.is_err() {
                return End::Browser;
            }
            let rules = Session {
                control,
                idle: Duration::from_secs(u64::from(policy.idle_minutes) * 60),
            };
            otc_vnc::relay(
                ours,
                panel,
                rules,
                recorder.as_mut(),
                stop.notify.notified(),
            )
            .await
        };
        let role = if control {
            Role::Operator
        } else {
            Role::Viewer
        };
        let watch = async {
            signed_out(&app, &token, role).await;
            place.stop.now(ScreenEnding::SignedOut);
            std::future::pending::<()>().await;
        };
        let (end, tx) = carry(socket, theirs, work, watch).await;
        ending = match end {
            End::Browser => ScreenEnding::Left,
            End::Panel => ScreenEnding::Panel,
            End::Idle => ScreenEnding::Idle,
            End::Stopped => place.stop.ending(),
            End::Misuse(what) => {
                tracing::warn!("screen session of {} ended: {what}", user.username);
                ScreenEnding::Misuse
            }
        };
        closing = Some(tx);
    }
    let recorded = match recorder {
        Some(r) => {
            r.finish().await;
            measured(recording(&app, &session.id)).await
        }
        None => None,
    };
    let (who, name) = (user.username, device.name);
    let stored = app
        .db
        .run(move |c| {
            end_screen_session(c, &session.id, ending, recorded.as_ref())?;
            if control {
                audit(
                    c,
                    &who,
                    "screen.end",
                    &name,
                    json!({ "session": session.id, "ending": ending }),
                )?;
            }
            Ok(())
        })
        .await;
    if let Err(e) = stored {
        tracing::error!("cannot close a screen session: {e}");
    }
    // Free the panel first, so that a reconnecting browser does not queue behind itself.
    drop(place);
    if let Some(tx) = closing {
        close(tx, ending).await;
    }
}

async fn close(mut tx: SplitSink<WebSocket, Message>, ending: ScreenEnding) {
    let frame = CloseFrame {
        code: close_code(ending),
        reason: "".into(),
    };
    let _ = timeout(Duration::from_secs(5), tx.send(Message::Close(Some(frame)))).await;
}

/// Finishes when the login behind `token` has ended or no longer has `role`.
async fn signed_out(app: &App, token: &str, role: Role) {
    let mut tick = interval(Duration::from_secs(20));
    loop {
        tick.tick().await;
        let token = token.to_string();
        let user = app.db.run(move |c| session_user(c, &token)).await;
        if !matches!(user, Ok(Some(u)) if u.role >= role) {
            return;
        }
    }
}

/// Moves the bytes between a WebSocket and `work`, which holds the other end of `pipe`.
async fn carry<T>(
    socket: WebSocket,
    pipe: DuplexStream,
    work: impl Future<Output = T>,
    watch: impl Future<Output = ()>,
) -> (T, SplitSink<WebSocket, Message>) {
    let (mut tx, mut rx) = socket.split();
    let (mut from_work, mut to_work) = split(pipe);
    let up = async {
        // The browser answers every ping, so a longer silence means that it is gone.
        while let Ok(Some(Ok(m))) = timeout(Duration::from_secs(70), rx.next()).await {
            match m {
                Message::Binary(b) if to_work.write_all(&b).await.is_err() => break,
                Message::Close(_) => break,
                _ => {}
            }
        }
        let _ = to_work.shutdown().await;
        std::future::pending::<()>().await;
    };
    let done = {
        let down = async {
            let mut alive = interval(Duration::from_secs(20));
            let mut buf = vec![0; 64 * 1024];
            loop {
                let m = tokio::select! {
                    n = from_work.read(&mut buf) => match n {
                        Ok(0) | Err(_) => break,
                        Ok(n) => Message::Binary(Bytes::copy_from_slice(&buf[..n])),
                    },
                    _ = alive.tick() => Message::Ping(Bytes::new()),
                };
                if tx.send(m).await.is_err() {
                    break;
                }
            }
        };
        tokio::pin!(work, up, down, watch);
        let mut sent = false;
        let done = loop {
            tokio::select! {
                done = &mut work => break done,
                _ = &mut up => {}
                _ = &mut down, if !sent => sent = true,
                _ = &mut watch => {}
            }
        };
        if !sent {
            // The last picture is still on its way.
            let _ = timeout(Duration::from_secs(5), &mut down).await;
        }
        done
    };
    (done, tx)
}

const FOLDER: &str = "screens";

pub fn recording(app: &App, session: &str) -> PathBuf {
    app.dir.join(FOLDER).join(format!("{session}.vnc"))
}

pub async fn play(app: App, token: String, session: String, speed: f32, socket: WebSocket) {
    let path = recording(&app, &session);
    let (ours, theirs) = duplex(256 * 1024);
    let work = async {
        tokio::select! {
            end = otc_vnc::replay(ours, &path, speed) => match end {
                Ok(End::Browser) => ScreenEnding::Left,
                Ok(_) => ScreenEnding::Panel,
                Err(e) => {
                    tracing::warn!("cannot play {}: {e}", path.display());
                    ScreenEnding::Interrupted
                }
            },
            _ = signed_out(&app, &token, Role::Engineer) => ScreenEnding::SignedOut,
        }
    };
    let (ending, tx) = carry(socket, theirs, work, std::future::pending()).await;
    close(tx, ending).await;
}

pub async fn remember(app: &App, device_id: &str, check: ScreenCheck) {
    let id = device_id.to_string();
    let stored = app.db.run(move |c| save_screen_check(c, &id, &check)).await;
    if let Err(e) = stored {
        tracing::error!("cannot store a screen check: {e}");
    }
    app.publish(Live::Screen(device_id.into()));
}

/// Reads a finished recording, which can be large.
async fn measured(path: PathBuf) -> Option<Recorded> {
    let read = tokio::task::spawn_blocking(move || crate::copies::recorded(&path));
    read.await.ok()?
}

/// Closes sessions that a stopped server left open. Their recordings stay readable.
async fn close_interrupted(app: &App) -> StoreResult<()> {
    for id in app.db.run(|c| open_screens(c)).await? {
        let recorded = measured(recording(app, &id)).await;
        let ending = ScreenEnding::Interrupted;
        app.db
            .run(move |c| end_screen_session(c, &id, ending, recorded.as_ref()))
            .await?;
    }
    Ok(())
}

/// Closes what the last run left open, then deletes old recordings every hour.
pub async fn run(app: App) {
    if let Err(e) = close_interrupted(&app).await {
        tracing::error!("cannot close old screen sessions: {e}");
    }
    let mut tick = interval(Duration::from_secs(3600));
    loop {
        tick.tick().await;
        if let Err(e) = clean(&app).await {
            tracing::error!("old recordings: {} {}", e.code, e.detail);
        }
    }
}

async fn clean(app: &App) -> ApiResult<()> {
    let wanted = app
        .db
        .run(|c| {
            let days = ScreenPolicy::load(c)?.keep_days;
            expire_recordings(c, now_ms() - i64::from(days) * 24 * 3_600_000)
        })
        .await?;
    let mut files = match tokio::fs::read_dir(app.dir.join(FOLDER)).await {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e.into()),
    };
    while let Some(f) = files.next_entry().await? {
        let path = f.path();
        let ours = path.extension().is_some_and(|e| e == "vnc");
        let id = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        if ours && !wanted.iter().any(|w| w == id) {
            tokio::fs::remove_file(&path).await?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_session_that_the_server_left_open_keeps_its_recording() {
        let dir = tempfile::tempdir().unwrap();
        let config = crate::Config {
            dir: dir.path().into(),
            loads: Default::default(),
        };
        let app = App::open_with(config, crate::CardAccess::default()).await;
        let app = app.map_err(|e| e.to_string()).unwrap();
        let made = app.db.run_blocking(|c| {
            c.execute_batch(
                "INSERT INTO area (id, name, created_at) VALUES ('a', 'Fabrika', 1);
                 INSERT INTO device (id, area_id, model_id, name, created_at, updated_at)
                 VALUES ('d', 'a', 'm', 'Panel', 1, 1);",
            )?;
            let with = start_screen_session(c, "d", "ayse", true, "")?;
            Ok((with.id, start_screen_session(c, "d", "ayse", true, "")?.id))
        });
        let (with, without) = made.unwrap();
        std::fs::create_dir_all(dir.path().join(FOLDER)).unwrap();
        std::fs::write(recording(&app, &with), b"abc").unwrap();
        close_interrupted(&app).await.unwrap();
        let stored = |id: String| {
            let get = "SELECT recording, recording_sha256 FROM screen_session
                       WHERE id = ?1 AND ending = 'interrupted'";
            let get = |c: &mut otc_store::Connection| {
                Ok(c.query_row(get, [id], |r| Ok((r.get(0)?, r.get(1)?)))?)
            };
            app.db.run_blocking(get).unwrap()
        };
        let sha256 = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        let seen: (Option<i64>, Option<String>) = stored(with);
        assert_eq!(seen, (Some(3), Some(sha256.into())));
        assert_eq!(stored(without), (None, None));
    }

    fn queue(list: &[(&str, bool)]) -> Vec<Seat> {
        list.iter()
            .map(|(id, control)| Seat {
                shown: ScreenSeat {
                    id: id.to_string(),
                    user: id.to_string(),
                    control: *control,
                    active: false,
                    since: 0,
                },
                stop: Arc::default(),
            })
            .collect()
    }

    #[test]
    fn places_are_given_in_order() {
        let mut q = queue(&[("a", false), ("b", false), ("c", false)]);
        assert!(!claim(&mut q, "b", 1), "a comes first");
        assert!(claim(&mut q, "a", 1));
        assert!(!claim(&mut q, "b", 1), "the panel takes one connection");
        q.remove(0);
        assert!(!claim(&mut q, "c", 1));
        assert!(claim(&mut q, "b", 1));
    }

    #[test]
    fn only_one_person_controls_and_viewers_do_not_wait_for_it() {
        let mut q = queue(&[("a", true), ("b", true), ("c", false)]);
        assert!(claim(&mut q, "a", 3));
        assert!(!claim(&mut q, "b", 3));
        assert!(claim(&mut q, "c", 3));
        q.remove(0);
        assert!(claim(&mut q, "b", 3));
    }
}
