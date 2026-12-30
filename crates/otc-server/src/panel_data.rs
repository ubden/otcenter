//! Fetches recipes, alarms and history of panels over FTP, keeps them and lets old logs go.
//! They are data and no backup: nothing here touches versions or the state of backups.

use std::{
    collections::{BTreeMap, BTreeSet},
    time::Duration,
};

use otc_core::{
    Condition, Credentials, Driver, DriverError, Endpoint, ErrorKind, Progress, Severity,
    sha256_hex,
};
use otc_drivers::ftp::{Again, DataFile as Listed, FtpDriver, Haul, Limits, Why};
use otc_store::{
    Archive, ChangeKind, DataArrival, DataChange, DataFile, DataGap, DataGapReason, DataKind,
    DataListed, DataWay, Job, JobKind, JobState, Reason, RecipesSeen, StoreError, StoreResult,
    data_trash, data_way, device, due_data, expect_data, forget_data_trash, is_object_used,
    keep_data, keep_recipes, known_data, note_data_done, note_data_failed, note_data_gone,
    note_data_seen, now_ms, prune_data, save_job, status,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::sync::{OwnedMutexGuard, Semaphore};
use ts_rs::TS;

use crate::{
    App, copies,
    error::{ApiError, ApiResult},
    jobs::{queued, reporter},
    live::Live,
};

pub const DRIVER: FtpDriver = FtpDriver::HMI;

const MB: u64 = 1 << 20;
/// Larger files stay out.
const FILE: u64 = 32 * MB;
/// What one round may fetch. Recipes, which are read anew each time, leave room for logs.
const ROUND: (u32, u64) = (500, 128 * MB);
const RECIPES: (u32, u64) = (400, 96 * MB);
/// The state of the panel is not looked at meanwhile, so the time also ends a file that is on
/// its way. One that hardly moves is given up much earlier.
pub const LIMITS: Limits = Limits {
    time: Duration::from_secs(5 * 60),
    patience: Duration::from_secs(20),
};
/// After so many files that came far too slowly, the rest waits for the next round.
const SLOW: usize = 3;
/// What the disk keeps free for the backups.
const RESERVE: u64 = 2 << 30;
/// Logs that are recorded together.
const BATCH: usize = 25;
/// Files whose names are told.
const LISTED: usize = 20;
const DAY: Duration = Duration::from_secs(24 * 3600);
/// Rounds between two looks for logs that are old enough to go.
const HOUR: u32 = 240;

/// Panels at the same time.
static SLOTS: Semaphore = Semaphore::const_new(2);

/// `result` of a job of the kind `data`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(default)]
pub struct DataWork {
    /// Files that were read from the panel.
    pub files: u32,
    pub bytes: u64,
    /// Recipes that are new, changed or gone.
    pub recipes: u32,
    /// Logs that are new or changed.
    pub logs: u32,
    pub gaps: Vec<DataGap>,
}

struct Failure {
    code: String,
    text: String,
    kind: ErrorKind,
}

impl From<DriverError> for Failure {
    fn from(e: DriverError) -> Self {
        let mut e = ApiError::from(e);
        // It may name a file or repeat what the panel has said.
        e.detail = shown(&e.detail);
        e.into()
    }
}

impl From<ApiError> for Failure {
    fn from(e: ApiError) -> Self {
        let kind = match &*e.code {
            "data_not_ready" | "data_refused" => Some(ErrorKind::Precondition),
            code => (code.strip_prefix("device_"))
                .and_then(|kind| serde_json::from_value(json!(kind)).ok()),
        };
        Self {
            code: e.code,
            text: e.detail,
            kind: kind.unwrap_or(ErrorKind::Io),
        }
    }
}

impl From<StoreError> for Failure {
    fn from(e: StoreError) -> Self {
        ApiError::from(e).into()
    }
}

pub fn key_of(device_id: &str) -> String {
    format!("data:{device_id}")
}

pub fn endpoint(
    host: &str,
    port: Option<u16>,
    options: &BTreeMap<String, String>,
    username: &str,
    password: String,
) -> Endpoint {
    let mut ep = Endpoint::new(host);
    ep.port = port;
    ep.timeout = Duration::from_secs(3);
    ep.options = options.clone();
    if !username.is_empty() || !password.is_empty() {
        ep.credentials = Some(Credentials {
            username: username.into(),
            password,
        });
    }
    ep
}

/// Two devices with one address are the same panel entered twice, or stand behind one gateway.
/// Their files are fetched one after the other. The lock of the device comes first.
pub async fn alone_at(app: &App, host: &str) -> OwnedMutexGuard<()> {
    let key = format!("files at {}", host.trim().to_lowercase());
    app.monitor.lock(&key).lock_owned().await
}

/// Signs in and lists the files. The settings were checked when they were saved, so what the
/// panel asks for now lies at the panel: a card, or a switch in its menu.
pub async fn open(ep: &Endpoint, limits: Limits) -> Result<Haul, ApiError> {
    Haul::open(ep, limits).await.map_err(|e| {
        let not_ready = matches!(e, DriverError::Precondition(_));
        let mut e = ApiError::from(e);
        e.detail = shown(&e.detail);
        if not_ready {
            e.code = "data_not_ready".into();
        }
        e
    })
}

/// Database and files, off the async threads.
pub async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> StoreResult<T> + Send + 'static,
) -> ApiResult<T> {
    let done = tokio::task::spawn_blocking(work).await;
    Ok(done.map_err(|_| StoreError::Task)??)
}

pub fn kind_of(way_is_recipe: impl Fn(&str) -> bool, file: &Listed) -> DataKind {
    match file.is_recipe || way_is_recipe(&file.path) {
        true => DataKind::Recipe,
        false => DataKind::Log,
    }
}

/// One entry for each reason, with the first names.
pub fn grouped(gaps: impl IntoIterator<Item = (DataGapReason, String)>) -> Vec<DataGap> {
    let mut by_reason: BTreeMap<DataGapReason, BTreeSet<String>> = BTreeMap::new();
    for (reason, file) in gaps {
        by_reason.entry(reason).or_default().insert(file);
    }
    let gap = |(reason, files): (_, BTreeSet<String>)| DataGap {
        reason,
        count: files.len() as u32,
        files: files.into_iter().take(LISTED).collect(),
    };
    by_reason.into_iter().map(gap).collect()
}

/// What the driver left out. Files are called as they are called here, not as on the panel.
pub fn left_out(gaps: Vec<(Why, String)>) -> impl Iterator<Item = (DataGapReason, String)> {
    gaps.into_iter().map(|(why, name)| {
        let own = name.replacen(":/", "/", 1);
        let own = own.strip_prefix('/').unwrap_or(&own);
        let name = match why {
            Why::Unread => name,
            _ if own.is_empty() => name,
            _ => own.into(),
        };
        (reason_of(why), name)
    })
}

fn reason_of(why: Why) -> DataGapReason {
    match why {
        Why::Refused => DataGapReason::Refused,
        Why::Unknown => DataGapReason::Unknown,
        Why::Unread => DataGapReason::Unread,
        Why::NoSize => DataGapReason::NoSize,
        Why::Changing => DataGapReason::Changing,
        Why::TooLarge => DataGapReason::TooLarge,
        Why::Slow => DataGapReason::Slow,
        Why::Late => DataGapReason::Later,
    }
}

/// Characters that nobody sees, that look like a plain space, or that turn the direction of
/// the text around them.
fn is_hidden(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{a0}' | '\u{ad}' | '\u{34f}' | '\u{600}'..='\u{605}' | '\u{61c}' | '\u{6dd}'
            | '\u{70f}' | '\u{890}'..='\u{891}' | '\u{8e2}' | '\u{115f}'..='\u{1160}' | '\u{1680}'
            | '\u{17b4}'..='\u{17b5}' | '\u{180b}'..='\u{180f}' | '\u{2000}'..='\u{200f}'
            | '\u{2028}'..='\u{202f}' | '\u{205f}'..='\u{206f}' | '\u{2800}' | '\u{3000}' | '\u{3164}'
            | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}' | '\u{fff0}'..='\u{fffb}' | '\u{110bd}'
            | '\u{110cd}' | '\u{13430}'..='\u{1343f}' | '\u{1bca0}'..='\u{1bca3}'
            | '\u{1d173}'..='\u{1d17a}' | '\u{e0000}'..='\u{e0fff}')
}

/// Letters that are written from right to left.
fn turns(c: char) -> bool {
    matches!(c, '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{fefe}'
        | '\u{10800}'..='\u{10fff}' | '\u{1e800}'..='\u{1efff}')
}

/// A path as people can read it without being misled, for texts that are only shown. The
/// pages do the same: `shownPath` in `web/src/pages/device/data/names.ts`.
pub fn shown(path: &str) -> String {
    let part = |part: &str| {
        let last = part.chars().count().saturating_sub(1);
        let mut before = ' ';
        let mut out = String::new();
        for (i, c) in part.chars().enumerate() {
            match c {
                ' ' if i == last || before == ' ' => out.push('␣'),
                c if is_hidden(c) => out.push_str(&format!("[U+{:04X}]", c as u32)),
                c => out.push(c),
            }
            before = c;
        }
        // Such a name keeps its direction to itself, and its ending stays at the end.
        match out.chars().any(turns) {
            true => format!("\u{2066}{out}\u{2069}"),
            false => out,
        }
    };
    path.split('/').map(part).collect::<Vec<_>>().join("/")
}

/// The name for a copy on the computer of a person.
pub fn file_name(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or_default();
    let safe = name.chars().map(|c| if is_hidden(c) { '_' } else { c });
    match name {
        "" => "file".into(),
        _ => safe.collect(),
    }
}

pub async fn run(app: App) {
    let mut tick = tokio::time::interval(Duration::from_secs(15));
    let mut round = 0u32;
    loop {
        tick.tick().await;
        if let Err(e) = start_due(&app).await {
            tracing::error!("files of panels: {} {}", e.code, e.detail);
        }
        if round.is_multiple_of(HOUR)
            && let Err(e) = let_go(&app).await
        {
            tracing::error!("old files of panels: {} {}", e.code, e.detail);
        }
        round = round.wrapping_add(1);
    }
}

async fn start_due(app: &App) -> ApiResult<()> {
    let due = app
        .db
        .run(|c| {
            let mut due = due_data(c, now_ms())?;
            // A panel that is switched off is no failure of its files.
            due.retain(|id| {
                let state = status(c, id).ok().flatten();
                let is_offline = state.is_some_and(|s| s.condition == Condition::Offline);
                // Without a driver nobody has looked, and an old state means nothing.
                !(is_offline && device(c, id).is_ok_and(|d| d.driver.is_some()))
            });
            Ok(due)
        })
        .await?;
    for id in due {
        // Its turn comes after the update.
        if app.jobs.is_closed() {
            break;
        }
        if app.jobs.is_active(&key_of(&id)) {
            continue;
        }
        if let Err(e) = start(app, &id, Reason::Schedule, "").await {
            // Without an address there is nothing to do until a person enters one.
            tracing::info!("no files from {id}: {} {}", e.code, e.detail);
        }
    }
    Ok(())
}

/// Deletes logs that are old enough, and then the bytes that nobody needs any more.
async fn let_go(app: &App) -> ApiResult<()> {
    for id in app.db.run(|c| prune_data(c, now_ms())).await? {
        app.publish(Live::Data(id));
    }
    let Ok(archive) = app.archive().await else {
        return Ok(());
    };
    let db = app.db.clone();
    blocking(move || {
        archive.blobs.sweep(DAY)?;
        let until = now_ms() - DAY.as_millis() as i64;
        for sha in db.run_blocking(|c| data_trash(c, until, 1000))? {
            let is_used = db.run_blocking(|c| is_object_used(c, &sha))?;
            // Whoever stores or asks for it meanwhile makes the file young again.
            match is_used || archive.blobs.remove_unused(&sha, DAY)? {
                true => db.run_blocking(|c| forget_data_trash(c, &sha))?,
                // It was touched. Its turn comes again, after the others.
                false => db.run_blocking(|c| expect_data(c, &sha))?,
            }
        }
        Ok(())
    })
    .await
}

/// Queues a round, or returns the one that is already waiting or running.
pub async fn start(app: &App, device_id: &str, reason: Reason, actor: &str) -> ApiResult<Job> {
    let id = device_id.to_string();
    let find = move |c: &mut _| Ok((device(c, &id)?, data_way(c, &id)?));
    let (d, way) = app.db.run(find).await?;
    if !way.is_some_and(|w| w.enabled) {
        return Err(ApiError::conflict("data_off"));
    }
    if d.host.is_empty() {
        return Err(ApiError::conflict("data_no_address"));
    }
    let job = queued(JobKind::Data, device_id, reason, actor);
    let (app, id) = (app.clone(), device_id.to_string());
    // Runs on its own, even when the browser goes away.
    let begun = tokio::spawn(async move {
        let key = key_of(&id);
        if let Err(refused) = app.jobs.enter(&key, job.clone()) {
            return refused.there();
        }
        let stored = job.clone();
        if let Err(e) = app.db.run(move |c| save_job(c, &stored)).await {
            app.jobs.leave(&key);
            return Err(e.into());
        }
        app.publish(Live::Job(job.clone()));
        tokio::spawn(async move {
            if let Err(e) = work(&app, &id, reason == Reason::Manual, LIMITS).await {
                tracing::error!("cannot store files of a panel: {} {}", e.code, e.detail);
            }
        });
        Ok(job)
    });
    begun.await.map_err(ApiError::internal)?
}

/// One round with one panel.
struct Round<'a> {
    app: &'a App,
    device_id: &'a str,
    host: String,
    way: DataWay,
    archive: Archive,
    known: BTreeMap<String, DataFile>,
    show: Progress,
    /// Files that were dealt with, and how many there are to fetch.
    done: (u32, u32),
    /// Number and size of the files that were let in.
    planned: (u32, u64),
    work: DataWork,
    changes: Vec<DataChange>,
    gaps: Vec<(DataGapReason, String)>,
    /// Recipes that are no longer on the panel, until that is recorded.
    gone: Vec<DataChange>,
    /// Files that come last, because an earlier round lost its connection or its time with
    /// them, and the one at which this round has lost its connection.
    held: BTreeMap<String, DataGapReason>,
    /// The connection was lost at a file.
    has_broken: bool,
    /// At least one file was read, or is known from before and unchanged.
    has_come: bool,
}

async fn work(app: &App, device_id: &str, by_hand: bool, limits: Limits) -> ApiResult<()> {
    let _slot = SLOTS.acquire().await;
    let lock = app.monitor.lock(device_id);
    let guard = lock.lock().await;
    let mut round = None;
    let result = fetch(app, device_id, by_hand, limits, &mut round).await;
    drop(guard);
    finish(app, device_id, round, result).await
}

async fn fetch<'a>(
    app: &'a App,
    device_id: &'a str,
    by_hand: bool,
    limits: Limits,
    place: &mut Option<Round<'a>>,
) -> Result<(), Failure> {
    let (id, vault) = (device_id.to_string(), app.vault.clone());
    let find = move |c: &mut _| {
        let way = data_way(c, &id)?.ok_or(StoreError::NotFound("data way"))?;
        let password = way.secret_id.as_deref().map(|s| vault.get(c, s));
        let password = password.transpose()?.unwrap_or_default();
        Ok((device(c, &id)?, way, password, known_data(c, &id)?))
    };
    let (d, way, password, known) = app.db.run(find).await?;
    let _alone = alone_at(app, &d.host).await;
    let ep = endpoint(&d.host, way.port, &way.options, &way.username, password);
    let archive = app.archive().await;
    // Known to `finish` from here on, so that it can say what went wrong.
    let round = place.insert(Round {
        app,
        device_id,
        host: d.host,
        way,
        archive: match &archive {
            Ok(archive) => archive.clone(),
            Err(_) => Archive::new(&app.dir),
        },
        known,
        show: reporter(app, &key_of(device_id)),
        done: (0, 0),
        planned: (0, 0),
        work: DataWork::default(),
        changes: vec![],
        gaps: vec![],
        gone: vec![],
        held: BTreeMap::new(),
        has_broken: false,
        has_come: false,
    });
    archive?;
    let job = app
        .jobs
        .change(&key_of(device_id), |j| j.state = JobState::Running);
    if let Some(job) = job {
        app.publish(Live::Job(job));
    }
    let storage = app.db.run(|c| otc_store::setting::<String>(c, "storage"));
    let storage = storage.await?.unwrap_or_default();
    if !has_room(copies::room(storage.as_ref())) {
        return Err(ApiError::conflict("data_no_room").into());
    }
    if by_hand {
        DRIVER.try_again(&ep).await;
    }
    let mut haul = open(&ep, limits).await?;
    let result = round.gather(&mut haul).await;
    round.gaps.extend(left_out(haul.close().await));
    round.tidy_gaps();
    result?;
    if round.done.1 == 0 || round.has_come {
        return Ok(());
    }
    let has = |reason| round.gaps.iter().any(|(why, _)| *why == reason);
    // The first file always has room, so only the time can keep all of them away.
    if has(DataGapReason::Slow) || has(DataGapReason::Later) {
        let text = "the panel sends its files far too slowly";
        return Err(DriverError::Io(text.into()).into());
    }
    // Names alone are nothing: this account may look, but not read.
    match has(DataGapReason::Refused) {
        true => Err(ApiError::conflict("data_refused").into()),
        false => Ok(()),
    }
}

/// Free and total bytes of the disk. Unknown is no reason to refuse.
fn has_room(room: Option<(u64, u64)>) -> bool {
    room.is_none_or(|(free, _)| free >= RESERVE)
}

impl Round<'_> {
    async fn gather(&mut self, haul: &mut Haul) -> Result<(), Failure> {
        let files = haul.files();
        let logs = self.gone(haul, &files);
        self.app.db.run(move |c| note_data_gone(c, &logs)).await?;
        let before = self.way.gaps.iter();
        let before =
            before.filter(|g| matches!(g.reason, DataGapReason::Broken | DataGapReason::Slow));
        let before = before.flat_map(|g| g.files.iter().map(|path| (path, g.reason)));
        let before: BTreeMap<_, _> = before.collect();
        let still = files.iter().map(|f| &f.path);
        let still = still.filter_map(|p| before.get(p).map(|why| (p.clone(), *why)));
        self.held = still.collect();
        let mut plan: Vec<(DataKind, usize)> = vec![];
        let mut same = vec![];
        for (at, file) in files.iter().enumerate() {
            let kind = kind_of(|p| self.way.is_recipe(p), file);
            // A log is as it was when its size and its date are. A recipe is always read: the
            // date has only minutes, and one changed digit does not change the size.
            let is_same = |k: &&DataFile| {
                (kind, k.kind) == (DataKind::Log, DataKind::Log)
                    && k.size.is_some()
                    && !k.date.is_empty()
                    && (k.size, &k.date) == (file.size, &file.date)
            };
            match self.known.get(&file.path).filter(is_same) {
                Some(known) => same.push(known.id.clone()),
                None => plan.push((kind, at)),
            }
        }
        self.has_come = !same.is_empty();
        self.app.db.run(move |c| note_data_seen(c, &same)).await?;
        // Recipes first, and what was not fetched for the longest time.
        plan.sort_by_key(|(kind, at)| {
            let path = &files[*at].path;
            let last = self.known.get(path).map_or(0, |k| k.fetched_at);
            (*kind == DataKind::Log, last, path)
        });
        self.done.1 = plan.len() as u32;
        let (mut held, plan): (Vec<_>, Vec<_>) = plan
            .into_iter()
            .partition(|(_, at)| self.held.contains_key(&files[*at].path));
        let (recipes, logs): (Vec<_>, Vec<_>) =
            plan.into_iter().partition(|(k, _)| *k == DataKind::Recipe);
        // At the beginning all of them are known at once, whatever happens later.
        let waiting = held.iter().filter(|(k, _)| *k == DataKind::Recipe);
        let waiting: Vec<_> = match self.way.begins {
            true => waiting.map(|(_, at)| *at).collect(),
            false => vec![],
        };
        self.recipes(haul, &files, recipes, waiting).await?;
        self.logs(haul, &files, logs).await?;
        // Everything else has come. These get another chance, and not always the same one first.
        let first = now_ms().unsigned_abs() as usize % held.len().max(1);
        held.rotate_left(first);
        for (kind, at) in &held {
            let one = vec![(*kind, *at)];
            let slow = haul.slow();
            let result = match kind {
                DataKind::Recipe => self.recipes(haul, &files, one, vec![]).await,
                DataKind::Log => self.logs(haul, &files, one).await,
            };
            if self.has_broken {
                break;
            }
            result?;
            self.held.remove(&files[*at].path);
            if haul.slow() > slow || haul.is_late() {
                break;
            }
        }
        let left = self.held.iter().map(|(path, why)| (*why, path.clone()));
        self.gaps.extend(left);
        // A new recipe that comes late again and again is told nevertheless.
        let left = held.iter().filter(|(k, _)| *k == DataKind::Recipe);
        let left = left.map(|(_, at)| &files[*at]);
        let left = left.filter(|f| self.held.contains_key(&f.path)).map(listed);
        self.record_recipes(vec![], left.collect()).await
    }

    /// One that changed while it was given up has one reason and not two.
    fn tidy_gaps(&mut self) {
        let is_changing = |why: &DataGapReason| *why == DataGapReason::Changing;
        let others = self.gaps.iter().filter(|(why, _)| !is_changing(why));
        let others: BTreeSet<_> = others.map(|(_, path)| path.clone()).collect();
        self.gaps
            .retain(|(why, path)| !is_changing(why) || !others.contains(path));
    }

    /// `None` when it stays out. After an error the connection is gone.
    async fn read(
        &mut self,
        haul: &mut Haul,
        at: usize,
        file: &Listed,
        grows: bool,
    ) -> Result<Option<Vec<u8>>, Failure> {
        haul.fetch(at, FILE, grows).await.map_err(|e| {
            self.has_broken = true;
            self.held.insert(file.path.clone(), DataGapReason::Broken);
            // One that is longer than it says is no matter of the settings.
            let e = match e {
                DriverError::Precondition(text) => DriverError::Io(text),
                e => e,
            };
            let e = Failure::from(e);
            Failure {
                text: format!("{} ({})", e.text, shown(&file.path)),
                ..e
            }
        })
    }

    /// Whether this file may still be fetched. If not, it is one for the next round.
    fn lets_in(&mut self, haul: &Haul, limits: (u32, u64), file: &Listed) -> bool {
        let (most_files, most_bytes) = limits;
        // One that is too large or tells no size stays out without being sent.
        let size = file.size.filter(|s| *s <= FILE);
        let (files, bytes) = self.planned;
        let after = (files + u32::from(size.is_some()), bytes + size.unwrap_or(0));
        let has_time = !haul.is_late() && haul.slow() < SLOW;
        let fits = after.0 <= most_files && after.1 <= most_bytes && has_time;
        if fits {
            self.planned = after;
        } else {
            let why = self.held.get(&file.path).copied();
            let why = why.unwrap_or(DataGapReason::Later);
            self.gaps.push((why, file.path.clone()));
        }
        fits
    }

    fn show(&mut self, file: &Listed) {
        self.show.step(self.done.0, self.done.1, &file.path);
        self.done.0 += 1;
    }

    /// Reads the recipes and then looks at their folders again: a recipe that was saved in
    /// between is read once more, and half of one is never kept. `waiting` are recipes that
    /// come later in this round.
    async fn recipes(
        &mut self,
        haul: &mut Haul,
        files: &[Listed],
        list: Vec<(DataKind, usize)>,
        waiting: Vec<usize>,
    ) -> Result<(), Failure> {
        let (mut tried, mut arrived) = (vec![], BTreeMap::new());
        let mut left = waiting;
        for (_, at) in list {
            left.push(at);
            self.show(&files[at]);
            if self.lets_in(haul, RECIPES, &files[at]) {
                if let Some(bytes) = self.read(haul, at, &files[at], false).await? {
                    arrived.insert(at, self.store(&files[at].path, bytes).await?);
                }
                tried.push(at);
            }
        }
        let mut again = haul.look_again(&tried).await?;
        let changed = |again: &BTreeMap<usize, Again>| {
            let list = again.iter().filter(|(_, a)| **a == Again::Changed);
            list.map(|(at, _)| *at).collect::<Vec<_>>()
        };
        let list = changed(&again);
        for at in &list {
            arrived.remove(at);
            if let Some(bytes) = self.read(haul, *at, &files[*at], false).await? {
                arrived.insert(*at, self.store(&files[*at].path, bytes).await?);
            }
        }
        again.extend(haul.look_again(&list).await?);
        // With the date and the size that belong to what was read.
        let files = haul.files();
        self.note_changing(&files, &changed(&again));
        // Without the second look nobody knows whether it is whole.
        let unseen = arrived.keys().filter(|at| match again.get(at) {
            Some(look) => *look == Again::Unknown,
            None => true,
        });
        let unseen = unseen.map(|at| (DataGapReason::Refused, files[*at].path.clone()));
        self.gaps.extend(unseen);
        arrived.retain(|at, _| again.get(at) == Some(&Again::Same));
        left.retain(|at| !arrived.contains_key(at) && again.get(at) != Some(&Again::Gone));
        let left = left.iter().map(|at| listed(&files[*at])).collect();
        let arrivals = arrived
            .into_iter()
            .map(|(at, stored)| stored.arrival(&files[at], DataKind::Recipe));
        self.record_recipes(arrivals.collect(), left).await
    }

    async fn logs(
        &mut self,
        haul: &mut Haul,
        files: &[Listed],
        list: Vec<(DataKind, usize)>,
    ) -> Result<(), Failure> {
        let (mut arrivals, mut missed) = (vec![], vec![]);
        let mut result: Result<(), Failure> = Ok(());
        for (_, at) in list {
            self.show(&files[at]);
            if !self.lets_in(haul, ROUND, &files[at]) {
                continue;
            }
            match self.read(haul, at, &files[at], true).await {
                Ok(Some(bytes)) => {
                    let stored = self.store(&files[at].path, bytes).await?;
                    arrivals.push(stored.arrival(&files[at], DataKind::Log));
                }
                Ok(None) => missed.push(at),
                Err(e) => {
                    result = Err(e);
                    break;
                }
            }
            if arrivals.len() == BATCH {
                self.record(std::mem::take(&mut arrivals)).await?;
            }
        }
        // What has arrived stays, even when the connection is lost after it.
        self.record(arrivals).await?;
        result?;
        // The panel deletes its oldest logs by itself; such a file is no gap.
        let again = haul.look_again(&missed).await?;
        let changed = again.iter().filter(|(_, a)| **a == Again::Changed);
        let changed: Vec<_> = changed.map(|(at, _)| *at).collect();
        self.note_changing(&haul.files(), &changed);
        Ok(())
    }

    fn note_changing(&mut self, files: &[Listed], list: &[usize]) {
        let small = list.iter().map(|at| &files[*at]);
        let small = small.filter(|f| f.size.is_none_or(|s| s <= FILE));
        let gaps = small.map(|f| (DataGapReason::Changing, f.path.clone()));
        self.gaps.extend(gaps);
    }

    /// Puts the bytes into the archive. Nobody has them yet, so they are written down first.
    async fn store(&mut self, path: &str, bytes: Vec<u8>) -> Result<Stored, Failure> {
        self.has_come = true;
        self.work.files += 1;
        self.work.bytes += bytes.len() as u64;
        let (db, blobs) = (self.app.db.clone(), self.archive.blobs.clone());
        let latest = self.known.get(path).and_then(|k| k.latest.clone());
        let stored = blocking(move || {
            let sha256 = sha256_hex(&bytes);
            let latest = latest.map(|l| l.sha256);
            let is_known = latest.as_ref() == Some(&sha256) && blobs.has(&sha256);
            if !is_known {
                db.run_blocking(|c| expect_data(c, &sha256))?;
                blobs.put(&bytes)?;
            }
            let old = latest.filter(|l| *l != sha256);
            let old = old.and_then(|l| blobs.get(&l).ok());
            Ok(Stored {
                sha256,
                bytes: bytes.len() as u64,
                is_text: otc_formats::as_text(&bytes).is_some(),
                is_longer: old.is_some_and(|old| bytes.starts_with(&old)),
            })
        });
        Ok(stored.await?)
    }

    async fn record(&mut self, arrivals: Vec<DataArrival>) -> Result<(), Failure> {
        if arrivals.is_empty() {
            return Ok(());
        }
        let id = self.device_id.to_string();
        let changes = (self.app.db)
            .run(move |c| keep_data(c, &id, &arrivals))
            .await?;
        self.changes.extend(changes);
        Ok(())
    }

    /// Records the recipes and tells people at the same moment what has changed. `left` are
    /// those that the panel has and that did not come.
    async fn record_recipes(
        &mut self,
        arrivals: Vec<DataArrival>,
        left: Vec<DataListed>,
    ) -> Result<(), Failure> {
        let gone = std::mem::take(&mut self.gone);
        let is_empty = arrivals.is_empty() && left.is_empty() && gone.is_empty();
        // Also a panel without any recipe has shown what it holds at the beginning.
        if is_empty && !self.way.begins {
            return Ok(());
        }
        let (id, way) = (self.device_id.to_string(), self.way.clone());
        let keep = move |c: &mut _| {
            let seen = RecipesSeen {
                way: &way,
                arrivals: &arrivals,
                left: &left,
                gone: &gone,
            };
            keep_recipes(c, &id, seen, told)
        };
        let (changes, event) = self.app.db.run(keep).await?;
        self.changes.extend(changes);
        if let Some(event) = event {
            self.app.publish(Live::Event(event));
        }
        Ok(())
    }

    /// Ids of the logs that are no longer on the panel, as far as its folders could be looked
    /// at. The recipes among them are kept in mind.
    fn gone(&mut self, haul: &Haul, files: &[Listed]) -> Vec<String> {
        let there: BTreeSet<_> = files.iter().map(|f| &f.path).collect();
        let is_gone = |k: &&DataFile| {
            k.gone_at.is_none() && !there.contains(&k.path) && haul.has_seen_place_of(&k.path)
        };
        let (recipes, logs): (Vec<_>, Vec<_>) =
            (self.known.values().filter(is_gone)).partition(|k| k.kind == DataKind::Recipe);
        self.gone = recipes
            .into_iter()
            .map(|k| DataChange {
                file: k.id.clone(),
                path: k.path.clone(),
                kind: k.kind,
                change: ChangeKind::Removed,
                content: k.latest.as_ref().map(|l| l.id),
                older: None,
                is_news: true,
            })
            .collect();
        logs.into_iter().map(|k| k.id.clone()).collect()
    }
}

fn listed(file: &Listed) -> DataListed {
    DataListed {
        path: file.path.clone(),
        size: file.size,
        date: file.date.clone(),
    }
}

/// The files of an event.
fn told(list: &[DataChange]) -> serde_json::Value {
    // The same for each of them, or nothing.
    let all = list.first().map(|c| c.change);
    let all = all.filter(|kind| list.iter().all(|c| c.change == *kind));
    let files: Vec<_> = list.iter().take(5).map(|c| &c.path).collect();
    let changes = list.iter().take(LISTED);
    let changes: Vec<_> = changes
        .map(|c| {
            json!({ "file": c.file, "path": c.path, "change": c.change, "content": c.content, "older": c.older })
        })
        .collect();
    json!({
        "files": files, "total": list.len(), "number": list.len(), "changes": changes, "all": all,
    })
}

/// A file that lies in the archive.
struct Stored {
    sha256: String,
    bytes: u64,
    is_text: bool,
    is_longer: bool,
}

impl Stored {
    fn arrival(self, file: &Listed, kind: DataKind) -> DataArrival {
        DataArrival {
            path: file.path.clone(),
            kind,
            size: file.size,
            date: file.date.clone(),
            sha256: self.sha256,
            bytes: self.bytes,
            is_text: self.is_text,
            is_longer: self.is_longer,
        }
    }
}

/// Stores how the round has ended and tells people what they should know. Changed recipes are
/// told already.
async fn finish(
    app: &App,
    device_id: &str,
    round: Option<Round<'_>>,
    result: Result<(), Failure>,
) -> ApiResult<()> {
    let mut work = DataWork::default();
    let (mut used, mut logs, mut held) = (None, vec![], vec![]);
    if let Some(round) = round {
        // What the next round leaves for its end, should this one have failed.
        let slow = round.gaps.iter();
        let slow = slow.filter(|(why, _)| *why == DataGapReason::Slow);
        let slow: Vec<_> = slow.cloned().collect();
        if round.has_broken || !slow.is_empty() {
            let files = round.held.into_iter().map(|(path, why)| (why, path));
            held = grouped(files.chain(slow));
        }
        let recipes: Vec<_>;
        (recipes, logs) = (round.changes.into_iter()).partition(|c| c.kind == DataKind::Recipe);
        (work, used) = (round.work, Some((round.host, round.way)));
        work.gaps = grouped(round.gaps);
        work.recipes = recipes.len() as u32;
        work.logs = logs.len() as u32;
    }
    let log_events = used.as_ref().is_some_and(|(_, w)| w.log_events);

    let key = key_of(device_id);
    app.jobs.change(&key, |j| {
        j.finished_at = Some(now_ms());
        j.step.clear();
        j.result = json!(work);
        j.state = JobState::Done;
        if let Err(e) = &result {
            j.state = JobState::Failed;
            j.error_kind = Some(e.kind);
            j.error_text = Some(format!("{} {}", e.code, e.text).trim().into());
        }
    });
    let Some(job) = app.jobs.leave(&key) else {
        return Ok(());
    };
    let (stored, id, gaps) = (job.clone(), device_id.to_string(), work.gaps.clone());
    let failure = result
        .as_ref()
        .err()
        .map(|e| (e.code.clone(), e.text.clone()));
    let noted = app
        .db
        .run(move |c| {
            // The device may have been deleted meanwhile, and its files with it.
            let Ok(d) = device(c, &id) else {
                return Ok(None);
            };
            save_job(c, &stored)?;
            let place = |(host, w): &(String, DataWay)| {
                let (host, w) = (host.clone(), w.clone());
                let from = (w.port, w.options, w.username, w.secret_id);
                (host, from, w.recipe_words)
            };
            // Somebody has entered something else, which has not been tried yet.
            let now = data_way(c, &id)?.map(|w| (d.host, w));
            if used.is_some() && now.as_ref().map(place) != used.as_ref().map(place) {
                return Ok(Some(false));
            }
            Ok(Some(match failure {
                None => {
                    note_data_done(c, &id, &gaps)?;
                    false
                }
                Some((code, text)) => {
                    // Asking again opens no door, and may lock the account.
                    let again = !matches!(&*code, "device_auth" | "device_protected");
                    note_data_failed(c, &id, &code, &text, again, &held)?
                }
            }))
        })
        .await?;
    app.publish(Live::Job(job));
    let Some(is_news) = noted else {
        return Ok(());
    };
    app.publish(Live::Data(device_id.into()));
    let device = || Some(device_id.to_string());
    if work.logs > 0 && log_events {
        app.event(device(), "data.logs_fetched", Severity::Info, told(&logs))
            .await?;
    }
    if let Err(e) = result
        && is_news
    {
        let data = json!({ "error": e.code });
        app.event(device(), "data.failed", Severity::Warning, data)
            .await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use otc_sim::ftp::{Drip, FtpDevice, FtpSim};
    use otc_store::{
        DataWayInput, DeviceInput, create_area, create_device, data_totals, events, set_data_way,
    };

    use super::*;
    use crate::{Config, LoadPace};

    #[test]
    fn the_disk_keeps_room_for_backups() {
        let room = |free| has_room(Some((free, 500 << 30)));
        assert!(room(RESERVE) && !room(RESERVE - 1) && !room(0));
        assert!(has_room(None));
    }

    /// The same names as in `web/src/pages/device/data/names.test.ts`.
    #[test]
    fn a_name_misleads_nobody() {
        for (name, seen) in [
            ("RECIPE/Şurup 1;2 'x'.csv", "RECIPE/Şurup 1;2 'x'.csv"),
            ("RECIPE/fiyat\u{202e}vsc.exe", "RECIPE/fiyat[U+202E]vsc.exe"),
            ("a\u{200b}.csv", "a[U+200B].csv"),
            ("a\u{a0}b\tc.csv", "a[U+00A0]b[U+0009]c.csv"),
            ("a\u{e0041}.csv", "a[U+E0041].csv"),
            (" a/b  c.csv ", "␣a/b ␣c.csv␣"),
            ("RECIPE/לחם.csv", "RECIPE/\u{2066}לחם.csv\u{2069}"),
            ("", ""),
        ] {
            assert_eq!(shown(name), seen);
        }
        assert_eq!(file_name("R/fiyat\u{202e}vsc.exe"), "fiyat_vsc.exe");
        assert_eq!(file_name("R/Şurup 1.csv"), "Şurup 1.csv");
        assert_eq!(file_name("R/"), "file");
    }

    struct Plant {
        app: App,
        sim: FtpSim,
        id: String,
        _dir: tempfile::TempDir,
    }

    impl Plant {
        async fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let config = Config {
                dir: dir.path().into(),
                loads: LoadPace::default(),
            };
            let app = App::open(config).await.unwrap();
            let device = FtpDevice::dop100();
            device.state().files.remove("/holiday.mp4");
            let sim = FtpSim::start(([127, 0, 0, 1], 0), device).await.unwrap();
            let (vault, port) = (app.vault.clone(), sim.addr.port());
            let storage = dir.path().join("backups");
            let add = move |c: &mut _| {
                otc_store::set_setting(c, "storage", &storage)?;
                let area = create_area(c, None, "Fabrika")?;
                let input = DeviceInput {
                    area_id: area.id,
                    model_id: "m".into(),
                    name: "Panel".into(),
                    asset_tag: String::new(),
                    note: String::new(),
                    driver: None,
                    host: "127.0.0.1".into(),
                    port: None,
                    options: Default::default(),
                    username: String::new(),
                    poll_seconds: 15,
                    program: None,
                };
                let id = create_device(c, &input)?.id;
                let way = DataWayInput {
                    port: Some(port),
                    options: [("panel".to_owned(), "dop100".to_owned())].into(),
                    username: "otc-oku".into(),
                    password: Some("Gizli parola 1".into()),
                    ..DataWayInput::usual("hmi-ftp")
                };
                set_data_way(c, &vault, &id, &way)?;
                Ok(id)
            };
            let id = app.db.run(add).await.unwrap();
            Self {
                app,
                sim,
                id,
                _dir: dir,
            }
        }

        /// The file arrives in single bytes, much too slowly.
        fn drip(&self, path: &str) {
            self.sim.device.edit_file(path, &[b'7'; 5000]);
            let how = Drip::of(1, Duration::from_millis(40));
            let mut state = self.sim.device.state();
            state.dripping.insert(path.into(), how);
        }

        async fn round(&self, time: u64, patience: u64) -> DataWay {
            let job = queued(JobKind::Data, &self.id, Reason::Schedule, "");
            assert!(self.app.jobs.enter(&key_of(&self.id), job).is_ok());
            let limits = Limits {
                time: Duration::from_millis(time),
                patience: Duration::from_millis(patience),
            };
            work(&self.app, &self.id, false, limits).await.unwrap();
            let id = self.id.clone();
            let find = move |c: &mut _| Ok(data_way(c, &id)?.unwrap());
            self.app.db.run(find).await.unwrap()
        }

        async fn totals(&self) -> (u32, u32) {
            let id = self.id.clone();
            let totals = self.app.db.run(move |c| data_totals(c, &id)).await.unwrap();
            (totals.recipes, totals.logs)
        }

        async fn changes(&self) -> usize {
            let all = self
                .app
                .db
                .run(|c| events(c, None, None, 100))
                .await
                .unwrap();
            let changes = all.iter().filter(|e| e.kind == "data.recipe_changed");
            changes.count()
        }
    }

    fn files(way: &DataWay, reason: DataGapReason) -> Vec<&str> {
        let gaps = way.gaps.iter().filter(|g| g.reason == reason);
        gaps.flat_map(|g| g.files.iter().map(|f| &**f)).collect()
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn the_end_of_the_time_ends_a_transfer_and_the_rest_stays() {
        let p = Plant::new().await;
        p.sim.device.edit_file("/RECIPE/a.csv", b"1");
        // The last of the recipes; it had most of the time for itself.
        p.drip("/RECIPE/z.csv");
        let began = Instant::now();
        let way = p.round(4000, 60_000).await;
        assert!(began.elapsed() < Duration::from_secs(16));
        assert_eq!(way.error_text, None);
        assert_eq!(files(&way, DataGapReason::Slow), ["RECIPE/z.csv"]);
        let later = files(&way, DataGapReason::Later);
        assert!(later.contains(&"ALARM/20261228.csv"), "{later:?}");
        assert_eq!((way.failures, p.totals().await), (0, (1, 0)));
        assert!(way.done_at.is_some() && !way.begins);

        // Next time it comes last, so the logs have their turn.
        let way = p.round(4000, 60_000).await;
        assert_eq!(files(&way, DataGapReason::Slow), ["RECIPE/z.csv"]);
        assert_eq!(files(&way, DataGapReason::Later), [""; 0]);
        assert_eq!(p.totals().await, (1, 2));
        // The panel had it from the beginning.
        p.sim.device.state().dripping.clear();
        let way = p.round(60_000, 60_000).await;
        assert_eq!((way.gaps, p.totals().await), (vec![], (2, 2)));
        assert_eq!(p.changes().await, 0);
        assert_eq!(p.sim.device.state().open, 0);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_panel_that_only_drips_is_left_soon() {
        let p = Plant::new().await;
        for n in 1..=5 {
            p.drip(&format!("/RECIPE/{n}.csv"));
        }
        for path in ["/RECIPE/Ekmek.csv", "/ALARM/20261228.csv"] {
            p.drip(path);
        }
        p.drip("/HMI-000/screen.bmp");
        let way = p.round(60_000, 500).await;
        assert_eq!(way.error_code.as_deref(), Some("device_io"));
        assert_eq!(files(&way, DataGapReason::Slow).len(), SLOW);
        assert_eq!((way.failures, way.done_at), (1, None));
        assert!(way.due_at.is_some(), "it tries again by itself");
        // The others get their turn, and what was slow before is not forgotten.
        let way = p.round(60_000, 500).await;
        assert_eq!(files(&way, DataGapReason::Slow).len(), 2 * SLOW);
        assert_eq!(p.totals().await, (0, 0));

        p.sim.device.state().dripping.clear();
        let way = p.round(60_000, 500).await;
        assert_eq!((way.gaps, way.error_code), (vec![], None));
        assert_eq!((p.totals().await, p.changes().await), ((6, 2), 0));
    }
}
