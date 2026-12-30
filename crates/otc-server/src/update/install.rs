//! From the wish to install a release to the start of its setup, and the look back at the
//! next start.

use std::{
    convert::Infallible,
    fs, io,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use otc_core::Severity;
use otc_store::{
    Connection, Event, StoreResult, add_event, audit, devices, now_ms, set_setting, setting,
};
use otc_update::{Check, Refused, Setup, Version};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::{
    io::AsyncWriteExt,
    time::{sleep, sleep_until},
};
use tokio_util::sync::CancellationToken;

use super::{
    Progress, UpdateState, UpdateWait, Work,
    check::{Offer, Signed},
    handover::{CanInstall, Handover},
    net::{Net, next},
    trouble::Trouble,
};
use crate::{
    App,
    error::{ApiError, ApiResult},
    live::Live,
    load, panel_data,
};

const ASKED: &str = "update.asked";
/// The version that is not installed by itself any more, because that has failed once.
const GIVEN_UP: &str = "update.given_up";
/// In the data folder.
const FOLDER: &str = "updates";
/// Stays free beside the setup and a copy of the database: Windows unpacks the setup.
const RESERVE: u64 = 512 << 20;
/// A helper that does not answer may do so after the computer was restarted. After so many
/// nights somebody has to look at it.
const NIGHTS: u32 = 3;
/// How often the page learns how far a download is.
const PROGRESS: Duration = Duration::from_secs(1);
/// Between two looks whether a setup is still open.
const LOOK: Duration = Duration::from_secs(1);

/// The last installation that was asked for. It is written down before the setup begins,
/// because this program does not see how that ends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asked {
    pub from: String,
    pub to: String,
    pub at: i64,
    /// Nobody when it began by itself.
    pub by: Option<String>,
    /// The helper has it, so the next start tells how it went.
    pub handed_over: bool,
    /// Nights in a row in which the helper did not answer.
    #[serde(default)]
    pub nights: u32,
    pub end: Option<End>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct End {
    pub ok: bool,
    pub code: Option<String>,
}

impl Asked {
    pub fn load(c: &Connection) -> StoreResult<Option<Self>> {
        setting(c, ASKED)
    }

    fn save(&self, c: &Connection) -> StoreResult<()> {
        set_setting(c, ASKED, self)
    }

    /// Any other end shows that the helper was there, or that nobody has asked it.
    fn silent_nights(&self) -> u32 {
        let code = self.end.as_ref().and_then(|end| end.code.as_deref());
        match code {
            Some(Trouble::HELPER) => self.nights,
            _ => 0,
        }
    }

    /// Whether `own` is the version that was asked for, or a later one.
    fn is_reached_by(&self, own: &str) -> bool {
        match (own.parse::<Version>(), self.to.parse::<Version>()) {
            (Ok(own), Ok(to)) => own >= to,
            _ => own == self.to,
        }
    }

    fn failed(&mut self, code: &str) {
        self.end = Some(End {
            ok: false,
            code: Some(code.into()),
        });
    }
}

/// Whether an installation of this version has failed before, so that only a person may ask
/// for it again.
pub fn is_given_up(c: &Connection, version: &str) -> StoreResult<bool> {
    let given_up: Option<String> = setting(c, GIVEN_UP)?;
    Ok(given_up.as_deref() == Some(version))
}

fn note_failure(c: &Connection, asked: &Asked, code: &str) -> StoreResult<Event> {
    set_setting(c, GIVEN_UP, &asked.to)?;
    let data = json!({ "from": asked.from, "to": asked.to, "error": code });
    add_event(c, None, "update.failed", Severity::Warning, data)
}

pub fn setup_folder(app: &App) -> PathBuf {
    let dir = app.dir.join(FOLDER);
    // The helper works in another folder than this server.
    std::path::absolute(&dir).unwrap_or(dir)
}

/// Whether the setup lies there already. Its content is looked at before it is used.
pub fn is_there(dir: &Path, setup: &Setup) -> bool {
    fs::metadata(dir.join(&setup.name)).is_ok_and(|m| m.is_file() && m.len() == setup.size)
}

/// Removes earlier setups and what is left of a download.
fn tidy(dir: &Path, keep: Option<&str>) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = entry.file_name();
        let name = name.to_str().unwrap_or_default();
        let is_ours = name.starts_with("OTCenter-")
            && (name.ends_with("-setup.exe") || name.ends_with("-setup.exe.part"));
        if is_ours && Some(name) != keep {
            // Whoever still has it open gets another chance at the next start.
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// The first thing after a start: how did the installation go that was asked for before it?
pub async fn look_back(app: &App) -> StoreResult<()> {
    if let Some(asked) = tell(app, None).await? {
        let app = app.clone();
        tokio::spawn(async move {
            // A setup that works stops this server before its own end.
            while app.updates.access.installer.is_at_work() {
                sleep(LOOK).await;
            }
            if let Err(e) = tell(&app, Some(asked)).await {
                tracing::error!("cannot tell how the last update went: {e}");
            }
        });
    }
    let at = app.updates.repository.clone();
    let seen = app.db.run(|c| super::check::Seen::load(c)).await?;
    let offer = at.and_then(|at| seen.offer(&app.updates.access, &at));
    let keep = offer.and_then(|o| o.signed).map(|s| s.manifest.setup.name);
    tidy(&setup_folder(app), keep.as_deref());
    Ok(())
}

/// Tells how it went. As long as the setup is at work nobody knows that: after a crash Windows
/// may start this server once more right in the middle of it. Then it returns what was asked
/// for, and nothing is told before that setup has `ended`.
async fn tell(app: &App, ended: Option<Asked>) -> StoreResult<Option<Asked>> {
    let own = app.updates.access.version.clone();
    let is_at_work = ended.is_none() && app.updates.access.installer.is_at_work();
    let told = app.db.run(move |c| {
        let tx = c.transaction()?;
        let asked = Asked::load(&tx)?;
        // Somebody may have asked for another one meanwhile.
        let Some(mut asked) = asked.filter(|now| ended.is_none_or(|before| before == *now)) else {
            return Ok((None, None));
        };
        let is_open = asked.handed_over && asked.end.is_none() && !asked.is_reached_by(&own);
        if is_at_work && is_open {
            return Ok((None, Some(asked)));
        }
        let event = conclude(&tx, &mut asked, &own)?;
        asked.save(&tx)?;
        tx.commit()?;
        Ok((event, None))
    });
    let (event, waits) = told.await?;
    if let Some(event) = event {
        app.publish(Live::Event(event));
        app.publish(Live::Update);
    }
    Ok(waits)
}

fn conclude(c: &Connection, asked: &mut Asked, own: &str) -> StoreResult<Option<Event>> {
    let is_there = asked.is_reached_by(own);
    let was_done = matches!(&asked.end, Some(end) if end.ok);
    if was_done && !is_there {
        // The setup or a person has gone back to an earlier program. Without this the next
        // night would bring the same version again, and then every night.
        asked.from = own.into();
        asked.failed(Trouble::NOT_INSTALLED);
        return note_failure(c, asked, Trouble::NOT_INSTALLED).map(Some);
    }
    // Also after a failure: the setup may have taken longer than anybody waited.
    if is_there && !was_done {
        asked.end = Some(End {
            ok: true,
            code: None,
        });
        set_setting(c, GIVEN_UP, &None::<String>)?;
        let data = json!({ "from": asked.from, "to": own });
        return add_event(c, None, "update.done", Severity::Info, data).map(Some);
    }
    if asked.end.is_some() {
        return Ok(None);
    }
    if !asked.handed_over {
        // Nothing has been changed. Whoever wanted it sees that and can ask again.
        asked.failed(Trouble::INTERRUPTED);
        return Ok(None);
    }
    asked.failed(Trouble::NOT_INSTALLED);
    note_failure(c, asked, Trouble::NOT_INSTALLED).map(Some)
}

/// Everything that one installation needs to know.
struct Order {
    asked: Asked,
    signed: Signed,
    url: String,
    /// When an installation that began by itself gives up.
    until: Option<Instant>,
    /// Why the one before ended, so that a trouble that stays is not told every night.
    before: Option<String>,
    stop: CancellationToken,
}

/// Begins to install this version. `by` is the person who wants that; without one it begins
/// by itself and has time `until` then. When an installation is going on already, that one
/// stays.
pub async fn install(
    app: &App,
    version: &str,
    by: Option<&str>,
    until: Option<Instant>,
) -> ApiResult<()> {
    if app.updates.now.lock().unwrap().work.is_some() {
        return Ok(());
    }
    let refused = match super::can_install(app).await {
        CanInstall::Yes => None,
        CanInstall::NoKey => Some("update_no_key"),
        CanInstall::ByHand => Some("update_by_hand"),
        CanInstall::NoHelper => Some("update_no_helper"),
        CanInstall::NotWindows => Some("update_not_windows"),
    };
    if let Some(code) = refused {
        return Err(ApiError::conflict(code));
    }
    let offer = super::offer(app).await?;
    let offer = offer.filter(|o| o.version.to_string() == version);
    let Some(Offer {
        signed: Some(signed),
        url,
        ..
    }) = offer
    else {
        return Err(ApiError::conflict("update_other_version"));
    };
    let asked = Asked {
        from: app.updates.access.version.clone(),
        to: version.into(),
        at: now_ms(),
        by: by.map(Into::into),
        handed_over: false,
        nights: 0,
        end: None,
    };
    let app = app.clone();
    // On its own: a browser that goes away must not leave the place taken.
    let begun = tokio::spawn(async move {
        let stop = CancellationToken::new();
        {
            let mut now = app.updates.now.lock().unwrap();
            if now.work.is_some() {
                return Ok(());
            }
            now.work = Some(Work {
                progress: Progress {
                    state: UpdateState::Downloading,
                    done: 0,
                    total: signed.manifest.setup.size,
                    waits_for: vec![],
                },
                is_automatic: asked.by.is_none(),
                stop: stop.clone(),
            });
        }
        let mut new = asked;
        let stored = app.db.run(move |c| {
            let tx = c.transaction()?;
            let before = Asked::load(&tx)?.filter(|b| b.to == new.to);
            new.nights = before.as_ref().map_or(0, Asked::silent_nights);
            new.save(&tx)?;
            if let Some(by) = &new.by {
                let detail = json!({ "from": new.from });
                audit(&tx, by, "update.install", &new.to, detail)?;
            }
            tx.commit()?;
            Ok((new, before.and_then(|b| b.end?.code)))
        });
        let (asked, before) = match stored.await {
            Ok(stored) => stored,
            Err(e) => {
                app.updates.now.lock().unwrap().work = None;
                return Err(e.into());
            }
        };
        app.publish(Live::Update);
        tokio::spawn(carry_out(
            app,
            Order {
                asked,
                signed,
                url,
                until,
                before,
                stop,
            },
        ));
        Ok(())
    });
    begun.await.map_err(ApiError::internal)?
}

/// Ends a download or the waiting. Once the setup runs nobody can stop it.
pub async fn stop(app: &App, by: &str) -> ApiResult<()> {
    {
        let now = app.updates.now.lock().unwrap();
        match &now.work {
            // It has just ended by itself.
            None => return Ok(()),
            Some(work) if work.progress.state == UpdateState::Installing => {
                return Err(ApiError::conflict("update_too_late"));
            }
            Some(work) => work.stop.cancel(),
        }
    }
    let by = by.to_owned();
    let noted = app
        .db
        .run(move |c| audit(c, &by, "update.stop", "", json!({})));
    Ok(noted.await?)
}

async fn carry_out(app: App, mut order: Order) {
    let Err(mut trouble) = steps(&app, &mut order).await;
    // Whoever asks by hand sees at once that there was no answer.
    if trouble.code == Trouble::HELPER && order.asked.by.is_none() {
        order.asked.nights += 1;
        if order.asked.nights > NIGHTS {
            trouble.code = Trouble::HELPER_GONE;
        }
    }
    let Trouble { code, text } = &trouble;
    let (asked, is_passing) = (&mut order.asked, trouble.is_passing());
    if !is_passing {
        tracing::warn!("OTCenter {} is not installed: {code}: {text}", asked.to);
    } else if order.before.as_deref() != Some(*code) {
        tracing::info!("OTCenter {} is not installed now: {code}: {text}", asked.to);
    }
    asked.failed(code);
    let (asked, code) = (asked.clone(), *code);
    let stored = app.db.run(move |c| {
        let tx = c.transaction()?;
        asked.save(&tx)?;
        let event = (!is_passing).then(|| note_failure(&tx, &asked, code));
        let event = event.transpose()?;
        tx.commit()?;
        Ok(event)
    });
    match stored.await {
        Ok(Some(event)) => app.publish(Live::Event(event)),
        Ok(None) => {}
        Err(e) => tracing::error!("cannot store how the installation ended: {e}"),
    }
    app.jobs.open();
    app.updates.now.lock().unwrap().work = None;
    app.publish(Live::Update);
}

/// An installation that works ends this program, so there is only an end that went wrong.
async fn steps(app: &App, order: &mut Order) -> Result<Infallible, Trouble> {
    let setup = &order.signed.manifest.setup;
    let file = download(app, &order.url, setup, order.until, &order.stop).await?;
    quiet(app, order.until, &order.stop).await?;
    // The file can have been here for days, and work that was waited for needs room as well.
    has_room(app, 0)?;
    let backups: Option<String> = app.db.run(|c| setting(c, "storage")).await?;
    let data = std::path::absolute(&app.dir).unwrap_or_else(|_| app.dir.clone());
    let handover = Handover {
        backups: backups.map_or_else(|| data.join("backups"), Into::into),
        data,
        manifest: order.signed.raw.clone(),
        signature: order.signed.signature.clone(),
        file,
    };
    // Before the helper has it: from then on this program can end at any moment.
    order.asked.handed_over = true;
    let asked = order.asked.clone();
    app.db.run(move |c| asked.save(c)).await?;
    tracing::info!("the setup of OTCenter {} begins", order.asked.to);
    app.updates.access.installer.start(&handover).await?;
    sleep(app.updates.access.pace.restart).await;
    Err(Trouble::new(
        Trouble::NO_RESTART,
        "the setup has begun, but it has not stopped this server",
    ))
}

/// Waits until nothing runs that must not be interrupted. After that nobody can stop it, and
/// nothing new begins until [`carry_out`] ends.
async fn quiet(app: &App, until: Option<Instant>, stop: &CancellationToken) -> Result<(), Trouble> {
    let give_up = || Trouble::new(Trouble::WAITED, "important work did not end in time");
    let mut shown = None;
    loop {
        let mut waits_for = busy(app).await?;
        if waits_for.is_empty() {
            // Something can have begun since the look.
            app.jobs.close();
            waits_for = busy(app).await?;
        }
        if !waits_for.is_empty() {
            app.jobs.open();
        }
        if until.is_some_and(|until| Instant::now() > until) {
            return Err(give_up());
        }
        {
            let mut now = app.updates.now.lock().unwrap();
            let work = now.work.as_mut().filter(|_| !stop.is_cancelled());
            let work = work.ok_or_else(stopped)?;
            work.progress.waits_for.clone_from(&waits_for);
            work.progress.state = match waits_for.is_empty() {
                true => UpdateState::Installing,
                false => UpdateState::Waiting,
            };
        }
        let is_quiet = waits_for.is_empty();
        if shown.replace(waits_for.clone()) != Some(waits_for) {
            app.publish(Live::Update);
        }
        if is_quiet {
            return Ok(());
        }
        tokio::select! {
            () = stop.cancelled() => return Err(stopped()),
            () = sleep(app.updates.access.pace.look) => {}
        }
    }
}

fn stopped() -> Trouble {
    Trouble::new(Trouble::STOPPED, "somebody has stopped it")
}

/// What an update must not interrupt. A second copy is not among it: it stops with the server
/// and goes on at the next start where it was.
async fn busy(app: &App) -> ApiResult<Vec<UpdateWait>> {
    let ids = app.db.run(|c| {
        let list = devices(c)?;
        Ok(list.into_iter().map(|d| d.id).collect::<Vec<_>>())
    });
    let ids = ids.await?;
    let any = |test: &dyn Fn(&str) -> bool| ids.iter().any(|id| test(id));
    let jobs = &app.jobs;
    let has_job = |id: &str| jobs.is_active(id) || jobs.is_active(&panel_data::key_of(id));
    let is_controlled = |id: &str| {
        let seats = app.screens.list(id);
        seats.iter().any(|s| s.active && s.control)
    };
    let found = [
        (
            UpdateWait::Job,
            app.copies.restores.is_running() || any(&has_job),
        ),
        (UpdateWait::Card, any(&|id| jobs.has_card_work(id))),
        (UpdateWait::Screen, any(&is_controlled)),
        (UpdateWait::Load, any(&|id| load::idle(app, id).is_err())),
    ];
    let found = found.into_iter().filter(|(_, is_there)| *is_there);
    Ok(found.map(|(what, _)| what).collect())
}

/// Whether an update has the room that it needs beside `more` bytes. A new version copies the
/// database before it changes its form, and without that copy there is no way back.
fn has_room(app: &App, more: u64) -> Result<(), Trouble> {
    let size = |name| fs::metadata(app.dir.join(name)).map_or(0, |about| about.len());
    let needed = more + RESERVE + size("otcenter.db") + size("otcenter.db-wal");
    match (app.updates.access.room)(&app.dir) {
        Some((free, _)) if free < needed => {
            let (needed, free) = (needed >> 20, free >> 20);
            let text = format!("{needed} MB are needed, {free} MB are free");
            Err(Trouble::new(Trouble::NO_ROOM, text))
        }
        _ => Ok(()),
    }
}

/// Brings the setup into the data folder, unless it lies there already. Without a person, who
/// could stop it, a slow download must not go on after `until`.
async fn download(
    app: &App,
    url: &str,
    setup: &Setup,
    until: Option<Instant>,
    stop: &CancellationToken,
) -> Result<PathBuf, Trouble> {
    let disk = |e: io::Error| Trouble::disk(&e);
    let (dir, wanted) = (setup_folder(app), setup.clone());
    let found = tokio::task::spawn_blocking(move || {
        fs::create_dir_all(&dir)?;
        tidy(&dir, Some(&wanted.name));
        let file = dir.join(&wanted.name);
        let is_good = is_there(&dir, &wanted) && is_whole(&file, &wanted)?;
        Ok((dir, file, is_good))
    });
    let found = found
        .await
        .map_err(|e| Trouble::new(Trouble::INTERNAL, e.to_string()))?;
    let (dir, file, is_good) = found.map_err(disk)?;
    if is_good {
        return Ok(file);
    }
    has_room(app, setup.size)?;
    let part = dir.join(format!("{}.part", setup.name));
    let received = tokio::select! {
        () = stop.cancelled() => Err(stopped()),
        () = sleep_until(until.unwrap_or_else(Instant::now).into()), if until.is_some() => {
            Err(Trouble::new(Trouble::UNREACHABLE, "the download did not end in time"))
        }
        received = receive(app, url, setup, &part) => received,
    };
    let kept = match received {
        Ok(()) => tokio::fs::rename(&part, &file).await.map_err(disk),
        failed => failed,
    };
    if kept.is_err() {
        let _ = tokio::fs::remove_file(&part).await;
    }
    kept.map(|()| file)
}

async fn receive(app: &App, url: &str, setup: &Setup, part: &Path) -> Result<(), Trouble> {
    let disk = |e: io::Error| Trouble::disk(&e);
    let access = &app.updates.access;
    let net = Net::new(&access.api, &access.version, access.pace.silence)?;
    let mut response = net.large(net.file(url)?).await?;
    if response.content_length().is_some_and(|n| n != setup.size) {
        return Err(Refused::File("it has another size").into());
    }
    let mut out = tokio::fs::File::create(part).await.map_err(disk)?;
    let (mut check, mut done, mut told) = (Check::new(setup), 0, Instant::now());
    while let Some(piece) = next(&mut response).await? {
        check.take(&piece)?;
        out.write_all(&piece).await.map_err(disk)?;
        done += piece.len() as u64;
        if let Some(work) = &mut app.updates.now.lock().unwrap().work {
            work.progress.done = done;
        }
        if told.elapsed() > PROGRESS {
            told = Instant::now();
            app.publish(Live::Update);
        }
    }
    check.finish()?;
    out.flush().await.map_err(disk)?;
    out.sync_all().await.map_err(disk)
}

fn is_whole(file: &Path, setup: &Setup) -> io::Result<bool> {
    let mut check = Check::new(setup);
    let mut file = fs::File::open(file)?;
    let mut piece = vec![0; 1 << 20];
    loop {
        match io::Read::read(&mut file, &mut piece)? {
            0 => return Ok(check.finish().is_ok()),
            n if check.take(&piece[..n]).is_err() => return Ok(false),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(handed_over: bool) -> Asked {
        Asked {
            from: "0.1.0".into(),
            to: "0.2.0".into(),
            at: 1,
            by: Some("admin".into()),
            handed_over,
            nights: 0,
            end: None,
        }
    }

    /// What the start of the program `own` makes of it: the kind of the event, and the end.
    fn start(asked: &mut Asked, own: &str) -> (Option<String>, Option<End>) {
        let dir = tempfile::tempdir().unwrap();
        let db = otc_store::Db::open(&dir.path().join("t.db")).unwrap();
        let event = db.run_blocking(|c| conclude(c, asked, own)).unwrap();
        (event.map(|e| e.kind), asked.end.clone())
    }

    #[test]
    fn the_next_start_tells_once_how_it_went() {
        let ok = Some(End {
            ok: true,
            code: None,
        });
        let failed = |code: &str| {
            Some(End {
                ok: false,
                code: Some(code.into()),
            })
        };
        let mut new = asked(true);
        assert_eq!(
            start(&mut new, "0.2.0"),
            (Some("update.done".into()), ok.clone())
        );
        assert_eq!(start(&mut new, "0.2.0"), (None, ok.clone()));
        // It was there and somebody has gone back, by hand or because it ended while starting.
        let not_installed = failed(Trouble::NOT_INSTALLED);
        assert_eq!(
            start(&mut new, "0.1.5"),
            (Some("update.failed".into()), not_installed.clone())
        );
        assert_eq!(new.from, "0.1.5");
        assert_eq!(start(&mut new, "0.1.5"), (None, not_installed));
        assert_eq!(
            start(&mut new, "0.2.0"),
            (Some("update.done".into()), ok.clone())
        );

        // Went back, or never began.
        let mut old = asked(true);
        let not_installed = failed(Trouble::NOT_INSTALLED);
        assert_eq!(
            start(&mut old, "0.1.0"),
            (Some("update.failed".into()), not_installed.clone())
        );
        assert_eq!(start(&mut old, "0.1.0"), (None, not_installed));
        // Somebody has installed it by hand afterwards, or even a later one.
        assert_eq!(
            start(&mut old, "0.10.0"),
            (Some("update.done".into()), ok.clone())
        );

        // The computer was restarted while it was still waiting.
        let mut waiting = asked(false);
        let interrupted = failed(Trouble::INTERRUPTED);
        assert_eq!(start(&mut waiting, "0.1.0"), (None, interrupted));
    }

    /// Two hours are too long for a test, so the time is over from the beginning.
    #[tokio::test]
    async fn an_automatic_installation_does_not_begin_too_late() {
        let dir = tempfile::tempdir().unwrap();
        let config = crate::Config {
            dir: dir.path().into(),
            loads: crate::LoadPace::default(),
        };
        let app = App::open(config).await.unwrap();
        let over = Instant::now();
        sleep(Duration::from_millis(20)).await;
        let ended = quiet(&app, Some(over), &CancellationToken::new()).await;
        let trouble = ended.unwrap_err();
        assert_eq!(trouble.code, Trouble::WAITED);
        assert!(trouble.is_passing());
    }

    /// Somebody who sends one byte now and then would otherwise hold up all later ones.
    #[tokio::test]
    async fn an_automatic_download_does_not_go_on_for_ever() {
        let silent = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let api = format!("http://{}", silent.local_addr().unwrap());
        let url = format!("{api}/OTCenter-0.2.0-setup.exe");
        let dir = tempfile::tempdir().unwrap();
        let config = crate::Config {
            dir: dir.path().into(),
            loads: crate::LoadPace::default(),
        };
        let access = crate::UpdateAccess {
            api,
            room: |_| None,
            ..crate::UpdateAccess::nowhere()
        };
        let cards = crate::CardAccess::default();
        let app = App::open_from(config, cards, access).await.unwrap();
        let setup = Setup {
            name: "OTCenter-0.2.0-setup.exe".into(),
            size: 1,
            sha256: [0; 32],
        };
        let until = Some(Instant::now() + Duration::from_millis(100));
        let ended = download(&app, &url, &setup, until, &CancellationToken::new()).await;
        let trouble = ended.unwrap_err();
        assert_eq!(trouble.code, Trouble::UNREACHABLE);
        assert!(trouble.text.contains("in time"), "{}", trouble.text);
        assert_eq!(fs::read_dir(setup_folder(&app)).unwrap().count(), 0);
    }

    #[test]
    fn only_our_own_leftovers_are_removed() {
        let dir = tempfile::tempdir().unwrap();
        let names = [
            "OTCenter-0.2.0-setup.exe",
            "OTCenter-0.1.9-setup.exe",
            "OTCenter-0.2.0-setup.exe.part",
            "notes.txt",
            "other-setup.exe",
        ];
        for name in names {
            fs::write(dir.path().join(name), "x").unwrap();
        }
        tidy(dir.path(), Some(names[0]));
        let left = |name: &str| dir.path().join(name).exists();
        assert_eq!(names.map(left), [true, false, false, true, true]);
        tidy(&dir.path().join("missing"), None);
    }
}
