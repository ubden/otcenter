use std::{
    collections::HashMap,
    fs::File,
    io,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use otc_core::{
    bridge::{Delivery, Report, Stored, Task},
    folder::{Found, Rest, Settling, is_in_use, locate, scan},
    sha256_of,
};

use crate::{Client, Config, Result, client::computer};

/// The state is sent again after this time so that the server sees the folder is still watched.
const REPEAT: Duration = Duration::from_secs(120);
const ERROR_PAUSE: Duration = Duration::from_secs(120);

#[derive(Default)]
struct Folder {
    settling: Settling,
    /// Hash of every file as long as its size and date stay the same.
    hashes: HashMap<String, (Found, String)>,
    reported: Option<(Report, Instant)>,
    paused: Option<Instant>,
}

pub struct Bridge {
    client: Client,
    config: Config,
    folders: HashMap<String, Folder>,
}

impl Bridge {
    pub fn new(config: Config) -> Result<Self> {
        Ok(Self {
            client: Client::new(&config.server)?,
            config,
            folders: HashMap::new(),
        })
    }

    /// Looks at every folder once. Returns how many were delivered.
    pub async fn round(&mut self) -> Result<usize> {
        let work = self.client.work().await?;
        let quiet = Duration::from_secs(work.quiet_seconds);
        self.folders
            .retain(|id, _| work.watches.iter().any(|w| w.id == *id));
        let mut delivered = 0;
        for task in &work.watches {
            let folder = self.folders.entry(task.id.clone()).or_default();
            if folder.paused.is_some_and(|until| until > Instant::now()) {
                continue;
            }
            folder.paused = None;
            let report = match visit(&self.client, &self.config, task, folder, quiet).await {
                Ok((state, detail)) => {
                    delivered += usize::from(state == State::Delivered);
                    Report {
                        state: state.name().into(),
                        detail,
                    }
                }
                Err(e) => {
                    tracing::warn!("{}: {e}", task.path);
                    folder.paused = Some(Instant::now() + ERROR_PAUSE);
                    Report {
                        state: "error".into(),
                        detail: e.to_string(),
                    }
                }
            };
            let known = folder
                .reported
                .as_ref()
                .is_some_and(|(r, at)| *r == report && at.elapsed() < REPEAT);
            if !known {
                self.client.report(&task.id, &report).await?;
                folder.reported = Some((report, Instant::now()));
            }
        }
        Ok(delivered)
    }
}

#[derive(PartialEq)]
enum State {
    Ok,
    Delivered,
    Waiting,
    Error,
}

impl State {
    fn name(&self) -> &'static str {
        match self {
            Self::Ok | Self::Delivered => "ok",
            Self::Waiting => "waiting",
            Self::Error => "error",
        }
    }
}

async fn visit(
    client: &Client,
    config: &Config,
    task: &Task,
    folder: &mut Folder,
    quiet: Duration,
) -> Result<(State, String)> {
    let root = PathBuf::from(&task.path);
    match config.permits(&root) {
        Ok(true) => {}
        Ok(false) => return Ok((State::Error, "not_allowed".into())),
        Err(e) => return Ok((State::Error, e.to_string())),
    }
    let found = match look(&root, &task.pattern).await? {
        Ok(list) if list.is_empty() => return Ok((State::Error, "empty".into())),
        Ok(list) => list,
        Err(e) => return Ok((State::Error, e.to_string())),
    };
    match folder.settling.observe(&found, Instant::now(), quiet) {
        Rest::Unchanged => return Ok((State::Ok, String::new())),
        Rest::Moving => return Ok((State::Waiting, String::new())),
        Rest::Ready => {}
    }
    let known = std::mem::take(&mut folder.hashes);
    let (at, list) = (root.clone(), found.clone());
    let hashed = tokio::task::spawn_blocking(move || hash_all(&at, &list, known)).await?;
    match hashed {
        Ok(hashes) => folder.hashes = hashes,
        Err(e) if is_in_use(&e) => return Ok((State::Waiting, "in_use".into())),
        Err(e) => return Err(e.into()),
    }
    let mut by_hash: HashMap<&str, &Found> = HashMap::new();
    for (f, sha) in folder.hashes.values() {
        by_hash.insert(sha, f);
    }
    let all: Vec<String> = by_hash.keys().map(|h| h.to_string()).collect();
    for sha in client.missing(&task.id, &all).await? {
        if let Some(f) = by_hash.get(sha.as_str()) {
            client.upload(&sha, &locate(&root, f)).await?;
        }
    }
    // Someone may have saved while the files were being sent.
    if look(&root, &task.pattern).await?.ok().as_ref() != Some(&found) {
        return Ok((State::Waiting, String::new()));
    }
    let files = found
        .iter()
        .filter_map(|f| {
            let (_, sha) = folder.hashes.get(&f.path)?;
            Some(Stored {
                path: f.path.clone(),
                sha256: sha.clone(),
                size: f.size,
            })
        })
        .collect();
    let delivery = Delivery {
        files,
        actor: actor(),
    };
    client.deliver(&task.id, &delivery).await?;
    folder.settling.taken(found);
    Ok((State::Delivered, String::new()))
}

async fn look(root: &Path, pattern: &str) -> Result<io::Result<Vec<Found>>> {
    let (root, pattern) = (root.to_path_buf(), pattern.to_string());
    Ok(tokio::task::spawn_blocking(move || scan(&root, &pattern)).await?)
}

fn hash_all(
    root: &Path,
    found: &[Found],
    mut known: HashMap<String, (Found, String)>,
) -> io::Result<HashMap<String, (Found, String)>> {
    let mut out = HashMap::with_capacity(found.len());
    for f in found {
        let sha = match known.remove(&f.path) {
            Some((old, sha)) if old == *f => sha,
            _ => sha256_of(File::open(locate(root, f))?)?,
        };
        out.insert(f.path.clone(), (f.clone(), sha));
    }
    Ok(out)
}

/// Who is logged in here. The files themselves do not say who saved them.
fn actor() -> String {
    let user = std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_default();
    format!("{user}@{}", computer())
}
