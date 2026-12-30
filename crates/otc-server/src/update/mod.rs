//! New versions of OTCenter: asks GitHub once a day, downloads the setup when somebody wants
//! it, and lets the helper run it. The rules for people are in `docs/guncelleme.md`.

mod check;
mod handover;
mod install;
mod net;
mod trouble;

use std::{
    path::Path,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use jiff::ZonedDateTime;
use otc_store::{audit, set_setting, setting};
use otc_update::Key;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::sync::Notify;
use tokio_util::sync::CancellationToken;
use ts_rs::TS;

use crate::{
    App,
    error::{ApiError, ApiResult},
    live::Live,
    schedule::last_daily,
};

pub use check::check;
use check::{Offer, Seen};
pub use handover::{CanInstall, Handover, Installer};
use install::Asked;
pub use install::{install, look_back, stop};
pub use trouble::Trouble;

/// The only address that is ever asked by itself.
const API: &str = "https://api.github.com";
const SETTINGS: &str = "update";
/// How long after its time an automatic installation may still begin.
const LATEST: Duration = Duration::from_secs(2 * 3600);

/// What an update needs from outside. The default is the real thing; tests bring their own.
pub struct UpdateAccess {
    /// `https://github.com/<owner>/<name>`, or empty while nobody has named it.
    pub repository: String,
    pub api: String,
    /// The version of this program.
    pub version: String,
    pub keys: Vec<Key>,
    pub installer: Arc<dyn Installer>,
    /// Free and total bytes of the disk below a folder.
    pub room: fn(&Path) -> Option<(u64, u64)>,
    pub pace: UpdatePace,
}

#[derive(Debug, Clone)]
pub struct UpdatePace {
    /// The first look comes at a moment between these two after the start.
    pub first: [Duration; 2],
    /// The next ones come at a moment between these two after the last.
    pub daily: [Duration; 2],
    /// Between two looks that people ask for.
    pub again: Duration,
    /// How long the other side may say nothing.
    pub silence: Duration,
    /// Between two looks at the settings, and at the work that has to end first.
    pub look: Duration,
    /// How long the setup may take until it stops this server.
    pub restart: Duration,
}

impl Default for UpdateAccess {
    fn default() -> Self {
        Self {
            repository: env!("CARGO_PKG_REPOSITORY").into(),
            api: API.into(),
            version: env!("CARGO_PKG_VERSION").into(),
            keys: otc_update::built_in(),
            installer: Arc::new(handover::Helper::default()),
            room: crate::copies::room,
            pace: UpdatePace::default(),
        }
    }
}

impl Default for UpdatePace {
    fn default() -> Self {
        let minutes = |n: u64| Duration::from_secs(n * 60);
        Self {
            first: [minutes(2), minutes(10)],
            // Not all plants at the same moment.
            daily: [minutes(23 * 60), minutes(25 * 60)],
            again: minutes(1),
            silence: Duration::from_secs(30),
            look: Duration::from_secs(10),
            restart: minutes(15),
        }
    }
}

impl UpdateAccess {
    /// Asks nobody. For tests and for commands that are no server.
    pub fn nowhere() -> Self {
        Self {
            repository: String::new(),
            ..Self::default()
        }
    }

    /// Changes with everything that decides which releases are taken.
    fn identity(&self) -> String {
        format!("{} with {} keys", self.version, self.keys.len())
    }
}

/// Where the releases are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repository {
    owner: String,
    name: String,
}

impl Repository {
    fn of(url: &str) -> Option<Self> {
        let path = url.trim().strip_prefix("https://github.com/")?;
        let path = path.trim_end_matches('/');
        let (owner, name) = path.strip_suffix(".git").unwrap_or(path).split_once('/')?;
        let fits = |text: &str| {
            let is_plain = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.');
            text.bytes().all(is_plain) && !text.bytes().all(|b| b == b'.')
        };
        (fits(owner) && fits(name)).then(|| Self {
            owner: owner.into(),
            name: name.into(),
        })
    }

    pub fn url(&self) -> String {
        format!("https://github.com/{}/{}", self.owner, self.name)
    }

    /// Made here and not taken from the answer: people click on it.
    fn page(&self, tag: &str) -> String {
        format!("{}/releases/tag/{tag}", self.url())
    }

    fn newest(&self) -> String {
        format!("/repos/{}/{}/releases/latest", self.owner, self.name)
    }
}

pub struct Updates {
    pub access: UpdateAccess,
    pub repository: Option<Repository>,
    now: Mutex<Now>,
    /// Somebody has switched the daily look on.
    switched_on: Notify,
}

/// What is going on in this moment. The database knows what stays.
#[derive(Default)]
struct Now {
    is_checking: bool,
    /// The last look that began.
    asked_at: Option<Instant>,
    work: Option<Work>,
}

/// An installation on its way.
struct Work {
    progress: Progress,
    is_automatic: bool,
    stop: CancellationToken,
}

/// The part of it that people see.
#[derive(Clone)]
struct Progress {
    state: UpdateState,
    done: u64,
    total: u64,
    waits_for: Vec<UpdateWait>,
}

impl Updates {
    pub fn new(access: UpdateAccess) -> Self {
        Self {
            repository: Repository::of(&access.repository),
            access,
            now: Mutex::default(),
            switched_on: Notify::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UpdateSettings {
    /// Whether GitHub is asked once a day.
    pub checks: bool,
    /// Whether a new version is installed without a person.
    pub installs: bool,
    /// When that happens: `HH:MM`, local time of the server.
    pub install_at: String,
}

impl Default for UpdateSettings {
    fn default() -> Self {
        Self {
            checks: true,
            installs: false,
            install_at: "03:30".into(),
        }
    }
}

impl UpdateSettings {
    /// Minutes since midnight.
    fn minutes(&self) -> Option<u16> {
        let (hours, minutes) = self.install_at.split_once(':')?;
        let number = |text: &str, end: u16| {
            let is_plain = text.len() == 2 && text.bytes().all(|b| b.is_ascii_digit());
            text.parse::<u16>().ok().filter(|n| is_plain && *n < end)
        };
        Some(number(hours, 24)? * 60 + number(minutes, 60)?)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum UpdateState {
    Idle,
    Checking,
    Downloading,
    /// The setup lies here already. Nothing happens until somebody wants it.
    Ready,
    /// The setup is here and important work has to end first, see `waits_for`.
    Waiting,
    /// The setup is about to stop this server. Nobody can stop it any more.
    Installing,
}

/// Work that an update does not interrupt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum UpdateWait {
    /// A backup, files of a panel, or bringing an installation back.
    Job,
    Card,
    /// Somebody controls the screen of a panel.
    Screen,
    /// A program is being loaded into a board.
    Load,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UpdateFailure {
    /// Translated like the code of an error.
    pub code: String,
    pub at: i64,
}

#[derive(Debug, Clone, Default, Serialize, TS)]
#[ts(export)]
pub struct UpdateNotes {
    pub tr: Vec<String>,
    pub en: Vec<String>,
}

/// A release that is newer than this program.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct UpdateFound {
    pub version: String,
    /// Such as `2027-01-15`; can be empty.
    pub released: String,
    /// Page of the release on GitHub.
    pub page: String,
    /// Empty when this program knows no key, because then nobody vouches for them.
    pub notes: UpdateNotes,
    /// Bytes to download.
    pub size: u64,
}

/// The last installation that was asked for and has ended.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct UpdateLast {
    pub from: String,
    pub to: String,
    pub at: i64,
    pub ok: bool,
    /// Why it was not installed, translated like the code of an error.
    pub code: Option<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct Update {
    /// Whether this program knows where its releases are.
    pub can_check: bool,
    pub can_install: CanInstall,
    pub checks: bool,
    pub installs: bool,
    pub install_at: String,
    /// When GitHub answered last.
    pub checked_at: Option<i64>,
    /// It answered that nothing has been released yet.
    pub nothing_yet: bool,
    /// The last look, when it failed. The one before may still be shown in `found`.
    pub failed: Option<UpdateFailure>,
    pub found: Option<UpdateFound>,
    pub state: UpdateState,
    /// Bytes while it is downloading.
    pub done: u64,
    pub total: u64,
    pub waits_for: Vec<UpdateWait>,
    pub last: Option<UpdateLast>,
}

async fn can_install(app: &App) -> CanInstall {
    let access = &app.updates.access;
    match access.installer.readiness().await {
        // Without a key nothing else would help either.
        _ if access.keys.is_empty() => CanInstall::NoKey,
        other => other,
    }
}

/// The release that could be installed now.
async fn offer(app: &App) -> ApiResult<Option<Offer>> {
    let Some(at) = &app.updates.repository else {
        return Ok(None);
    };
    let seen = app.db.run(|c| Seen::load(c)).await?;
    Ok(seen.offer(&app.updates.access, at))
}

/// Everything that the page shows.
pub async fn look(app: &App) -> ApiResult<Update> {
    let updates = &app.updates;
    // Before the database: whatever has ended here has written down there how it ended.
    let (is_checking, work) = {
        let now = updates.now.lock().unwrap();
        (
            now.is_checking,
            now.work.as_ref().map(|w| w.progress.clone()),
        )
    };
    let (settings, seen, asked) = app
        .db
        .run(|c| {
            let settings: Option<UpdateSettings> = setting(c, SETTINGS)?;
            Ok((
                settings.unwrap_or_default(),
                Seen::load(c)?,
                Asked::load(c)?,
            ))
        })
        .await?;
    let at = updates.repository.as_ref();
    let offer = at.and_then(|at| seen.offer(&updates.access, at));
    let signed = offer.as_ref().and_then(|o| o.signed.as_ref());
    let is_ready =
        signed.is_some_and(|s| install::is_there(&install::setup_folder(app), &s.manifest.setup));
    let notes = signed.map(|s| UpdateNotes {
        tr: s.manifest.notes.tr.clone(),
        en: s.manifest.notes.en.clone(),
    });
    let found = offer.as_ref().map(|o| UpdateFound {
        version: o.version.to_string(),
        released: o.released.clone(),
        page: o.page.clone(),
        notes: notes.unwrap_or_default(),
        size: o.size,
    });
    let last = asked.and_then(|a| {
        let end = a.end?;
        Some(UpdateLast {
            from: a.from,
            to: a.to,
            at: a.at,
            ok: end.ok,
            code: end.code,
        })
    });
    let idle = match (is_checking, is_ready) {
        (true, _) => UpdateState::Checking,
        (false, true) => UpdateState::Ready,
        (false, false) => UpdateState::Idle,
    };
    let progress = work.unwrap_or(Progress {
        state: idle,
        done: 0,
        total: 0,
        waits_for: vec![],
    });
    Ok(Update {
        can_check: at.is_some(),
        can_install: can_install(app).await,
        checks: settings.checks,
        installs: settings.installs,
        install_at: settings.install_at,
        checked_at: seen.checked_at,
        nothing_yet: seen.nothing_yet,
        failed: seen.failed,
        found,
        state: progress.state,
        done: progress.done,
        total: progress.total,
        waits_for: progress.waits_for,
        last,
    })
}

pub async fn set(app: &App, settings: UpdateSettings, by: &str) -> ApiResult<()> {
    if settings.minutes().is_none() {
        return Err(ApiError::invalid("update_time"));
    }
    let (new, by) = (settings.clone(), by.to_owned());
    let before = app.db.run(move |c| {
        let tx = c.transaction()?;
        let before: Option<UpdateSettings> = setting(&tx, SETTINGS)?;
        set_setting(&tx, SETTINGS, &new)?;
        audit(&tx, &by, "update.settings", "", json!(new))?;
        tx.commit()?;
        Ok(before.unwrap_or_default())
    });
    let before = before.await?;
    if settings.checks && !before.checks {
        app.updates.switched_on.notify_one();
    }
    if !settings.installs {
        // What a person has asked for goes on.
        let now = app.updates.now.lock().unwrap();
        if let Some(work) = now.work.as_ref().filter(|w| w.is_automatic) {
            work.stop.cancel();
        }
    }
    app.publish(Live::Update);
    Ok(())
}

fn between([from, to]: [Duration; 2]) -> Duration {
    let ms = |d: Duration| d.as_millis() as u64;
    Duration::from_millis(rand::random_range(ms(from)..=ms(to).max(ms(from))))
}

/// Looks once a day, and installs at the chosen time when that is wanted.
pub async fn run(app: App) {
    let updates = &app.updates;
    if updates.repository.is_none() {
        return;
    }
    let pace = &updates.access.pace;
    // Counted from the start and not by the clock, which may be wrong.
    let mut next = Instant::now() + between(pace.first);
    let mut tick = tokio::time::interval(pace.look);
    loop {
        tokio::select! {
            _ = tick.tick() => {}
            () = updates.switched_on.notified() => next = Instant::now() + between(pace.first),
        }
        let settings = app.db.run(|c| setting::<UpdateSettings>(c, SETTINGS)).await;
        let settings = match settings {
            Ok(settings) => settings.unwrap_or_default(),
            Err(e) => {
                tracing::error!("cannot read the settings for updates: {e}");
                continue;
            }
        };
        let is_due = Instant::now() >= next;
        if is_due {
            next = Instant::now() + between(pace.daily);
        }
        let mut done = Ok(());
        if is_due && settings.checks {
            done = check(&app, None).await;
        }
        if settings.installs {
            done = done.and(automatic(&app, &settings).await);
        }
        if let Err(e) = done {
            tracing::warn!("updates: {} {}", e.code, e.detail);
        }
    }
}

async fn automatic(app: &App, settings: &UpdateSettings) -> ApiResult<()> {
    let Some(minutes) = settings.minutes() else {
        return Ok(());
    };
    let now = ZonedDateTime::now();
    let slot = last_daily(&now, minutes);
    let now = now.timestamp().as_millisecond();
    let late = Duration::from_millis(now.abs_diff(slot));
    let is_busy = app.updates.now.lock().unwrap().work.is_some();
    if late >= LATEST || is_busy {
        return Ok(());
    }
    let Some(version) = offer(app).await?.map(|o| o.version.to_string()) else {
        return Ok(());
    };
    let wanted = version.clone();
    let has_had_its_turn = app.db.run(move |c| {
        let asked = Asked::load(c)?.filter(|a| a.to == wanted);
        // Once a night. A time in the future comes from a clock that was wrong.
        let is_tonight = asked.is_some_and(|a| (slot..=now).contains(&a.at));
        Ok(is_tonight || install::is_given_up(c, &wanted)?)
    });
    if has_had_its_turn.await? || can_install(app).await != CanInstall::Yes {
        return Ok(());
    }
    if settings.checks && !is_still_offered(app, late).await? {
        return Ok(());
    }
    let until = Instant::now() + (LATEST - late);
    install(app, &version, None, Some(until)).await
}

/// What was found is up to a day old. Meanwhile it may have been taken back because it does
/// harm, so GitHub is asked again since the time has come, once. The next round sees the answer.
async fn is_still_offered(app: &App, since: Duration) -> ApiResult<bool> {
    let (is_asked, is_checking) = {
        let now = app.updates.now.lock().unwrap();
        let asked = now.asked_at.filter(|at| at.elapsed() <= since);
        (asked.is_some(), now.is_checking)
    };
    if !is_asked {
        check(app, None).await?;
        return Ok(false);
    }
    let seen = app.db.run(|c| Seen::load(c)).await?;
    Ok(!is_checking && seen.failed.is_none())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repository_is_an_address_on_github() {
        let of = |url: &str| Repository::of(url).map(|r| r.url());
        let wanted = Some("https://github.com/ubden/otcenter".to_string());
        for good in [
            "https://github.com/ubden/otcenter",
            "https://github.com/ubden/otcenter/",
            "https://github.com/ubden/otcenter.git",
        ] {
            assert_eq!(of(good), wanted, "{good}");
        }
        for bad in [
            "",
            "http://github.com/a/b",
            "https://github.com/a",
            "https://github.com/a/",
            "https://github.com//b",
            "https://github.com/a/b/c",
            "https://github.com/a/..",
            "https://github.com/a/b?c",
            "https://github.com.evil.example/a/b",
            "https://gitlab.com/a/b",
        ] {
            assert_eq!(of(bad), None, "{bad}");
        }
    }

    /// The owner may leave it empty, but a mistake in it would go unnoticed.
    #[test]
    fn the_repository_of_this_program_is_empty_or_understood() {
        let access = UpdateAccess::default();
        let known = Repository::of(&access.repository);
        assert_eq!(known.is_none(), access.repository.is_empty());
        assert!(access.version.parse::<otc_update::Version>().is_ok());
    }

    #[test]
    fn the_time_of_an_installation_is_a_time() {
        let minutes = |at: &str| {
            let install_at = at.into();
            UpdateSettings {
                install_at,
                ..UpdateSettings::default()
            }
            .minutes()
        };
        assert_eq!(UpdateSettings::default().minutes(), Some(210));
        assert_eq!(minutes("00:00"), Some(0));
        assert_eq!(minutes("23:59"), Some(1439));
        for bad in ["", "3:30", "24:00", "12:60", "+1:30", "12:5", "12:30:00"] {
            assert_eq!(minutes(bad), None, "{bad}");
        }
    }
}
