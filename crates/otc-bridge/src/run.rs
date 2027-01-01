//! Carries out what the server asks for: starts one program at a time in an empty folder and
//! sends what it leaves there, or fills the folder first when the program loads a device.

use std::{
    collections::{BTreeMap, HashMap},
    fs::File,
    path::Path,
    sync::Arc,
    time::Duration,
};

use otc_core::{
    ErrorKind,
    bridge::{Purpose, Run, RunEnd, RunFailure, RunStep, Stored},
    folder::{MAX_TOTAL, locate, scan_up_to},
    sha256_of,
};
use tempfile::TempDir;
use tokio::sync::{Mutex, watch};

use crate::{
    Client, Result, Tool,
    tool::{self, Ended, Given, inside, is_plain},
};

/// So often the server hears that a program is still at work.
const BEAT: Duration = Duration::from_secs(10);
/// The result of an hour must not be lost because the network is away for a moment.
const ATTEMPTS: u32 = 30;

/// Whoever holds it may start a program. Two programs of a maker at the same time would get
/// into each other's way.
pub type Desk = Arc<Mutex<()>>;

const PREFIX: &str = "otcenter-run-";
/// What the programs in `engineering/` leave behind when they are ended by force. What a
/// controller held before a load is called `otc-before-…` and stays.
const SCRATCH: [&str; 6] = [
    PREFIX,
    "otc-tia-",
    "otc-cax-",
    "otc-logix-",
    "otcrs",
    "otcs7",
];
/// No program runs longer than twelve hours. Whatever is older belongs to a bridge that was
/// ended from outside, or to a computer that lost its power.
const LEFT_BEHIND: Duration = Duration::from_secs(2 * 24 * 60 * 60);

/// Goes away with everything in it when it is not needed any more.
pub fn empty_folder(place: Option<&Path>) -> std::io::Result<TempDir> {
    let mut folder = tempfile::Builder::new();
    folder.prefix(PREFIX);
    match place {
        Some(place) => folder.tempdir_in(place),
        None => folder.tempdir(),
    }
}

fn is_left_over(name: &str) -> bool {
    let bare = name.split('.').next().unwrap_or_default();
    let rest = bare.strip_prefix("otc-").unwrap_or_default();
    // The random part of Python has eight signs, that of Windows is a long number.
    let is_random = match rest.len() {
        8 => rest.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'),
        32 => rest.bytes().all(|b| b.is_ascii_hexdigit()),
        _ => false,
    };
    is_random || SCRATCH.iter().any(|s| name.starts_with(s))
}

/// Removes what an earlier bridge could not remove. A half-made image can fill a disk, and a
/// copy of somebody's project does not belong into the temporary folder for ever.
pub fn clear(place: Option<&Path>) {
    clear_older(place, LEFT_BEHIND);
}

fn clear_older(place: Option<&Path>, than: Duration) {
    let place = place.map_or_else(std::env::temp_dir, Path::to_path_buf);
    let Ok(list) = std::fs::read_dir(place) else {
        return;
    };
    for entry in list.flatten() {
        if !is_left_over(&entry.file_name().to_string_lossy()) {
            continue;
        }
        let changed = entry.metadata().and_then(|m| m.modified()).ok();
        let age = changed.and_then(|t| t.elapsed().ok());
        if age.is_some_and(|a| a >= than) {
            let removed = match entry.file_type().is_ok_and(|t| t.is_dir()) {
                true => std::fs::remove_dir_all(entry.path()),
                false => std::fs::remove_file(entry.path()),
            };
            match removed {
                Ok(()) => tracing::info!("removed {}", entry.path().display()),
                Err(e) => tracing::debug!("{}: {e}", entry.path().display()),
            }
        }
    }
}

/// The files of a folder with their hashes.
pub async fn contents(folder: &Path, most: u64) -> Result<Vec<Stored>> {
    let root = folder.to_path_buf();
    let list = tokio::task::spawn_blocking(move || {
        scan_up_to(&root, "", most)?
            .iter()
            .map(|f| {
                Ok(Stored {
                    path: f.path.clone(),
                    sha256: sha256_of(File::open(locate(&root, f))?)?,
                    size: f.size,
                })
            })
            .collect::<std::io::Result<Vec<_>>>()
    });
    Ok(list.await??)
}

/// Sends the files the server does not have. `of` is `runs/…` or `watches/…`.
pub async fn send(client: &Client, of: &str, folder: &Path, files: &[Stored]) -> Result<()> {
    let by_hash: HashMap<&str, &Stored> = files.iter().map(|f| (&*f.sha256, f)).collect();
    let all: Vec<String> = by_hash.keys().map(|h| h.to_string()).collect();
    for sha in client.missing(of, &all).await? {
        if let Some(f) = by_hash.get(sha.as_str()) {
            client.upload(&sha, &inside(folder, &f.path)?).await?;
        }
    }
    Ok(())
}

pub async fn attend(
    client: Client,
    tools: Vec<Tool>,
    desk: Desk,
    run: Run,
    mut leaves: watch::Receiver<bool>,
) {
    let (said, words) = watch::channel(String::new());
    let (stop, mut stopped) = watch::channel(false);
    let mut closes = leaves.clone();
    let work = carry_out(
        &client,
        &tools,
        &desk,
        &run,
        &said,
        &mut stopped,
        &mut closes,
    );
    tokio::pin!(work);
    let mut beat = tokio::time::interval(BEAT);
    let mut is_left = false;
    let end = loop {
        tokio::select! {
            end = &mut work => break end,
            () = tool::stopped(&mut leaves), if !is_left => {
                is_left = true;
                match run.purpose {
                    Purpose::Write => tracing::info!("waiting until {} has ended", run.tool),
                    _ => drop(stop.send_replace(true)),
                }
            }
            _ = beat.tick() => {
                let text = words.borrow().clone();
                match client.step(&run.id, &RunStep { text }).await {
                    // A program that loads a controller is never ended halfway.
                    Ok(false) if run.purpose != Purpose::Write => {
                        stop.send_replace(true);
                    }
                    Ok(_) => {}
                    Err(e) => tracing::debug!("{}: {e}", run.tool),
                }
            }
        }
    };
    let end = match end {
        Some(end) => end,
        None if is_left => failure(ErrorKind::Io, "the bridge was closed meanwhile"),
        None => {
            tracing::info!("{} was stopped", run.tool);
            return;
        }
    };
    match &end.failure {
        None => tracing::info!("{} has ended well", run.tool),
        Some(f) => tracing::warn!("{}: {}", run.tool, f.text),
    }
    // Nobody waits long for the end of the bridge itself.
    let attempts = if is_left { 1 } else { ATTEMPTS };
    for _ in 0..attempts {
        match client.end(&run.id, &end).await {
            Ok(()) => return,
            Err(e) => tracing::debug!("{}: {e}", run.tool),
        }
        tokio::time::sleep(BEAT).await;
    }
    tracing::error!("{}: the server could not be told how it ended", run.tool);
}

fn failure(kind: ErrorKind, text: impl Into<String>) -> RunEnd {
    RunEnd {
        files: vec![],
        failure: Some(RunFailure {
            kind,
            text: text.into(),
        }),
        said: String::new(),
    }
}

/// `None` when the server does not want it any more.
async fn carry_out(
    client: &Client,
    tools: &[Tool],
    desk: &Desk,
    run: &Run,
    said: &watch::Sender<String>,
    stop: &mut watch::Receiver<bool>,
    leaves: &mut watch::Receiver<bool>,
) -> Option<RunEnd> {
    if run.purpose == Purpose::Export {
        // Only a folder that was allowed here is turned into text, and this computer begins it.
        let text = "an export is not started from outside";
        return Some(failure(ErrorKind::Unsupported, text));
    }
    let closed = || {
        let text = "the bridge was closed before the program was started";
        failure(ErrorKind::Precondition, text)
    };
    let known = |t: &&Tool| t.name == run.tool && t.purpose == run.purpose;
    let Some(tool) = tools.iter().find(known) else {
        let text = format!("this computer has no program {:?}", run.tool);
        return Some(failure(ErrorKind::Unsupported, text));
    };
    let values = match values(run) {
        Ok(v) => v,
        Err(e) => return Some(failure(ErrorKind::Precondition, e)),
    };
    let _turn = tokio::select! {
        turn = desk.lock() => turn,
        () = tool::stopped(stop) => return None,
        () = tool::stopped(leaves) => return Some(closed()),
    };
    let result = async {
        let folder = empty_folder(tool.folder.as_deref())?;
        if run.purpose == Purpose::Write {
            for f in &run.files {
                let to = inside(folder.path(), &f.path)?;
                if let Some(dir) = to.parent() {
                    std::fs::create_dir_all(dir)?;
                }
                client.fetch(&run.id, &f.sha256, &to).await?;
            }
        }
        // Once it has begun it is waited for, so it had better not begin now.
        if *leaves.borrow() {
            return Ok(Some(closed()));
        }
        let given = Given {
            values: &values,
            username: &run.username,
            password: &run.password,
        };
        let (failure, last) = match tool::run(tool, &given, folder.path(), said, stop).await {
            Ended::Stopped => return Ok(None),
            Ended::Failed(f) => (Some(f), String::new()),
            Ended::Done(last) => (None, last),
        };
        let mut end = RunEnd {
            files: vec![],
            failure,
            said: last,
        };
        if run.purpose == Purpose::Image && end.failure.is_none() {
            said.send_replace(String::new());
            // Several hundred gigabytes are usual.
            end.files = contents(folder.path(), u64::MAX).await?;
            let [image] = &*end.files else {
                let text = format!(
                    "the program ended without an error but left {} files instead of one; let it \
                     pack them into one, for example with tar",
                    end.files.len()
                );
                return Ok(Some(self::failure(ErrorKind::Io, text)));
            };
            let file = inside(folder.path(), &image.path)?;
            client.image(&run.id, image, &file).await?;
        }
        if run.purpose == Purpose::Read && end.failure.is_none() {
            end.files = contents(folder.path(), MAX_TOTAL).await?;
            if end.files.is_empty() {
                return Ok(Some(self::failure(
                    ErrorKind::Io,
                    "the program ended without an error but left no file",
                )));
            }
            send(
                client,
                &format!("runs/{}", run.id),
                folder.path(),
                &end.files,
            )
            .await?;
        }
        Ok::<_, Box<dyn std::error::Error + Send + Sync>>(Some(end))
    };
    match result.await {
        Ok(end) => end,
        // Only the preparation can fail like this, and it touches no device.
        Err(e) if run.purpose == Purpose::Write => {
            Some(failure(ErrorKind::Precondition, e.to_string()))
        }
        Err(e) => Some(failure(ErrorKind::Io, e.to_string())),
    }
}

/// What the server says, as far as it may stand in an argument.
fn values(run: &Run) -> std::result::Result<BTreeMap<String, String>, String> {
    let mut values = run.values.clone();
    // These two are paths of this computer, and it finds them itself.
    values.retain(|place, _| place != "folder" && place != "project");
    // A name is only for people to read, so a sign that may not stand there is left out, also
    // one that no file may have in its name.
    if let Some(name) = values.get_mut("name") {
        name.retain(|c| c != ':' && c != '/' && is_plain(&format!("x{c}")));
        let short: String = name
            .trim_start_matches([' ', '-', '.'])
            .chars()
            .take(60)
            .collect();
        *name = short.trim_end_matches([' ', '.']).to_owned();
    }
    match values.iter().find(|(_, v)| !is_plain(v)) {
        Some((place, _)) => Err(format!(
            "the value for {{{place}}} holds a sign that is not allowed"
        )),
        None => Ok(values),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_old_folders_of_a_bridge_are_cleared() {
        let place = tempfile::tempdir().unwrap();
        let ours = empty_folder(Some(place.path())).unwrap().keep();
        std::fs::write(ours.join("half.wim"), b"x").unwrap();
        std::fs::create_dir(place.path().join("otcenter-data")).unwrap();
        for (name, is_ours) in [
            ("otc-tia-0f", true),
            ("otc-0123456789abcdef0123456789abcdef", true),
            ("otc-0123456789abcdef0123456789abcdef.GTXS", true),
            ("otc-a_b1c2d3", true),
            ("otc-before-20261231-010000.ACD", false),
            ("otc-notes", false),
            ("otcenter-data", false),
        ] {
            assert_eq!(is_left_over(name), is_ours, "{name}");
        }
        clear(Some(place.path()));
        assert!(ours.exists(), "another bridge may be at work in it");
        clear_older(Some(place.path()), Duration::ZERO);
        assert!(!ours.exists() && place.path().join("otcenter-data").exists());
    }

    #[test]
    fn a_name_is_cleaned_and_everything_else_is_refused() {
        let run = |place: &str, value: &str| Run {
            id: "r".into(),
            tool: "t".into(),
            purpose: Purpose::Read,
            values: [(place.to_owned(), value.to_owned())].into(),
            username: String::new(),
            password: String::new(),
            files: vec![],
        };
        let name = values(&run("name", "-Dolum: \"PLC\" (1) & co")).unwrap();
        assert_eq!(name["name"], "Dolum PLC 1  co");
        for (typed, file) in [("Hat 1/Pres", "Hat 1Pres"), ("../../x.", "x"), ("..", "")] {
            assert_eq!(values(&run("name", typed)).unwrap()["name"], file);
        }
        assert!(values(&run("extra", "../../Other/customer")).is_err());
        assert!(values(&run("address", "10.0.0.5 & del")).is_err());
        assert!(values(&run("extra", "-force")).is_err());
        assert_eq!(values(&run("extra", "1,0")).unwrap()["extra"], "1,0");
    }
}
