//! One server on one data folder, from the start to a clean end. The same for the window of
//! a person and for the Windows service.

use std::{
    fs::{File, TryLockError},
    future::Future,
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use axum::Router;
use otc_service::Failed;
use tokio::{net::TcpListener, sync::oneshot, time::timeout};

use crate::{App, Config, LoadPace, UpdateAccess, app::chosen_cards, router};

/// For running work and open connections at the end. Windows waits 20 seconds for a service.
const PATIENCE: Duration = Duration::from_secs(12);

static SERVICE: AtomicBool = AtomicBool::new(false);

/// Whether Windows runs this server under an account of its own.
pub fn is_service() -> bool {
    SERVICE.load(Ordering::Relaxed)
}

#[cfg(windows)]
pub fn become_service() {
    SERVICE.store(true, Ordering::Relaxed);
}

/// Two servers on the same folder would take each other's work for leftovers. The lock ends
/// with this program, however it ends.
pub struct DataLock(#[expect(dead_code, reason = "only held")] File);

impl DataLock {
    pub fn take(dir: &Path) -> Result<Self, Failed> {
        let at = dir.display();
        let unusable = |e: std::io::Error| {
            Failed::new(
                Failed::OTHER,
                format!("Veri klasörü kullanılamıyor: {at}: {e}"),
                format!("Cannot use the data folder {at}: {e}"),
            )
        };
        std::fs::create_dir_all(dir).map_err(unusable)?;
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(dir.join("otcenter.lock"))
            .map_err(unusable)?;
        match file.try_lock() {
            Ok(()) => Ok(Self(file)),
            Err(TryLockError::WouldBlock) => Err(Failed::new(
                Failed::IN_USE,
                format!(
                    "Başka bir OTCenter bu veri klasörüyle çalışıyor: {at}. Önce onu durdurun: hizmeti ya da açık olan pencereyi."
                ),
                format!(
                    "Another OTCenter works with this data folder: {at}. Stop it first: the service, or the window it runs in."
                ),
            )),
            Err(TryLockError::Error(e)) => Err(unusable(e)),
        }
    }
}

/// Only this computer reaches the unencrypted pages.
pub fn check_address(listen: SocketAddr) -> Result<(), Failed> {
    if listen.ip().is_loopback() {
        return Ok(());
    }
    Err(Failed::new(
        Failed::OTHER,
        "Bu adres yalnızca sunucu bilgisayarın kendisi içindir, 127.0.0.1 kullanın. Ağdan erişim ayarlardan açılır ve şifrelidir.",
        "This address is only for the server computer itself, use 127.0.0.1. Access from the network is switched on in the settings and is encrypted.",
    ))
}

/// Runs the server until `stop`. `ready` learns the address when people can use it. The lock
/// comes back at the end: work that cannot be interrupted may still write for a moment, so it
/// has to be held until the runtime has ended.
pub async fn serve(
    dir: PathBuf,
    listen: SocketAddr,
    ready: impl FnOnce(SocketAddr),
    stop: impl Future<Output = ()>,
) -> Result<DataLock, Failed> {
    check_address(listen)?;
    let alone = DataLock::take(&dir)?;
    // Before the database is opened: a server that nobody can reach must not begin to work.
    let taken = |e: std::io::Error| {
        Failed::new(
            Failed::OTHER,
            format!("{listen} adresi açılamadı; başka bir program kullanıyor olabilir: {e}"),
            format!("Cannot open {listen}; another program may be using it: {e}"),
        )
    };
    let listener = TcpListener::bind(listen).await.map_err(taken)?;
    let address = listener.local_addr()?;
    let loads = LoadPace::default();
    let config = Config { dir, loads };
    let app = App::open_from(config, chosen_cards(), UpdateAccess::default()).await;
    let app = app.map_err(Failed::other)?;
    app.start().await;

    let (end, ended) = oneshot::channel::<()>();
    let pages: Router = router(app.clone());
    let served = axum::serve(
        listener,
        pages.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async {
        let _ = ended.await;
    });
    let mut served = tokio::spawn(served.into_future());
    tracing::info!("OTCenter is ready at http://{address}");
    ready(address);
    tokio::select! {
        failed = &mut served => {
            failed??;
            return Ok(alone);
        }
        () = stop => {}
    }
    tracing::info!("OTCenter is stopping");
    drop(end);
    // Somebody may be in the middle of a long download; nobody waits for that.
    let _ = timeout(PATIENCE, async { tokio::join!(app.stop(), &mut served) }).await;
    served.abort();
    tracing::info!("OTCenter has stopped");
    Ok(alone)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_data_folder_has_one_owner() {
        let dir = tempfile::tempdir().unwrap();
        let inner = dir.path().join("new");
        let first = DataLock::take(&inner).unwrap();
        let e = DataLock::take(&inner).err().unwrap();
        assert_eq!(e.code, Failed::IN_USE);
        assert!(e.text.starts_with("Başka bir OTCenter"), "{e}");
        assert!(e.text.contains("\nAnother OTCenter"), "{e}");
        drop(first);
        DataLock::take(&inner).unwrap();
    }
}
