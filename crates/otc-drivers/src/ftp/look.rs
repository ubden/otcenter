//! Looks that are repeated while the plant runs: is the file server there, and did the
//! stored files change.
//!
//! Each connection takes one of a few places. A full M241 closes the session of somebody
//! else for it, and an Omron shuts out a client that comes too often. So the file server
//! is visited rarely, and in between the device only gets a ping.

use std::{
    collections::{BTreeMap, HashMap},
    sync::{LazyLock, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use otc_core::{
    Condition, Confidence, Diagnostic, DriverError, DriverResult, Endpoint, Fingerprint,
    HealthReport, Severity, Text, sha256_hex,
};
use tokio::time::Instant;

use super::{
    client::FtpClient,
    listing::{Entry, Kind},
    place::is_plain,
    profile::{APPLICATION, BOOT, BOOT_CHECK, Brand, CRASH, Profile, SYSTEM_LOG, VERSION, fits},
    settings::key,
};
use crate::ping::ping;

/// An Omron that shut somebody out wants to be left alone for ten minutes.
const SPACING: Duration = Duration::from_secs(10 * 60);
/// For a file server that fails although the device is there.
const RETRY: Duration = Duration::from_secs(60);
const MOST_CRASHES: usize = 10;
/// Larger than any checksum or version file.
const SMALL: u64 = 64 << 10;

struct Visit {
    at: Instant,
    holds: Duration,
    /// Without it, a lost device is only noticed at the next visit.
    answers_ping: bool,
    result: DriverResult<HealthReport>,
}

static VISITS: LazyLock<Mutex<HashMap<String, Visit>>> = LazyLock::new(Mutex::default);

fn visits() -> MutexGuard<'static, HashMap<String, Visit>> {
    VISITS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn forget(ep: &Endpoint) {
    visits().remove(&key(ep));
}

pub async fn health(ep: &Endpoint, profiles: &'static [Profile]) -> DriverResult<HealthReport> {
    let key = key(ep);
    let last = (visits().get(&key))
        .filter(|v| v.at.elapsed() < v.holds)
        .map(|v| (v.answers_ping, v.result.clone()));
    if let Some((answers_ping, result)) = last
        && (!answers_ping || ping(ep).await.is_ok())
    {
        return result;
    }
    let crashes = visit(ep, profiles).await;
    let answers_ping = ping(ep).await.is_ok();
    let result = crashes.map(|crashes| report(crashes, answers_ping));
    let mut visits = visits();
    visits.retain(|_, v| v.at.elapsed() < 2 * SPACING);
    let fails = |r: &DriverResult<_>| matches!(r, Err(e) if e.is_transient());
    let holds = match visits.remove(&key) {
        _ if !fails(&result) => SPACING,
        // The device is gone, and its return shall not be missed.
        _ if !answers_ping => return result,
        Some(before) if fails(&before.result) => match profiles[0].brand {
            Brand::Omron => SPACING,
            _ => RETRY,
        },
        // Once may be bad luck.
        _ => Duration::ZERO,
    };
    visits.insert(
        key,
        Visit {
            at: Instant::now(),
            holds,
            answers_ping,
            result: result.clone(),
        },
    );
    result
}

/// Signs in once and returns the crash records of a Modicon.
async fn visit(ep: &Endpoint, profiles: &'static [Profile]) -> DriverResult<Vec<Entry>> {
    let mut c = FtpClient::open(ep, profiles).await?;
    let crashes = match c.settings.profile.brand {
        // The controller answers even if this folder stays closed or a firewall holds the
        // list back, so a failure here is not one of the device.
        Brand::Schneider => crashes(&mut c).await.unwrap_or_default(),
        _ => vec![],
    };
    c.leave().await;
    Ok(crashes)
}

async fn crashes(c: &mut FtpClient) -> DriverResult<Vec<Entry>> {
    if c.enter(SYSTEM_LOG).await?.is_err() {
        return Ok(vec![]);
    }
    let mut files = c.list().await?.map(|l| l.entries).unwrap_or_default();
    files.retain(|f| f.kind == Kind::File && fits(CRASH, &f.name) && is_plain(&f.name));
    files.truncate(MOST_CRASHES);
    Ok(files)
}

fn report(crashes: Vec<Entry>, answers_ping: bool) -> HealthReport {
    let info = |code: &str, tr: String, en: String| Diagnostic {
        severity: Severity::Info,
        code: code.into(),
        text: Text::new(tr, en),
    };
    let (tr, en) = match answers_ping {
        true => (
            "Aradaki denetimler ping iledir.",
            "In between, the device only gets a ping.",
        ),
        false => (
            "Cihaz ping'e yanıt vermiyor; bu yüzden bağlantı koparsa geç fark edilir.",
            "The device does not answer a ping, so a lost connection is noticed late.",
        ),
    };
    let mut diagnostics = vec![info(
        "FTP",
        format!(
            "Yalnızca dosya sunucusunun yanıtı görüldü; çalışma durumu FTP ile okunamaz. Sunucuya en çok on dakikada bir bağlanılır. {tr}"
        ),
        format!(
            "Only an answer of the file server was seen; FTP does not tell the operating state. The server is visited at most every ten minutes. {en}"
        ),
    )];
    diagnostics.extend(crashes.into_iter().map(|file| {
        let when = match file.date.as_str() {
            "" => String::new(),
            date => format!(" ({date})"),
        };
        info(
            &file.name,
            format!("Kontrolcüde bir çökme kaydı duruyor{when}. Eski olabilir; içeriği Schneider desteği içindir."),
            format!("The controller keeps a crash record{when}. It may be old; its content is meant for Schneider support."),
        )
    }));
    HealthReport {
        condition: Condition::Reachable,
        diagnostics,
        ..HealthReport::default()
    }
}

/// The control file of the firmware. An M262 has none.
pub async fn version(c: &mut FtpClient) -> DriverResult<Option<Vec<u8>>> {
    let (folder, wanted) = VERSION;
    if c.enter(folder).await?.is_err() {
        return Ok(None);
    }
    let files = c.list().await?.map(|l| l.entries).unwrap_or_default();
    let is_wanted = |f: &&Entry| fits(wanted, &f.name) && f.size.is_none_or(|s| s <= SMALL);
    match files.iter().find(is_wanted) {
        Some(file) => Ok(c.fetch(&file.name, SMALL).await?.ok()),
        None => Ok(None),
    }
}

/// Name, size and date of the stored files. They say nothing about the program that runs.
pub async fn fingerprint(c: &mut FtpClient) -> DriverResult<Fingerprint> {
    let (method, folder) = match c.settings.profile.brand {
        Brand::Schneider => ("ftp-application-files", APPLICATION.to_owned()),
        _ => ("ftp-backup-files", c.settings.places[0].path.clone()),
    };
    let listing = match c.enter(&folder).await? {
        Ok(()) => c.list().await?,
        Err(reply) => Err(reply),
    };
    let entries = match (listing, c.settings.profile.brand) {
        (Ok(listing), _) => listing.entries,
        (Err(reply), _) if reply.is_temporary() => return Err(reply.not_now(&folder)),
        (Err(reply), Brand::Schneider) => {
            return Err(DriverError::Protected(format!(
                "the account cannot see {folder} ({})",
                reply.shown()
            )));
        }
        (Err(_), _) => vec![],
    };
    let mut parts = BTreeMap::new();
    for entry in entries {
        let table = c.settings.places.iter().find(|p| p.path == folder);
        let is_known = table.is_some_and(|p| p.folder.class_of(&entry.name).is_some());
        if entry.kind != Kind::File || !is_known {
            continue;
        }
        let Some(size) = c.size_of(&entry).await? else {
            return Err(DriverError::Unsupported(
                "the device does not tell the size of its files".into(),
            ));
        };
        let mut stamp = format!("{size} bytes, {}", entry.date);
        // Without the checksum the fingerprint would move although nothing was changed.
        if fits(BOOT_CHECK, &entry.name) && size <= SMALL {
            match c.fetch(&entry.name, SMALL).await? {
                Ok(bytes) if bytes.len() as u64 == size => {
                    stamp += &format!(", {}", sha256_hex(&bytes));
                }
                Ok(_) => {
                    return Err(DriverError::Precondition(format!(
                        "{} is being changed right now",
                        entry.name
                    )));
                }
                Err(reply) if reply.is_temporary() => return Err(reply.not_now(&entry.name)),
                Err(_) => {}
            }
        }
        parts.insert(entry.name, stamp);
    }
    let essential = c.settings.profile.essential.unwrap_or(BOOT);
    if !parts.keys().any(|name| fits(essential, name)) {
        return Err(DriverError::Unsupported(format!(
            "there is no {essential} in {folder}"
        )));
    }
    let joined: String = parts.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
    Ok(Fingerprint {
        method: method.into(),
        value: sha256_hex(joined.as_bytes()),
        confidence: Confidence::Hint,
        parts,
    })
}
