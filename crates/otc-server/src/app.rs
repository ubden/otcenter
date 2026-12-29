use std::{ops::Deref, path::PathBuf, sync::Arc, time::Duration};

use otc_core::{Credentials, Driver, Endpoint, Severity};
use otc_store::{Db, Device, Vault, setting};
use serde_json::Value;
use tokio::sync::broadcast;

use crate::{
    auth::LoginGuard,
    demo::Demo,
    error::{ApiError, ApiResult},
    library::Library,
    live::Live,
    monitor::Monitor,
};

pub struct Config {
    pub dir: PathBuf,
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
        })))
    }

    /// Starts background work: the demo plant when it was chosen, then monitoring.
    pub async fn start(&self) {
        if matches!(
            self.db.run(|c| setting::<bool>(c, "demo")).await,
            Ok(Some(true))
        ) {
            crate::demo::start(self).await;
        }
        tokio::spawn(crate::monitor::run(self.clone()));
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
}
