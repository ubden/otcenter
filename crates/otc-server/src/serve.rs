//! One server on one data folder, from the start to a clean end. The same for the window of
//! a person and for the Windows service.

use std::{
    fs::{File, TryLockError},
    future::Future,
    io::ErrorKind,
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use axum::Router;
use otc_service::Failed;
use otc_store::StoreError;
use tokio::{net::TcpListener, sync::oneshot, time::timeout};

use crate::{App, Config, LoadPace, UpdateAccess, app::chosen_cards, router};

/// For running work and open connections at the end. Windows waits 20 seconds for a service.
const PATIENCE: Duration = Duration::from_secs(12);
/// A program that the server itself writes into a controller is waited for as long as it moves on.
/// The longest time without a sign is the restart of an S7-1500, five minutes. The service tells
/// Windows meanwhile that it is still ending; systemd and launchd wait longer than this.
const SILENCE: Duration = Duration::from_secs(8 * 60);
const LONGEST_WRITE: Duration = Duration::from_secs(130 * 60);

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

/// This server works with this data now, whoever has started it. The next update wants to know.
fn note_success(dir: &Path) {
    let noted = otc_store::Db::forget_copies(&dir.join("otcenter.db"));
    #[cfg(windows)]
    let noted = crate::previous::note_last(dir, noted);
    if let Err(e) = noted {
        tracing::warn!("cannot note that this version works: {e}");
    }
}

/// The program that Windows starts as the server, with a colon before it.
fn registered() -> String {
    #[cfg(windows)]
    if let Ok(Some((program, _))) = otc_service::command(otc_service::SERVER) {
        return format!(": {}", program.display());
    }
    String::new()
}

/// Why the data cannot be opened, with what a person can do about it.
pub fn unopened(dir: &Path, e: impl Into<Box<dyn std::error::Error>>) -> Failed {
    let at = dir.join("otcenter.db");
    let at = at.display();
    let e = e.into();
    match e.downcast_ref() {
        Some(StoreError::NotFound("database")) => Failed::new(
            Failed::OTHER,
            format!("{at} yok. Veri klasörünü --data ile verin."),
            format!("There is no {at}. Name the data folder with --data."),
        ),
        Some(StoreError::Conflict("database_from_earlier_version")) => {
            let program = registered();
            Failed::new(
                Failed::OTHER,
                format!(
                    "{at} önceki bir sürümün biçiminde. Sunucu hâlâ o sürüm olabilir, bu yüzden hiçbir şey değiştirilmedi. Komutu sunucunun çalıştırdığı programla verin{program}"
                ),
                format!(
                    "{at} still has the format of an earlier version. The server may still be that one, so nothing was changed. Give the command with the program that the server runs{program}"
                ),
            )
        }
        Some(StoreError::Conflict("database_missing")) => Failed::new(
            Failed::OTHER,
            format!(
                "{at} yok, ama yanında kopyaları duruyor. Boş bir veritabanıyla başlamak yerine duruldu. Kopyalardan birine (otcenter.db.v ve sayı) bu adı verin; gerçekten baştan başlamak istiyorsanız kopyaları başka bir klasöre taşıyın."
            ),
            format!(
                "{at} is missing, but copies of it lie there. OTCenter does not begin with an empty one instead. Give this name to one of the copies (otcenter.db.v and a number), or move them to another folder if you really want to begin anew."
            ),
        ),
        Some(StoreError::Conflict("database_from_newer_version")) => Failed::new(
            Failed::OTHER,
            format!(
                "{at} ile OTCenter'ın daha yeni bir sürümü çalışmış; bu sürüm onu açamaz. Yeni sürümü kurun."
            ),
            format!(
                "A newer version of OTCenter has worked with {at}, and this one cannot open it. Install the newer version."
            ),
        ),
        _ => Failed::other(e),
    }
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
        if cfg!(unix) && e.kind() == ErrorKind::PermissionDenied {
            return Failed::new(
                Failed::ADDRESS,
                format!(
                    "{listen} adresi açılamadı; 1024'ten küçük portlar yöneticiye ayrılmıştır, 8470 gibi daha büyük bir port seçin: {e}"
                ),
                format!(
                    "Cannot open {listen}; ports below 1024 are kept for the administrator, choose a higher one such as 8470: {e}"
                ),
            );
        }
        // Windows also keeps ports for itself and then refuses them.
        let is_taken = matches!(e.kind(), ErrorKind::AddrInUse | ErrorKind::PermissionDenied);
        Failed::new(
            if is_taken {
                Failed::ADDRESS
            } else {
                Failed::OTHER
            },
            format!("{listen} adresi açılamadı; başka bir program kullanıyor olabilir: {e}"),
            format!("Cannot open {listen}; another program may be using it: {e}"),
        )
    };
    let listener = TcpListener::bind(listen).await.map_err(taken)?;
    let address = listener.local_addr()?;
    let loads = LoadPace::default();
    let data = dir.clone();
    let config = Config { dir, loads };
    let app = App::open_from(config, chosen_cards(), UpdateAccess::default()).await;
    let app = app.map_err(|e| unopened(&data, e))?;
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
    tokio::task::spawn_blocking(move || note_success(&data));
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
    // A controller must not be left with half a program because somebody restarts the server.
    if app.jobs.is_writing_back() {
        tracing::warn!("waiting for a program that is being written into a device");
        let _ = timeout(LONGEST_WRITE, app.written(SILENCE)).await;
    }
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

    #[test]
    fn a_person_learns_what_to_do_about_a_database_that_is_refused() {
        let of = |code| unopened(Path::new("data"), StoreError::Conflict(code)).text;
        for (code, says) in [
            (
                "database_missing",
                ["Kopyalardan birine", "one of the copies"],
            ),
            (
                "database_from_newer_version",
                ["Yeni sürümü kurun", "Install the newer"],
            ),
            (
                "database_from_earlier_version",
                ["sunucunun çalıştırdığı", "the program that the server runs"],
            ),
        ] {
            let text = of(code);
            assert!(says.iter().all(|word| text.contains(word)), "{text}");
        }
        assert!(of("something else").contains("something else"));
    }
}
