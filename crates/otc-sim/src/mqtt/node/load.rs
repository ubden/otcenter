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
    form::{Hash, Id, One, Whole, parse},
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
    /// Has no time for `cmd/confirm`, because somebody else sends too many wrong ones.
    Flooded,
    /// Has no time for `cmd/restart`, for the same reason.
    Swamped,
    /// Cannot read the number of its last job any more.
    Forgets,
    /// Cannot write a program into its flash memory.
    Worn,
}

#[derive(Deserialize)]
pub(super) struct LoadCommand {
    #[serde(rename = "v")]
    _v: One,
    pub id: Id,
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
    /// The board reads the program's own value from the file; here only the form counts.
    #[serde(rename = "elf")]
    _elf: Hash,
    size: Whole,
    sha256: Hash,
    url: String,
    until: Whole,
    n: Whole,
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
    until: u64,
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
        let id = &command.id.0;
        let same = |l: &&Load| l.id == *id && (l.is_fetching() || !is_over(state, l.until));
        if let Some(load) = self.0.as_ref().filter(same) {
            return load.said.clone();
        }
        let (job, trust) = match self.checked(state, name, command) {
            Ok(accepted) => accepted,
            Err(why) => return refusal(id, "refused", why),
        };
        state.taken = job.n.0;
        let said = reply(id, "accepted");
        self.0 = Some(Load {
            id: id.clone(),
            until: job.until.0,
            size: job.size.0,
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
        if self.is_fetching() || !state.confirmed {
            return Err("busy");
        }
        if state.loading == LoadTrouble::Forgets {
            return Err("storage");
        }
        let trust = signed(state, &command.job, &command.sig)?;
        let job: Job = parse(command.job.as_bytes()).ok_or("signature")?;
        match () {
            () if job.device != name || job.mac != state.mac => Err("device"),
            () if job.chip != state.chip => Err("chip"),
            () if is_over(state, job.until.0) => Err("expired"),
            () if job.n.0 <= state.taken => Err("replayed"),
            () if job.size.0 == 0 => Err("size"),
            () if job.size.0 > state.room => Err("space"),
            () => Ok((job, trust)),
        }
    }

    fn is_fetching(&self) -> bool {
        self.0.as_ref().is_some_and(Load::is_fetching)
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

    /// Answers `cmd/restart` with the program that is to start. Nothing changes before the
    /// signature was found right.
    pub fn release(
        &mut self,
        state: &NodeState,
        name: &str,
        load: &str,
        sig: &str,
    ) -> Result<Option<NodeProgram>, &'static str> {
        let ready = |l: &&Load| l.id == load && !l.is_fetching();
        let until = self.0.as_ref().filter(ready).ok_or("load")?.until;
        if state.loading == LoadTrouble::Swamped {
            return Err("busy");
        }
        signed(state, &word(state, name, "restart"), sig)?;
        match self.0.take().map(|l| l.stage) {
            Some(Stage::Ready(program)) if !is_over(state, until) => Ok(program),
            _ => Err("expired"),
        }
    }

    /// Whether `cmd/confirm` may be carried out.
    pub fn may_confirm(
        &self,
        state: &NodeState,
        name: &str,
        elf: &str,
        sig: &str,
    ) -> Result<(), &'static str> {
        if elf != state.elf || state.loading == LoadTrouble::Disowns {
            return Err("load");
        }
        if self.is_fetching() || state.loading == LoadTrouble::Flooded {
            return Err("busy");
        }
        if state.loading == LoadTrouble::Forgets {
            return Err("storage");
        }
        let text = format!("{} {elf}", word(state, name, "confirm"));
        signed(state, &text, sig).map(drop)
    }
}

impl Load {
    fn is_fetching(&self) -> bool {
        matches!(self.stage, Stage::Fetching { .. })
    }
}

/// The beginning of what is signed for a command without a job. The number is that of the last
/// job this board has accepted, so a recorded signature is worth nothing after the next one.
fn word(state: &NodeState, name: &str, what: &str) -> String {
    let mac = state.mac.to_lowercase();
    format!("otc1 {what} {name} {mac} {}", state.taken)
}

/// What the board trusts, when the signature belongs to exactly this text.
fn signed(state: &NodeState, text: &str, sig: &str) -> Result<NodeTrust, &'static str> {
    let trust = state.trust.clone().ok_or("signature")?;
    let sig = BASE64_STANDARD.decode(sig).map_err(|_| "signature")?;
    UnparsedPublicKey::new(&ECDSA_P256_SHA256_ASN1, &trust.key)
        .verify(text.as_bytes(), &sig)
        .map_err(|_| "signature")?;
    Ok(trust)
}

impl Stage {
    fn begin(state: &NodeState, job: Job, certificate: String) -> Self {
        let mut work = JoinSet::new();
        let (sender, got) = watch::channel(0);
        let (chip, revision) = (state.chip, state.revision);
        match state.loading {
            LoadTrouble::Pretends => work.spawn(async { Ok(None) }),
            LoadTrouble::Stalls => {
                sender.send_replace(job.size.0 / 2);
                work.spawn(std::future::pending())
            }
            LoadTrouble::Worn => work.spawn(async { Err("storage") }),
            _ => work.spawn(async move {
                let file = fetch(&job.url, &certificate, job.size.0, sender).await?;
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
fn is_over(state: &NodeState, until: u64) -> bool {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let now = now.map_or(u64::MAX, |d| d.as_secs());
    state
        .clock
        .is_none_or(|ahead| now.saturating_add_signed(ahead) >= until)
}

/// Whether the file is the one of the job and made for this chip.
fn examine(
    file: &[u8],
    job: Job,
    chip: &str,
    revision: Option<u16>,
) -> Result<NodeProgram, &'static str> {
    let sha256 = sha256_hex(file);
    if sha256 != job.sha256.0 {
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
