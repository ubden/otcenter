//! How a virtual board loads a program: chapter 3 of `docs/protokol/otc-dugumu.md`,
//! written from the contract and not from the loader, so that the two can disagree.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::{Engine, prelude::BASE64_STANDARD};
use otc_core::sha256_hex;
use ring::signature::{ECDSA_P256_SHA256_ASN1, UnparsedPublicKey};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::{sync::watch, task::JoinSet, time::Instant};

use super::{
    fetch::fetch,
    image::{NodeProgram, chip_number, header, is_image},
    state::NodeState,
};

/// Pace of the progress reports, with and without progress.
const REPORT: Duration = Duration::from_secs(1);
const REMINDER: Duration = Duration::from_secs(10);

/// What a board has to know before it trusts a job and a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeTrust {
    /// Public key for the jobs: ECDSA P-256, as an uncompressed point of 65 bytes.
    pub key: Vec<u8>,
    /// SHA-256 of the server's certificate, lower case.
    pub certificate: String,
}

/// How a board breaks the contract while a program is loaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LoadTrouble {
    #[default]
    None,
    /// Refuses every job for this reason, whatever it says.
    Refuses(&'static str),
    /// Answers under an id nobody asked with.
    ForeignId,
    /// Stops in the middle of the download but goes on reporting.
    Stalls,
    /// Says `ready` without having fetched anything.
    Pretends,
    /// Never comes back after the restart.
    StaysAway,
    /// The new program does not hold: the old one comes back.
    FallsBack,
    /// Does not hear `cmd/confirm`.
    Deaf,
    /// Refuses `cmd/confirm`.
    Disowns,
}

#[derive(Deserialize)]
pub(super) struct LoadCommand {
    pub id: String,
    job: String,
    sig: String,
}

#[derive(Debug, Clone, Deserialize)]
struct Job {
    device: String,
    mac: String,
    chip: String,
    project: String,
    version: String,
    size: u64,
    sha256: String,
    url: String,
    until: i64,
    n: u64,
}

pub(super) fn reply(id: &str, state: &str) -> Value {
    json!({ "v": 1, "id": id, "state": state })
}

pub(super) fn refusal(id: &str, state: &str, why: &str) -> Value {
    json!({ "v": 1, "id": id, "state": state, "why": why })
}

enum Stage {
    Fetching {
        got: watch::Receiver<u64>,
        work: JoinSet<Result<Option<NodeProgram>, &'static str>>,
        told: Option<(Instant, u64)>,
    },
    /// Without a program when the board only pretends.
    Ready(Option<NodeProgram>),
}

struct Load {
    id: String,
    until: i64,
    size: u64,
    stage: Stage,
    /// The last answer, for a command that arrives twice.
    said: Value,
}

/// The free half of the memory and the one load it has room for. A restart empties it.
#[derive(Default)]
pub(super) struct Bay(Option<Load>);

impl Bay {
    /// Answers `cmd/load`.
    pub fn take(&mut self, state: &mut NodeState, name: &str, command: &LoadCommand) -> Value {
        if let Some(load) = self.0.as_ref().filter(|l| l.id == command.id) {
            return load.said.clone();
        }
        let (job, trust) = match self.checked(state, name, command) {
            Ok(accepted) => accepted,
            Err(why) => return refusal(&command.id, "refused", why),
        };
        state.taken = job.n;
        let said = reply(&command.id, "accepted");
        self.0 = Some(Load {
            id: command.id.clone(),
            until: job.until,
            size: job.size,
            stage: Stage::begin(state, job, trust.certificate),
            said: said.clone(),
        });
        said
    }

    /// The checks of the contract in its order.
    fn checked(
        &self,
        state: &NodeState,
        name: &str,
        command: &LoadCommand,
    ) -> Result<(Job, NodeTrust), &'static str> {
        if let LoadTrouble::Refuses(why) = state.loading {
            return Err(why);
        }
        let fetching = |l: &Load| matches!(l.stage, Stage::Fetching { .. });
        if self.0.as_ref().is_some_and(fetching) || !state.confirmed {
            return Err("busy");
        }
        let trust = state.trust.clone().ok_or("signature")?;
        let sig = BASE64_STANDARD.decode(&command.sig);
        UnparsedPublicKey::new(&ECDSA_P256_SHA256_ASN1, &trust.key)
            .verify(command.job.as_bytes(), &sig.map_err(|_| "signature")?)
            .map_err(|_| "signature")?;
        let job: Job = serde_json::from_str(&command.job).map_err(|_| "signature")?;
        match () {
            () if job.device != name || job.mac != state.mac => Err("device"),
            () if job.chip != state.chip => Err("chip"),
            () if is_over(state, job.until) => Err("expired"),
            () if job.n <= state.taken => Err("replayed"),
            () if job.size == 0 => Err("size"),
            () if job.size > state.room => Err("space"),
            () => Ok((job, trust)),
        }
    }

    /// What there is to say about the running load.
    pub fn news(&mut self) -> Option<Value> {
        let load = self.0.as_mut()?;
        let Stage::Fetching { got, work, told } = &mut load.stage else {
            return None;
        };
        if let Some(done) = work.try_join_next() {
            let program = match done.unwrap_or(Err("download")) {
                Ok(program) => program,
                Err(why) => {
                    let said = refusal(&load.id, "failed", why);
                    self.0 = None;
                    return Some(said);
                }
            };
            load.stage = Stage::Ready(program);
            load.said = reply(&load.id, "ready");
            return Some(load.said.clone());
        }
        let now = *got.borrow();
        let due = told.is_none_or(|(at, last)| {
            at.elapsed() >= REMINDER || now > last && at.elapsed() >= REPORT
        });
        if !due {
            return None;
        }
        *told = Some((Instant::now(), now));
        load.said = json!({
            "v": 1, "id": load.id, "state": "fetching", "done": now, "size": load.size,
        });
        Some(load.said.clone())
    }

    /// Answers `cmd/restart` with the program that is to start.
    pub fn release(
        &mut self,
        state: &NodeState,
        load: &str,
    ) -> Result<Option<NodeProgram>, &'static str> {
        match self.0.take() {
            Some(Load {
                id,
                until,
                stage: Stage::Ready(program),
                ..
            }) if id == load => {
                if is_over(state, until) {
                    return Err("expired");
                }
                Ok(program)
            }
            other => {
                self.0 = other;
                Err("load")
            }
        }
    }
}

impl Stage {
    fn begin(state: &NodeState, job: Job, certificate: String) -> Self {
        let mut work = JoinSet::new();
        let (sender, got) = watch::channel(0);
        let (chip, revision) = (state.chip, state.revision);
        match state.loading {
            LoadTrouble::Pretends => work.spawn(async { Ok(None) }),
            LoadTrouble::Stalls => {
                sender.send_replace(job.size / 2);
                work.spawn(std::future::pending())
            }
            _ => work.spawn(async move {
                let file = fetch(&job.url, &certificate, job.size, sender).await?;
                examine(&file, job, chip, revision).map(Some)
            }),
        };
        Self::Fetching {
            got,
            work,
            told: None,
        }
    }
}

/// Whether the time is up; a board without a clock takes nothing.
fn is_over(state: &NodeState, until: i64) -> bool {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let now = now.map_or(i64::MAX, |d| d.as_secs() as i64);
    state
        .clock
        .is_none_or(|ahead| now.saturating_add(ahead) >= until)
}

/// Whether the file is the one of the job and made for this chip.
fn examine(
    file: &[u8],
    job: Job,
    chip: &str,
    revision: Option<u16>,
) -> Result<NodeProgram, &'static str> {
    let sha256 = sha256_hex(file);
    if sha256 != job.sha256 {
        return Err("hash");
    }
    if chip == "esp8266" {
        // The file names neither chip nor version, so its hash stands for the program.
        let program = NodeProgram {
            project: job.project,
            version: job.version,
            elf: sha256,
        };
        return is_image(file).then_some(program).ok_or("chip");
    }
    let header = header(file)
        .filter(|h| Some(h.chip) == chip_number(chip))
        .ok_or("chip")?;
    let (lowest, highest) = header.revisions;
    let highest = if highest == 0 { u16::MAX } else { highest };
    if revision.is_some_and(|r| !(lowest..=highest).contains(&r)) {
        return Err("version");
    }
    Ok(header.program)
}

/// What a start does to the programs: `new` begins on trial. Without one a program that
/// was still on trial has lost its place to the one before it.
pub(super) fn start(state: &mut NodeState, new: Option<NodeProgram>) {
    (state.up, state.reset) = (0, "software");
    let falls_back = state.loading == LoadTrouble::FallsBack;
    if let Some(new) = new.filter(|_| !falls_back) {
        let old = change(state, new);
        state.previous = state.can_return().then_some(old);
        (state.confirmed, state.returned) = (state.previous.is_none(), false);
    } else if let Some(old) = state.previous.take() {
        change(state, old);
        (state.confirmed, state.returned) = (true, true);
    } else {
        state.returned |= falls_back && state.can_return();
    }
}

/// Puts another program into use and returns the one before.
fn change(state: &mut NodeState, program: NodeProgram) -> NodeProgram {
    state.slot = state.slot.map(|s| match s {
        "ota_0" => "ota_1",
        _ => "ota_0",
    });
    NodeProgram {
        project: std::mem::replace(&mut state.project, program.project),
        version: std::mem::replace(&mut state.version, program.version),
        elf: std::mem::replace(&mut state.elf, program.elf),
    }
}
