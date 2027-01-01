use std::{
    collections::HashMap,
    fs::File,
    io,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use otc_core::{
    bridge::{Delivery, Purpose, Report, Stored, Task, Work},
    folder::{Found, MAX_TOTAL, Rest, Settling, is_in_use, locate, scan},
    sha256_of,
};
use tempfile::TempDir;
use tokio::{sync::watch, task::JoinHandle};

use crate::{
    Client, Config, Result, Tool,
    client::computer,
    run::{self, Desk},
    tool::{self, Ended, Given},
};

/// The state is sent again after this time so that the server sees the folder is still watched.
const REPEAT: Duration = Duration::from_secs(120);
const ERROR_PAUSE: Duration = Duration::from_secs(120);
/// So often the server is asked for work while a large project is hashed and sent.
const ASK: Duration = Duration::from_secs(15);
/// An export that failed is tried again after this time: the project may have been open, or a
/// licence missing.
const TRY_AGAIN: Duration = Duration::from_secs(60 * 60);
/// Where the open formats of a closed project lie beside its own files.
pub const OPEN: &str = "_open";

#[derive(Default)]
struct Folder {
    settling: Settling,
    /// Hash of every file as long as its size and date stay the same.
    hashes: HashMap<String, (Found, String)>,
    reported: Option<(Report, Instant)>,
    paused: Option<Instant>,
    export: Option<Export>,
    /// Why the project that was taken last has no open formats, and since when.
    trouble: Option<(String, Instant)>,
}

/// A program that turns the project into open formats, and the files it was started for.
struct Export {
    of: Vec<Found>,
    work: JoinHandle<Result<(TempDir, Vec<Stored>)>>,
    stop: watch::Sender<bool>,
}

pub struct Bridge {
    office: Office,
    folders: HashMap<String, Folder>,
    /// The server knows the programs of this computer.
    has_offered: bool,
}

/// What asks the server for work and has it done, also while a folder is looked at.
struct Office {
    client: Client,
    config: Config,
    desk: Desk,
    /// Usually one. A server that was started again can ask for the next program while the one
    /// before still runs.
    runs: Vec<JoinHandle<()>>,
    asked: Instant,
    /// The bridge is about to end.
    leaves: watch::Sender<bool>,
}

impl Bridge {
    pub fn new(config: Config) -> Result<Self> {
        Ok(Self {
            office: Office {
                client: Client::new(&config.server)?,
                config,
                desk: Desk::default(),
                runs: vec![],
                asked: Instant::now(),
                leaves: watch::Sender::new(false),
            },
            folders: HashMap::new(),
            has_offered: false,
        })
    }

    /// Takes over what was changed in the settings meanwhile.
    pub fn adopt(&mut self, config: Config) -> Result<()> {
        if config.server != self.office.config.server {
            self.office.client = Client::new(&config.server)?;
        }
        self.has_offered = false;
        self.office.config = config;
        Ok(())
    }

    pub fn config(&self) -> &Config {
        &self.office.config
    }

    /// Waits until every program that was asked for has ended.
    pub async fn rest(&mut self) {
        for run in self.office.runs.drain(..) {
            let _ = run.await;
        }
    }

    /// Ends the programs that it has started. One that loads a controller is never ended halfway.
    pub async fn close(mut self) {
        self.office.leaves.send_replace(true);
        let exports = self.folders.drain().filter_map(|(_, f)| f.export);
        let exports: Vec<_> = exports.collect();
        // All of them first: one can be waiting for another.
        for export in &exports {
            export.stop.send_replace(true);
        }
        for export in exports {
            let _ = export.work.await;
        }
        self.rest().await;
    }

    /// Looks at every folder once. Returns how many were delivered.
    pub async fn round(&mut self) -> Result<usize> {
        if !self.has_offered {
            let tools = &self.office.config.tools;
            let offers: Vec<_> = tools.iter().map(Tool::offer).collect();
            self.office.client.offer(&offers).await?;
            self.has_offered = true;
        }
        let work = self.office.ask().await?;
        let quiet = Duration::from_secs(work.quiet_seconds);
        self.folders.retain(|id, folder| {
            let is_wanted = work.watches.iter().any(|w| w.id == *id);
            // Nobody would ever stop it afterwards.
            if !is_wanted && let Some(export) = &folder.export {
                export.stop.send_replace(true);
            }
            is_wanted
        });
        let mut delivered = 0;
        for task in &work.watches {
            let folder = self.folders.entry(task.id.clone()).or_default();
            delivered += usize::from(self.office.look_after(task, folder, quiet).await?);
        }
        Ok(delivered)
    }
}

impl Office {
    /// Asks the server for work and starts the program that it wants.
    async fn ask(&mut self) -> Result<Work> {
        self.asked = Instant::now();
        let mut work = self.client.work().await?;
        self.runs.retain(|run| !run.is_finished());
        if let Some(wanted) = work.run.take() {
            tracing::info!("starting {}", wanted.tool);
            self.runs.push(tokio::spawn(run::attend(
                self.client.clone(),
                self.config.tools.clone(),
                self.desk.clone(),
                wanted,
                self.leaves.subscribe(),
            )));
        }
        Ok(work)
    }

    /// Looks at one folder and tells its state. Returns whether it was delivered.
    async fn look_after(
        &mut self,
        task: &Task,
        folder: &mut Folder,
        quiet: Duration,
    ) -> Result<bool> {
        if folder.paused.is_some_and(|until| until > Instant::now()) {
            return Ok(false);
        }
        folder.paused = None;
        let (client, config, desk) = (self.client.clone(), self.config.clone(), self.desk.clone());
        let visited = {
            let visit = visit(&client, &config, &desk, task, folder, quiet);
            tokio::pin!(visit);
            loop {
                tokio::select! {
                    end = &mut visit => break end,
                    // The server would take a bridge that says nothing for one that is away.
                    // Also when each of many folders takes only seconds.
                    () = tokio::time::sleep(ASK.saturating_sub(self.asked.elapsed())) => {
                        if let Err(e) = self.ask().await {
                            tracing::debug!("{e}");
                        }
                    }
                }
            }
        };
        let mut is_delivered = false;
        let report = match visited {
            Ok((state, detail)) => {
                is_delivered = state == State::Delivered;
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
        Ok(is_delivered)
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
    desk: &Desk,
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
        Rest::Unchanged => match &folder.trouble {
            None => return Ok((State::Ok, String::new())),
            Some((why, since)) if since.elapsed() < TRY_AGAIN => {
                return Ok((State::Ok, why.clone()));
            }
            // The files are stored; only their open formats are missing.
            Some(_) => {}
        },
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
    let mut open = None;
    if !task.tool.is_empty() {
        let export = match folder.export.take() {
            Some(e) if e.of == found => Ok(e),
            old => {
                // Somebody has saved again meanwhile.
                if let Some(e) = old {
                    e.stop.send_replace(true);
                }
                begin(config, desk, task, &found)
            }
        };
        // The project itself is worth storing even if it could not be turned into text.
        open = Some(match export {
            Ok(export) if !export.work.is_finished() => {
                folder.export = Some(export);
                return Ok((State::Waiting, "export".into()));
            }
            Ok(export) => export.work.await?,
            Err(e) => Err(e),
        });
    }
    if let (Some(Err(e)), Some((why, since))) = (&open, &mut folder.trouble)
        && folder.settling.is_taken(&found)
    {
        (*why, *since) = (format!("export: {e}"), Instant::now());
        return Ok((State::Ok, why.clone()));
    }
    let mut by_hash: HashMap<&str, &Found> = HashMap::new();
    for (f, sha) in folder.hashes.values() {
        by_hash.insert(sha, f);
    }
    let all: Vec<String> = by_hash.keys().map(|h| h.to_string()).collect();
    for sha in client
        .missing(&format!("watches/{}", task.id), &all)
        .await?
    {
        if let Some(f) = by_hash.get(sha.as_str()) {
            client.upload(&sha, &locate(&root, f)).await?;
        }
    }
    // Someone may have saved while the files were being sent.
    if look(&root, &task.pattern).await?.ok().as_ref() != Some(&found) {
        return Ok((State::Waiting, String::new()));
    }
    let mut files: Vec<_> = found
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
    let mut trouble = String::new();
    match &open {
        Some(Ok((folder, list))) => {
            let of = format!("watches/{}", task.id);
            run::send(client, &of, folder.path(), list).await?;
            files.extend(list.iter().map(|f| Stored {
                path: format!("{OPEN}/{}", f.path),
                ..f.clone()
            }));
        }
        Some(Err(e)) => trouble = format!("export: {e}"),
        None => {}
    }
    let delivery = Delivery {
        files,
        actor: actor(),
    };
    client.deliver(&task.id, &delivery).await?;
    folder.settling.taken(found);
    folder.trouble = (!trouble.is_empty()).then(|| (trouble.clone(), Instant::now()));
    Ok((State::Delivered, trouble))
}

/// Starts the program that turns the project into open formats.
fn begin(config: &Config, desk: &Desk, task: &Task, found: &[Found]) -> Result<Export> {
    let known = |t: &&Tool| t.name == task.tool && t.purpose == Purpose::Export;
    let tool = config.tools.iter().find(known).cloned();
    let tool = tool.ok_or_else(|| format!("this computer has no program {:?}", task.tool))?;
    // The path was typed in OTCenter, but it lies in a folder that was allowed here.
    let project = std::fs::canonicalize(&task.path)?;
    let project = usual_form(&project.to_string_lossy());
    let desk = desk.clone();
    let (stop, mut stopped) = watch::channel(false);
    let work = tokio::spawn(async move {
        let _turn = tokio::select! {
            turn = desk.lock() => turn,
            () = tool::stopped(&mut stopped) => return Err("it was stopped".into()),
        };
        let folder = run::empty_folder(tool.folder.as_deref())?;
        let values = [("project".to_owned(), project)].into();
        let given = Given {
            values: &values,
            username: "",
            password: "",
        };
        let (said, _) = watch::channel(String::new());
        match tool::run(&tool, &given, folder.path(), &said, &mut stopped).await {
            Ended::Done(_) => {}
            Ended::Failed(f) => return Err(f.text.into()),
            Ended::Stopped => return Err("it was stopped".into()),
        }
        let list = run::contents(folder.path(), MAX_TOTAL).await?;
        Ok((folder, list))
    });
    Ok(Export {
        of: found.to_vec(),
        work,
        stop,
    })
}

/// A path as people write it. Windows answers in a long form that few programs understand.
fn usual_form(path: &str) -> String {
    match path.strip_prefix(r"\\?\UNC\") {
        Some(share) => format!(r"\\{share}"),
        None => path.strip_prefix(r"\\?\").unwrap_or(path).to_owned(),
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_is_given_as_people_write_it() {
        for (long, usual) in [
            (r"\\?\C:\Projects\Line 1", r"C:\Projects\Line 1"),
            (r"\\?\UNC\server\projects\line1", r"\\server\projects\line1"),
            (r"\\server\projects", r"\\server\projects"),
            ("/srv/projects", "/srv/projects"),
        ] {
            assert_eq!(usual_form(long), usual);
        }
    }
}
