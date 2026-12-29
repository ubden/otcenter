//! The look before a load: what would be loaded, what runs now, and every reason against it.
//! Nothing is sent to the board.

use axum::{body::Bytes, http::StatusCode};
use otc_core::{DriverError, Endpoint};
use otc_drivers::mqtt::load::{self, Running, can_return};
use otc_store::{
    Device, RunningProgram, StoreError, Version, board_mac, device, files_of_format, note_board,
    note_program, running_program, version, version_files,
};
use serde::Serialize;
use ts_rs::TS;

use super::{
    key_of,
    program::{self, FORMAT, LoadProgram, choose, compare, mark},
};
use crate::{
    App,
    error::{ApiError, ApiResult},
    live::Live,
    network,
};

/// Only boards with our own library take programs this way.
const DRIVER: &str = "otc-node";

/// What the board says about itself.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct LoadBoard {
    pub chip: String,
    /// As major * 100 + minor; not every board tells it.
    pub revision: Option<u16>,
    pub mac: String,
    /// What it calls the program that it runs.
    pub elf: String,
    pub confirmed: bool,
}

/// A reason not to load, with the code and the detail of the error that starting would give.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct LoadDoubt {
    pub code: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct LoadLook {
    /// `null` when the version has no program that can be loaded.
    pub program: Option<LoadProgram>,
    /// `null` when the board could not be asked.
    pub board: Option<LoadBoard>,
    /// The stored version that the board runs now.
    pub running: Option<RunningProgram>,
    /// Otherwise the person has to accept that the board cannot go back to its old program.
    pub can_return: bool,
    /// Why nothing can be loaded now. Without any, only the person is still to be asked.
    pub doubts: Vec<LoadDoubt>,
}

/// Everything that is known about one version and one board.
pub struct Case {
    pub device: Device,
    pub version: Version,
    pub endpoint: Endpoint,
    pub program: Option<(LoadProgram, Bytes)>,
    pub board: Option<Running>,
    /// MAC address that was recorded for this device.
    pub recorded: Option<String>,
    /// The program that runs now lies in the history, undamaged.
    pub saved: bool,
    pub running: Option<RunningProgram>,
    /// Where the board reaches this server.
    pub server: Option<String>,
    pub doubts: Vec<ApiError>,
}

/// Turns a refusal into a doubt; what went wrong here is an error of its own.
fn note<T>(doubts: &mut Vec<ApiError>, found: ApiResult<T>) -> ApiResult<Option<T>> {
    match found {
        Ok(it) => Ok(Some(it)),
        Err(e) if e.status == StatusCode::INTERNAL_SERVER_ERROR => Err(e),
        Err(e) => {
            doubts.push(e);
            Ok(None)
        }
    }
}

pub async fn examine(app: &App, device_id: &str, version_id: &str) -> ApiResult<Case> {
    let (id, chosen) = (device_id.to_owned(), version_id.to_owned());
    let (device, version, files, recorded) = app
        .db
        .run(move |c| {
            Ok((
                device(c, &id)?,
                version(c, &chosen)?,
                version_files(c, &chosen)?,
                board_mac(c, &id)?,
            ))
        })
        .await?;
    if version.device_id != device.id {
        return Err(ApiError::invalid("invalid_version"));
    }
    if device.driver.as_deref() != Some(DRIVER) {
        return Err(ApiError::conflict("load_unsupported"));
    }
    let (_, endpoint) = app.endpoint(&device).await?;

    let mut doubts = vec![];
    if app.jobs.is_active(&key_of(&device.id)) {
        doubts.push(ApiError::conflict("load_busy"));
    }
    let program = match choose(files) {
        Ok(file) => read(app, &version, file).await,
        Err(e) => Err(e),
    };
    let program = note(&mut doubts, program)?;
    let board = load::running(&endpoint).await.map_err(|e| match e {
        DriverError::Unsupported(_) => ApiError::conflict("load_unreadable"),
        e => e.into(),
    });
    let board = note(&mut doubts, board)?;
    if let (Some((program, _)), Some(board)) = (&program, &board) {
        doubts.extend(compare(program, board));
    }
    let (mut saved, mut runs) = (false, None);
    if let Some(board) = &board {
        let identity = same_board(recorded.as_deref(), board);
        let known = note(&mut doubts, identity)?.is_some();
        let holder = holder(app, &device.id, &board.elf).await?;
        saved = holder.is_some();
        if !saved {
            doubts.push(ApiError::new(
                StatusCode::CONFLICT,
                "load_unknown_program",
                &board.elf,
            ));
        }
        if known && board.confirmed {
            settle(app, &device.id, Some(&board.elf), holder).await?;
            runs = running(app, &device.id).await?.filter(|_| saved);
        }
    }
    let server = note(&mut doubts, server_address(app, &device.host).await)?;
    Ok(Case {
        device,
        version,
        endpoint,
        program,
        board,
        recorded,
        saved,
        running: runs,
        server,
        doubts,
    })
}

pub async fn look(app: &App, device_id: &str, version_id: &str) -> ApiResult<LoadLook> {
    let case = examine(app, device_id, version_id).await?;
    let chip = case.board.as_ref().map(|b| b.chip.as_str());
    let chip = chip.or(case.program.as_ref().map(|(p, _)| p.chip.as_str()));
    Ok(LoadLook {
        can_return: chip.is_none_or(can_return),
        running: case.running,
        program: case.program.map(|(p, _)| p),
        board: case.board.map(|b| LoadBoard {
            chip: b.chip,
            revision: b.revision,
            mac: b.mac,
            elf: b.elf,
            confirmed: b.confirmed,
        }),
        doubts: case
            .doubts
            .into_iter()
            .map(|e| LoadDoubt {
                code: e.code,
                detail: e.detail,
            })
            .collect(),
    })
}

async fn read(
    app: &App,
    of: &Version,
    file: otc_store::VersionFile,
) -> ApiResult<(LoadProgram, Bytes)> {
    let (archive, of) = (app.archive().await?, of.clone());
    let read = tokio::task::spawn_blocking(move || -> ApiResult<_> {
        let bytes = archive.blobs.get(&file.sha256)?;
        let program = program::examine(&bytes, &of, file)?;
        Ok((program, Bytes::from(bytes)))
    });
    read.await.map_err(|_| StoreError::Task)?
}

/// Whether this is the board that was recorded for the device.
fn same_board(recorded: Option<&str>, board: &Running) -> ApiResult<()> {
    match recorded {
        None => Err(ApiError::conflict("load_unknown_board")),
        Some(mac) if mac.eq_ignore_ascii_case(&board.mac) => Ok(()),
        Some(mac) => {
            let both = format!("{mac} / {}", board.mac);
            Err(ApiError::new(
                StatusCode::CONFLICT,
                "load_other_board",
                both,
            ))
        }
    }
}

async fn server_address(app: &App, broker: &str) -> ApiResult<String> {
    let state = app.network.state.borrow().clone();
    if !state.access.enabled {
        return Err(ApiError::conflict("load_network_off"));
    }
    if !state.running {
        let why = state.error.unwrap_or_default();
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "load_network_down",
            why,
        ));
    }
    let ip = match state.access.address {
        Some(ip) => Some(ip),
        // A virtual board runs on this computer.
        None if app.demo.has(broker) => Some(std::net::Ipv4Addr::LOCALHOST),
        None => network::own_address_towards(broker).await,
    };
    let ip = ip.ok_or_else(|| ApiError::conflict("load_no_address"))?;
    Ok(format!("https://{ip}:{}", state.access.port))
}

/// The newest version that holds the program which a board calls `elf`. The file is read, so
/// that a copy which rotted on the disk does not count.
async fn holder(app: &App, device_id: &str, elf: &str) -> ApiResult<Option<String>> {
    let id = device_id.to_owned();
    let files = app.db.run(move |c| files_of_format(c, &id, FORMAT)).await?;
    if files.is_empty() {
        return Ok(None);
    }
    let (archive, elf) = (app.archive().await?, elf.to_owned());
    let found = tokio::task::spawn_blocking(move || {
        let mut others = std::collections::HashSet::new();
        files.into_iter().find_map(|(version, f)| {
            // The same file often lies in many versions.
            if !others.insert(f.sha256.clone()) {
                return None;
            }
            let bytes = archive.blobs.get(&f.sha256).ok()?;
            (mark(&bytes)? == elf).then_some(version)
        })
    });
    Ok(found.await.map_err(|_| StoreError::Task)?)
}

pub async fn running(app: &App, device_id: &str) -> ApiResult<Option<RunningProgram>> {
    let id = device_id.to_owned();
    Ok(app.db.run(move |c| running_program(c, &id)).await?)
}

/// Notes what the board runs, with the version that holds it.
async fn settle(
    app: &App,
    device_id: &str,
    elf: Option<&str>,
    holder: Option<String>,
) -> ApiResult<()> {
    let (id, elf) = (device_id.to_owned(), elf.map(str::to_owned));
    let news = app
        .db
        .run(move |c| {
            // Of several versions with the same program the noted one was really loaded.
            let noted = running_program(c, &id)?.filter(|r| r.elf == elf);
            let noted = noted.and_then(|r| r.version).filter(|_| holder.is_some());
            note_program(c, &id, elf.as_deref(), noted.or(holder).as_deref())
        })
        .await?;
    if news {
        app.publish(Live::History(device_id.into()));
    }
    Ok(())
}

/// Monitoring has reached a device. The first board that answers is recorded for the device;
/// `before` is the address that monitoring knew already. After that it is enough to ask the
/// board now and then: `is_new` says that monitoring has just asked who it is.
pub async fn seen(
    app: &App,
    d: &Device,
    endpoint: &Endpoint,
    before: Option<String>,
    is_new: bool,
) -> ApiResult<()> {
    if d.driver.as_deref() != Some(DRIVER) {
        return Ok(());
    }
    let known = running(app, &d.id).await?;
    if !is_new && known.is_some_and(|r| r.elf.is_some()) {
        return Ok(());
    }
    // A board that does not tell all of this cannot be loaded, and the look says so.
    let Ok(board) = load::running(endpoint).await else {
        return Ok(());
    };
    let before = before.filter(|serial| is_mac(serial));
    let (id, mac) = (d.id.clone(), before.unwrap_or_else(|| board.mac.clone()));
    let recorded = app.db.run(move |c| note_board(c, &id, &mac)).await?;
    if same_board(Some(&recorded), &board).is_err() {
        return settle(app, &d.id, None, None).await;
    }
    if !board.confirmed {
        return Ok(());
    }
    let holder = holder(app, &d.id, &board.elf).await?;
    settle(app, &d.id, Some(&board.elf), holder).await
}

/// Another driver, which the device had before, may have noted something else as its serial
/// number.
fn is_mac(serial: &str) -> bool {
    let pair = |p: &str| p.len() == 2 && p.bytes().all(|b| b.is_ascii_hexdigit());
    serial.split(':').count() == 6 && serial.split(':').all(pair)
}

/// A new version may hold the program that a board has been running all the time.
pub async fn look_again(app: &App, device_id: &str) -> ApiResult<()> {
    let known = running(app, device_id).await?;
    let Some(elf) = known.filter(|r| r.version.is_none()).and_then(|r| r.elf) else {
        return Ok(());
    };
    let holder = holder(app, device_id, &elf).await?;
    settle(app, device_id, Some(&elf), holder).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_mac_address_is_taken_over_from_monitoring() {
        assert!(is_mac("34:85:18:00:11:22"));
        for other in [
            "",
            "S C-X4U421302009",
            "34:85:18:00:11",
            "34:85:18:00:11:2x",
        ] {
            assert!(!is_mac(other), "{other}");
        }
    }
}
