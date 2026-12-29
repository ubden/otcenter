use std::{
    ops::Deref,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

use otc_core::{Credentials, Driver, Endpoint, Severity};
use otc_store::{Archive, Db, Device, Vault, close_interrupted_jobs, device, setting};
use serde_json::Value;
use tokio::sync::broadcast;

use crate::{
    auth::LoginGuard,
    cards::{CardAccess, Cards},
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
};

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
    pub archives: Archives,
    pub network: Network,
    pub screens: Screens,
    pub pins: Pins,
}

/// The archive in the backup folder; the same one for as long as the folder stays the same.
#[derive(Default)]
pub struct Archives(Mutex<Option<(String, Archive)>>);

impl Archives {
    pub fn get(&self, dir: &str) -> Archive {
        let mut current = self.0.lock().unwrap();
        match &*current {
            Some((d, archive)) if d == dir => archive.clone(),
            _ => {
                let archive = Archive::new(Path::new(dir));
                *current = Some((dir.into(), archive.clone()));
                archive
            }
        }
    }
}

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
    pub async fn open(config: Config) -> Result<Self, Box<dyn std::error::Error>> {
        let cards = CardAccess {
            tool: std::env::var_os("OTC_CARD_TOOL").map(Into::into),
            trial_only: false,
        };
        Self::open_with(config, cards).await
    }

    /// Like [`App::open`], with another way to memory cards.
    pub async fn open_with(
        config: Config,
        cards: CardAccess,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let dir = config.dir;
        std::fs::create_dir_all(&dir)
            .map_err(|e| format!("cannot use the data folder {}: {e}", dir.display()))?;
        Ok(Self(Arc::new(Inner {
            db: Db::open(&dir.join("otcenter.db"))?,
            vault: Vault::open(&dir)?,
            library: Library::load()?,
            dir,
            live: broadcast::channel(1024).0,
            monitor: Monitor::default(),
            logins: LoginGuard::default(),
            demo: Demo::default(),
            jobs: Jobs::default(),
            cards: Cards::new(cards),
            loads: Loads::new(config.loads),
            archives: Archives::default(),
            network: Network::default(),
            screens: Screens::default(),
            pins: Pins::default(),
        })))
    }

    /// Starts background work: the demo plant when it was chosen, then monitoring.
    pub async fn start(&self) {
        if let Err(e) = self.db.run(|c| close_interrupted_jobs(c)).await {
            tracing::error!("cannot close interrupted jobs: {e}");
        }
        // Before anybody can start a new one.
        if let Err(e) = crate::load::recover(self).await {
            tracing::error!("cannot close interrupted loads: {} {}", e.code, e.detail);
        }
        if matches!(
            self.db.run(|c| setting::<bool>(c, "demo")).await,
            Ok(Some(true))
        ) {
            crate::demo::resume(self).await;
        }
        tokio::spawn(crate::cards::recover(self.clone()));
        tokio::spawn(crate::monitor::run(self.clone()));
        tokio::spawn(crate::schedule::run(self.clone()));
        tokio::spawn(crate::watcher::run(self.clone()));
        tokio::spawn(crate::network::run(self.clone()));
        tokio::spawn(crate::screens::run(self.clone()));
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
    pub async fn endpoint(&self, d: &Device) -> ApiResult<(Arc<dyn Driver>, Endpoint)> {
        let driver = d
            .driver
            .as_deref()
            .filter(|_| !d.host.is_empty())
            .and_then(otc_drivers::by_id);
        let driver = driver.ok_or_else(|| ApiError::conflict("not_monitored"))?;
        let mut ep = Endpoint::new(&d.host);
        ep.port = d.port;
        ep.timeout = Duration::from_secs(3);
        ep.options = d.options.clone();
        if let Some(id) = d.secret_id.clone() {
            let vault = self.vault.clone();
            let password = self.db.run(move |c| vault.get(c, &id)).await?;
            ep.credentials = Some(Credentials {
                username: d.username.clone(),
                password,
            });
        }
        Ok((driver, ep))
    }

    /// How a device is reached now, for `leave`. Nothing when it is not reached at all.
    pub async fn connection(&self, id: &str) -> Option<(Arc<dyn Driver>, Endpoint)> {
        let id = id.to_string();
        let d = self.db.run(move |c| device(c, &id)).await.ok()?;
        self.endpoint(&d).await.ok()
    }

    /// After a change: tells the driver when the device is no longer reached the way it was
    /// `before`. Nobody waits for the answer, because the device may be gone already.
    pub async fn leave(&self, before: Option<(Arc<dyn Driver>, Endpoint)>, id: &str) {
        let Some((driver, old)) = before else { return };
        let way = |driver: &Arc<dyn Driver>, ep: &Endpoint| {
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
        let now = self.connection(id).await;
        if now.is_some_and(|(d, ep)| way(&d, &ep) == way(&driver, &old)) {
            return;
        }
        tokio::spawn(async move {
            if let Err(e) = driver.leave(&old).await {
                tracing::info!("could not sign out at {}: {e}", old.host);
            }
        });
    }
}
