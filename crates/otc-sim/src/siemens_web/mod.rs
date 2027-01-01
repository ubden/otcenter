//! A virtual S7-1500 or S7-1200 G2 behind its web server: the Web API with users, sessions,
//! rights, tickets, alarms, checksums and the backup file.
//!
//! Follows the function manual "Web server", 11/2026 (A5E53797648-AC). The CPU speaks plain
//! HTTP here; a test puts the encryption in front of it. Everything a monitoring program
//! must not ask for is noted in `State::strange` instead of being carried out.

mod look;
mod methods;
mod restore;
mod rpc;

use std::{
    collections::BTreeMap,
    sync::{Mutex, MutexGuard},
    time::{Duration, Instant},
};

use otc_core::sha256_hex;
use serde_json::{Value, json};

use crate::{
    Wire,
    http::{self, Seen, lock},
};

pub use methods::METHODS;
pub use restore::{Accident, Project};

/// A session ends after this time without a call that carries its token.
const SILENCE: Duration = Duration::from_secs(120);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    S71500,
    /// S7-1500R/H. The simulator is the CPU with the redundancy ID in `State::side`.
    Redundant,
    G2,
    /// The first generation, from V4.5 on.
    S71200,
}

#[derive(Debug, Clone)]
pub struct User {
    pub name: String,
    pub password: String,
    pub rights: Vec<String>,
    pub has_expired: bool,
}

#[derive(Debug, Clone)]
pub struct Alarm {
    pub number: u32,
    pub is_active: bool,
    pub text: String,
}

#[derive(Debug, Clone)]
struct Session {
    token: String,
    user: String,
    used: Duration,
}

#[derive(Debug, Clone)]
struct Ticket {
    id: String,
    /// The session it belongs to.
    token: String,
    state: &'static str,
    bytes: usize,
    /// Until it is closed the CPU does not go to RUN.
    made_in_stop: bool,
    /// The way into the CPU instead of out of it.
    is_restore: bool,
}

/// Everything a test may look at or change.
#[derive(Debug, Clone)]
pub struct State {
    pub family: Family,
    /// 42 is V4.2. Of an S7-1200 of the first generation it is not used.
    pub version: u8,
    pub side: u8,
    pub users: Vec<User>,
    /// Access control is off; everybody is `Anonymous` and may do everything.
    pub is_open: bool,
    pub password_warning: bool,
    pub mode: String,
    pub selector: String,
    pub system_state: String,
    /// `own` and `subordinate` of `Modules.ReadStatus`, and its messages.
    pub hardware: (String, String),
    pub messages: Vec<String>,
    /// Project languages and whether the CPU uses them.
    pub languages: Vec<(String, bool)>,
    pub alarms: Vec<Alarm>,
    /// Short texts, the newest first.
    pub buffer: Vec<String>,
    pub text_lists: Vec<u8>,
    blocks: BTreeMap<String, Vec<u8>>,
    edits: u32,
    /// `None` on a CPU that is not fail-safe.
    safety: Option<BTreeMap<String, Vec<u8>>>,
    pub safety_mode: bool,
    safety_changes: u32,
    /// The content of the backup file.
    pub image: Vec<u8>,
    /// Codes that a method answers with, one after the other, before it works again.
    pub failing: BTreeMap<String, Vec<i64>>,
    /// Results that are sent as they are written here instead of the real ones.
    pub raw: BTreeMap<String, String>,
    /// Requests that hold this method are turned down with this HTTP state.
    pub turning_down: Option<(String, u16)>,
    /// The operating mode that somebody sets right before the next backup is asked for.
    pub mode_before_backup: Option<String>,
    /// The state of a ticket after its download.
    pub after_download: &'static str,
    /// So many bytes of the file get lost on their way without anybody noticing.
    pub lost_bytes: usize,
    pub sign_ins: u32,
    pub failed_sign_ins: u32,
    /// A restore has erased the load memory: no program, few methods, one user.
    pub waits_for_project: bool,
    /// So long nobody answers after a restart.
    pub restart_takes: Duration,
    away_until: Duration,
    /// When the CPU starts again, and with which project.
    restarting: Option<(Duration, Option<Project>)>,
    /// The only user that the CPU knows without a project.
    restored_by: Option<String>,
    /// Backup files that this CPU has a signature for, and what is in them.
    pub projects: Vec<Project>,
    pub accident: Accident,
    /// Restarts because of a restore: the one that formats, and the one that activates.
    pub formats: u32,
    pub activations: u32,
    pub is_write_protected: bool,
    /// Methods and requests that change something or that nobody needs who only looks.
    pub strange: Vec<String>,
    sessions: Vec<Session>,
    tickets: Vec<Ticket>,
    counter: u32,
    started: Instant,
    ahead: Duration,
}

impl State {
    pub fn new(family: Family, version: u8) -> Self {
        let block = |name: &str| (name.to_owned(), name.as_bytes().to_vec());
        Self {
            family,
            version,
            side: 1,
            users: vec![],
            is_open: false,
            password_warning: false,
            mode: "run".into(),
            selector: "run".into(),
            system_state: "run_redundant".into(),
            hardware: ("good".into(), "good".into()),
            messages: vec![],
            languages: vec![("de-DE".into(), true), ("en-US".into(), true)],
            alarms: vec![],
            buffer: vec!["Communication initiated request: WARM RESTART".into()],
            text_lists: b"alarm texts".to_vec(),
            blocks: ["OB1", "FB10", "DB10"].map(block).into(),
            edits: 0,
            safety: None,
            safety_mode: true,
            safety_changes: 0,
            image: (0..150_000u32)
                .flat_map(|n| n.wrapping_mul(n).to_le_bytes())
                .collect(),
            failing: BTreeMap::new(),
            raw: BTreeMap::new(),
            turning_down: None,
            mode_before_backup: None,
            after_download: "completed",
            lost_bytes: 0,
            sign_ins: 0,
            failed_sign_ins: 0,
            waits_for_project: false,
            restart_takes: Duration::from_millis(200),
            away_until: Duration::ZERO,
            restarting: None,
            restored_by: None,
            projects: vec![],
            accident: Accident::None,
            formats: 0,
            activations: 0,
            is_write_protected: false,
            strange: vec![],
            sessions: vec![],
            tickets: vec![],
            counter: 0,
            started: Instant::now(),
            ahead: Duration::ZERO,
        }
    }

    pub fn failsafe(mut self) -> Self {
        self.safety = Some([("F_MAIN".to_owned(), b"emergency stop".to_vec())].into());
        self
    }

    pub fn with_user(mut self, name: &str, password: &str, rights: &[&str]) -> Self {
        self.users.push(User {
            name: name.into(),
            password: password.into(),
            rights: rights.iter().map(|r| r.to_string()).collect(),
            has_expired: false,
        });
        self
    }

    /// What somebody does in TIA Portal and loads.
    pub fn edit_block(&mut self, name: &str, content: &[u8]) {
        self.blocks.insert(name.into(), content.into());
    }

    /// Loads a program with another limit than before, which also changes the backup file.
    pub fn edit_limit(&mut self) {
        self.edits += 1;
        let code = format!("limit := {};", self.edits);
        self.edit_block("FB10", code.as_bytes());
        self.image[..4].copy_from_slice(&self.edits.to_le_bytes());
    }

    pub fn edit_safety_block(&mut self, name: &str, content: &[u8]) {
        if let Some(blocks) = &mut self.safety {
            blocks.insert(name.into(), content.into());
            self.safety_changes += 1;
        }
    }

    /// Somebody at the machine turns the switch. The CPU refuses while the ticket of a
    /// backup is open that was made in STOP.
    pub fn go_to_run(&mut self) -> bool {
        let is_free = !self.tickets.iter().any(|t| t.made_in_stop);
        if is_free {
            self.mode = "run".into();
        }
        is_free
    }

    pub fn open_sessions(&self) -> usize {
        let now = self.now();
        let is_open = |s: &&Session| now - s.used < SILENCE;
        self.sessions.iter().filter(is_open).count()
    }

    pub fn open_tickets(&self) -> usize {
        self.tickets.len()
    }

    /// The CPU starts again and forgets its sessions and tickets.
    pub fn restart(&mut self) {
        self.sessions.clear();
        self.tickets.clear();
    }

    pub fn let_time_pass(&mut self, time: Duration) {
        self.ahead += time;
    }

    fn now(&self) -> Duration {
        self.started.elapsed() + self.ahead
    }

    /// 28 characters, like tokens and tickets have them.
    fn secret(&mut self) -> String {
        self.counter += 1;
        sha256_hex(format!("{:p} {}", self, self.counter).as_bytes())[..28].to_owned()
    }

    /// Up to V3.0 security events go to the diagnostic buffer, later to a buffer of their own.
    fn log(&mut self, event: &str) {
        if self.family == Family::S71500 && self.version <= 30 {
            self.buffer.insert(0, event.into());
        }
    }
}

pub struct WebCpu {
    state: Mutex<State>,
    seen: Mutex<Vec<Seen>>,
}

impl WebCpu {
    pub fn new(state: State) -> Self {
        Self {
            state: Mutex::new(state),
            seen: Mutex::default(),
        }
    }

    pub fn state(&self) -> MutexGuard<'_, State> {
        lock(&self.state)
    }

    /// Every request as it arrived.
    pub fn seen(&self) -> Vec<Seen> {
        lock(&self.seen).clone()
    }

    /// The bodies of all JSON-RPC requests.
    pub fn bodies(&self) -> Vec<String> {
        let seen = self.seen();
        let calls = seen.iter().filter(|s| s.path == "/api/jsonrpc");
        calls
            .map(|s| String::from_utf8_lossy(&s.body).into_owned())
            .collect()
    }

    /// The methods of all requests in their order, each call of a bulk request by itself.
    pub fn called(&self) -> Vec<String> {
        let bodies = self.bodies();
        let parsed = bodies.iter().filter_map(|b| serde_json::from_str(b).ok());
        let calls = parsed.flat_map(|b| match b {
            Value::Array(calls) => calls,
            one => vec![one],
        });
        calls
            .filter_map(|c| Some(c["method"].as_str()?.to_owned()))
            .collect()
    }

    pub fn count(&self, method: &str) -> usize {
        self.called().iter().filter(|m| *m == method).count()
    }

    /// Nothing while the CPU starts again.
    fn answer(&self, request: &Seen) -> Option<Vec<u8>> {
        let mut state = self.state();
        state.pass_time();
        (!state.is_away()).then(|| Self::reply_of(&mut state, request))
    }

    fn reply_of(state: &mut State, request: &Seen) -> Vec<u8> {
        // Before V4.1 every request needs a new connection.
        let keeps_alive = state.version >= 41 && state.family != Family::S71200;
        let body = String::from_utf8_lossy(&request.body);
        if let Some((method, status)) = &state.turning_down
            && body.contains(method)
        {
            return chunked(*status, "", b"", keeps_alive);
        }
        let (status, header, body) = match (request.method.as_str(), request.path.as_str()) {
            ("POST", "/api/jsonrpc") if request.header("content-type") == "application/json" => {
                let body = rpc::answer(state, request);
                (200, String::new(), body.into_bytes())
            }
            ("GET", "/api/ticket") => state.hand_out(request.query.get("id")),
            ("POST", "/api/ticket") => state.take_in(request),
            (method, path) => {
                state.strange.push(format!("{method} {path}"));
                (404, String::new(), vec![])
            }
        };
        chunked(status, &header, &body, keeps_alive)
    }
}

impl State {
    fn hand_out(&mut self, id: Option<&String>) -> (u16, String, Vec<u8>) {
        // The CPU will know its own file again.
        self.pack();
        let ticket = self.tickets.iter_mut().find(|t| Some(&t.id) == id);
        // Each ticket is good for one download.
        match ticket.filter(|t| t.state == "created" && !t.is_restore) {
            Some(ticket) if self.version >= 30 => {
                ticket.state = self.after_download;
                ticket.bytes = self.image.len();
                let name = "2026-01-15_08-00-00_PLC_1_Project1.s7pbkp";
                let header = format!("Content-Disposition: attachment; filename=\"{name}\"\r\n");
                let arriving = self.image.len() - self.lost_bytes;
                (200, header, self.image[..arriving].to_vec())
            }
            _ => (404, String::new(), vec![]),
        }
    }
}

/// The CPU does not say how long an answer is; it sends it in pieces.
fn chunked(status: u16, header: &str, body: &[u8], keeps_alive: bool) -> Vec<u8> {
    let word = if status == 200 { "OK" } else { "Not Found" };
    let connection = if keeps_alive {
        ""
    } else {
        "Connection: close\r\n"
    };
    let mut out = format!(
        "HTTP/1.1 {status} {word}\r\nContent-Type: application/json\r\n\
         Cache-Control: no-cache\r\n{connection}{header}transfer-encoding: chunked\r\n\r\n"
    )
    .into_bytes();
    for part in body.chunks(1000) {
        out.extend(format!("{:x}\r\n", part.len()).bytes());
        out.extend(part);
        out.extend(b"\r\n");
    }
    out.extend(b"0\r\n\r\n");
    out
}

impl Wire for WebCpu {
    type Session = ();

    fn frame_len(buf: &[u8]) -> Option<usize> {
        http::frame_len(buf)
    }

    fn reply(&self, _: &mut (), frame: &[u8]) -> Vec<Vec<u8>> {
        let Some(request) = Seen::parse(frame) else {
            return vec![];
        };
        lock(&self.seen).push(request.clone());
        self.answer(&request).into_iter().collect()
    }
}

/// 64 or 32 bits over all blocks, as hexadecimal digits.
fn checksum(content: impl IntoIterator<Item = (String, Vec<u8>)>, digits: usize) -> Value {
    let all: Vec<u8> = content
        .into_iter()
        .flat_map(|(name, bytes)| [name.into_bytes(), vec![0], bytes].concat())
        .collect();
    json!(sha256_hex(&all)[..digits].to_uppercase())
}
