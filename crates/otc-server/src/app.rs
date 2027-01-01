use std::{
    ops::Deref,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, Weak},
    time::{Duration, Instant},
};

use otc_core::{Credentials, Driver, Endpoint, Severity};
use otc_store::{Archive, Db, Device, ProgramWay, Vault, close_interrupted_jobs, device, setting};
use serde_json::Value;
use tokio::sync::broadcast;

use crate::{
    auth::LoginGuard,
    cards::{CardAccess, Cards},
    copies::{Copies, Helper},
    demo::Demo,
    error::{ApiError, ApiResult},
    jobs::Jobs,
    library::Library,
    live::Live,
    load::{LoadPace, Loads},
    monitor::Monitor,
    network::Network,
    pins::Pins,
    screens::Screens,
    tools::{self, Tools},
    update::{UpdateAccess, Updates},
};

/// A driver and where it finds its device.
pub type Connection = (Arc<dyn Driver>, Endpoint);

pub struct Config {
    pub dir: PathBuf,
    /// How long the steps of a load into a board may take.
    pub loads: LoadPace,
}

pub struct Inner {
    pub db: Db,
    pub vault: Vault,
    pub dir: PathBuf,
    pub library: Library,
    pub live: broadcast::Sender<Live>,
    pub monitor: Monitor,
    pub logins: LoginGuard,
    pub demo: Demo,
    pub jobs: Jobs,
    pub cards: Cards,
    pub loads: Loads,
    pub copies: Copies,
    pub archives: Archives,
    pub network: Network,
    pub screens: Screens,
    pub pins: Pins,
    pub updates: Updates,
    /// Held while a network is searched, because only one search runs at a time.
    pub searching: Arc<tokio::sync::Mutex<()>>,
    pub tools: Tools,
}

/// The way to memory cards, with the program for them that the environment may name.
pub fn chosen_cards() -> CardAccess {
    CardAccess {
        tool: std::env::var_os("OTC_CARD_TOOL").map(Into::into),
        ..CardAccess::default()
    }
}

/// The archive in the backup folder; the same one for as long as the folder stays the same.
#[derive(Default)]
pub struct Archives(Mutex<Option<(String, Archive)>>);

/// Shared state of the running server.
#[derive(Clone)]
pub struct App(Arc<Inner>);

impl Deref for App {
    type Target = Inner;
    fn deref(&self) -> &Inner {
        &self.0
    }
}

impl App {
    /// Never asks GitHub for new versions, and neither does [`App::open_with`]: tests and
    /// commands use these. The server itself is opened with [`App::open_from`].
    pub async fn open(config: Config) -> Result<Self, Box<dyn std::error::Error>> {
        Self::open_with(config, chosen_cards()).await
    }

    /// Like [`App::open`], with another way to memory cards.
    pub async fn open_with(
        config: Config,
        cards: CardAccess,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Self::open_from(config, cards, UpdateAccess::nowhere()).await
    }

    /// Like [`App::open_with`], with a place where releases are.
    pub async fn open_from(
        config: Config,
        cards: CardAccess,
        updates: UpdateAccess,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let dir = config.dir;
        std::fs::create_dir_all(&dir)
            .map_err(|e| format!("cannot use the data folder {}: {e}", dir.display()))?;
        // The database comes last: when this program has raised it, an earlier one cannot read
        // it any more. Whatever can fail has to fail before that.
        let vault = Vault::open(&dir)?;
        let library = Library::load()?;
        let db = Db::open(&dir.join("otcenter.db"))?;
        match db.kept() {
            Some(Ok(copy)) => tracing::info!(
                "the database has a new format now; as it was before it lies in {}",
                copy.display()
            ),
            Some(Err(e)) => tracing::error!(
                "the database has a new format now, and it could not be copied before: {e}"
            ),
            None => {}
        }
        Ok(Self(Arc::new(Inner {
            db,
            vault,
            library,
            dir,
            live: broadcast::channel(1024).0,
            monitor: Monitor::default(),
            logins: LoginGuard::default(),
            demo: Demo::default(),
            jobs: Jobs::default(),
            cards: Cards::new(cards),
            loads: Loads::new(config.loads),
            copies: Copies::default(),
            archives: Archives::default(),
            network: Network::default(),
            screens: Screens::default(),
            pins: Pins::default(),
            updates: Updates::new(updates),
            searching: Arc::default(),
            tools: Tools::default(),
        })))
    }

    /// The app that something outside of it remembers, unless it has ended.
    pub fn again(weak: &Weak<Inner>) -> Option<Self> {
        weak.upgrade().map(Self)
    }

    pub fn archive_in(&self, dir: &str) -> Archive {
        let mut current = self.archives.0.lock().unwrap();
        match &*current {
            Some((d, archive)) if d == dir => archive.clone(),
            _ => {
                let helper = Arc::new(Helper(Arc::downgrade(&self.0)));
                let archive = Archive::new(Path::new(dir)).with_rescue(helper);
                *current = Some((dir.into(), archive.clone()));
                archive
            }
        }
    }

    /// Starts background work: the demo plant when it was chosen, then monitoring.
    pub async fn start(&self) {
        self.settle().await;
        if let Err(e) = crate::update::look_back(self).await {
            tracing::error!("cannot tell how the last update went: {e}");
        }
        tokio::spawn(crate::monitor::run(self.clone()));
        tokio::spawn(crate::schedule::run(self.clone()));
        tokio::spawn(crate::copies::run(self.clone()));
        tokio::spawn(crate::panel_data::run(self.clone()));
        tokio::spawn(crate::watcher::run(self.clone()));
        tokio::spawn(crate::network::run(self.clone()));
        tokio::spawn(crate::screens::run(self.clone()));
        tokio::spawn(crate::update::run(self.clone()));
    }

    /// Brings the work into order that the database knows of, at the start and after a
    /// restore.
    pub async fn settle(&self) {
        if let Err(e) = self.db.run(|c| close_interrupted_jobs(c)).await {
            tracing::error!("cannot close interrupted jobs: {e}");
        }
        // Before anybody can start a new one.
        if let Err(e) = crate::load::recover(self).await {
            tracing::error!("cannot close interrupted loads: {} {}", e.code, e.detail);
        }
        if let Err(e) = crate::writeback::recover(self).await {
            tracing::error!("cannot close interrupted restores: {} {}", e.code, e.detail);
        }
        if matches!(
            self.db.run(|c| setting::<bool>(c, "demo")).await,
            Ok(Some(true))
        ) {
            crate::demo::resume(self).await;
        }
        tokio::spawn(crate::cards::recover(self.clone()));
    }

    /// At the end of the server: tells running work to stop and waits for what ends soon.
    /// The rest is found again at the next start. The second copy goes on there where it was,
    /// and a load that has not restarted the board has changed nothing.
    pub async fn stop(&self) {
        // It would be cut off as soon as the last of the others has ended.
        self.jobs.end();
        self.copies.restores.stop();
        self.copies.pause();
        while self.copies.restores.is_running()
            || self.copies.is_at_work()
            || crate::cards::is_stopping(self)
            || self.jobs.is_restarting()
            || self.jobs.is_writing_back()
        {
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }

    /// Returns when no stored program is on its way into a device any more, or when nothing has
    /// moved for the time of `silence`.
    pub async fn written(&self, silence: Duration) {
        let mut last = (self.jobs.writing_back(), Instant::now());
        while !last.0.is_empty() && last.1.elapsed() < silence {
            tokio::time::sleep(Duration::from_millis(100)).await;
            let now = self.jobs.writing_back();
            if now != last.0 {
                last = (now, Instant::now());
            }
        }
    }

    pub fn publish(&self, message: Live) {
        // An error only means that no browser is open.
        let _ = self.live.send(message);
    }

    /// Stores an event and shows it in every open window.
    pub async fn event(
        &self,
        device_id: Option<String>,
        kind: &'static str,
        severity: Severity,
        data: Value,
    ) -> ApiResult<()> {
        let e = self
            .db
            .run(move |c| otc_store::add_event(c, device_id.as_deref(), kind, severity, data))
            .await?;
        self.publish(Live::Event(e));
        Ok(())
    }

    /// The driver and address of a monitored device.
    pub async fn endpoint(&self, d: &Device) -> ApiResult<Connection> {
        let main = ProgramWay {
            driver: d.driver.clone().unwrap_or_default(),
            port: d.port,
            options: d.options.clone(),
            username: d.username.clone(),
            has_password: d.has_password,
            secret_id: d.secret_id.clone(),
        };
        self.reach(&d.host, main).await
    }

    /// The way to the program, which is the one to the device unless it has its own.
    pub async fn program_endpoint(&self, d: &Device) -> ApiResult<Connection> {
        match &d.program {
            Some(way) => self.reach(&d.host, way.clone()).await,
            None => self.endpoint(d).await,
        }
    }

    async fn reach(&self, host: &str, way: ProgramWay) -> ApiResult<Connection> {
        let needs_host = way.driver != tools::DRIVER_ID;
        let driver = tools::driver(&way.driver).filter(|_| !host.is_empty() || !needs_host);
        let driver = driver.ok_or_else(|| ApiError::conflict("not_monitored"))?;
        let mut ep = Endpoint::new(host);
        ep.port = way.port;
        ep.timeout = Duration::from_secs(3);
        ep.options = way.options;
        if let Some(id) = way.secret_id {
            let vault = self.vault.clone();
            let password = self.db.run(move |c| vault.get(c, &id)).await?;
            ep.credentials = Some(Credentials {
                username: way.username,
                password,
            });
        }
        Ok((driver, ep))
    }

    /// How a device is reached now, for `leave`. Nothing when it is not reached at all.
    pub async fn connections(&self, id: &str) -> Vec<Connection> {
        let id = id.to_string();
        let Ok(d) = self.db.run(move |c| device(c, &id)).await else {
            return vec![];
        };
        let program = match d.program {
            Some(_) => self.program_endpoint(&d).await.ok(),
            None => None,
        };
        self.endpoint(&d)
            .await
            .ok()
            .into_iter()
            .chain(program)
            .collect()
    }

    /// After a change: tells the drivers when the device is no longer reached the way it was
    /// `before`. Nobody waits for the answer, because the device may be gone already.
    pub async fn leave(&self, before: Vec<Connection>, id: &str) {
        let way = |(driver, ep): &Connection| {
            let login = ep.credentials.as_ref();
            let login = login.map(|c| (c.username.clone(), c.password.clone()));
            (
                driver.info().id,
                ep.host.clone(),
                ep.port,
                ep.options.clone(),
                login,
            )
        };
        let now: Vec<_> = self.connections(id).await.iter().map(way).collect();
        for (driver, old) in before.into_iter().filter(|c| !now.contains(&way(c))) {
            tokio::spawn(async move {
                if let Err(e) = driver.leave(&old).await {
                    tracing::info!("could not sign out at {}: {e}", old.host);
                }
            });
        }
    }
}
