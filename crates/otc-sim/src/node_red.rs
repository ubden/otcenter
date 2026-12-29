//! A virtual Node-RED: the admin API with its users, rights, sign-in limits, conflicts
//! and missing node types.
//!
//! Follows the documentation and the source of 5.0.12, for the old sign-in limit that of
//! 5.0.10, for what older versions lack that of 2.2.2. It runs no flows. Revisions are
//! hashes like the real ones, but not the same.

use std::{
    collections::BTreeMap,
    sync::{Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

use otc_core::sha256_hex;
use serde_json::{Value, json};

use crate::Wire;

const WINDOW: Duration = Duration::from_secs(600);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Door {
    /// Without `adminAuth`: everybody may do everything.
    Open,
    /// `adminAuth` with names and passwords.
    Password,
    /// Sign-in over another service in the browser.
    Service,
    /// Only `adminAuth.tokens`.
    FixedTokens,
}

/// How often somebody may sign in within ten minutes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    /// 5.0.11, 4.1.19 and newer: 5 failed ones for each address and name, 50 for each
    /// name with the successful ones, then 429.
    New,
    /// Before: 5 failed ones for each name, then 500.
    Old,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Run {
    Start,
    Stop,
    Safe,
}

#[derive(Debug, Clone)]
pub struct User {
    pub name: String,
    pub password: String,
    pub permissions: Vec<String>,
}

/// One file of a module with the node types it offers.
#[derive(Debug, Clone)]
pub struct NodeSet {
    pub module: String,
    pub version: String,
    pub name: String,
    pub types: Vec<String>,
    pub enabled: bool,
    /// Why it did not load. Node-RED sends the error as it is: a text, or an object that
    /// may well be empty.
    pub err: Option<Value>,
}

impl NodeSet {
    pub fn new(module: &str, version: &str, name: &str, types: &[&str]) -> Self {
        Self {
            module: module.into(),
            version: version.into(),
            name: name.into(),
            types: types.iter().map(|t| t.to_string()).collect(),
            enabled: true,
            err: None,
        }
    }
}

#[derive(Debug, Clone)]
struct Token {
    value: String,
    user: String,
    /// What was asked for at the sign-in, such as `read`. Only this counts afterwards, not
    /// the rights of the user.
    scope: Vec<String>,
    until: Instant,
}

#[derive(Debug, Clone)]
struct Attempt {
    user: String,
    /// Failed, and no success has cleared it since.
    failed: bool,
    at: Instant,
}

/// Everything about the runtime that a test or the demo plant may change.
#[derive(Debug, Clone)]
pub struct Runtime {
    pub version: String,
    /// `httpAdminRoot` without a slash at the end.
    pub root: String,
    pub door: Door,
    pub users: Vec<User>,
    /// `adminAuth.default`: rights without a sign-in.
    pub strangers: Option<Vec<String>>,
    pub limit: Limit,
    /// Seconds. The default of Node-RED is seven days.
    pub token_life: u64,
    pub flows: Vec<Value>,
    /// `false` when the program could not be loaded at the start: nothing runs, and
    /// `GET /flows` says `null`.
    pub is_loaded: bool,
    pub sets: Vec<NodeSet>,
    /// Plugins as `(module, version, id)`.
    pub plugins: Vec<(String, String, String)>,
    pub run: Run,
    /// Stores a new program, says 200 and does not start it.
    pub never_starts: bool,
    /// Somebody else deploys this right before the next `POST /flows`.
    pub rival: Option<Vec<Value>>,
    pub project: Option<String>,
    /// `diagnostics.enabled` in settings.js.
    pub diagnostics: bool,
    /// Bytes of the computer.
    pub memory_total: u64,
    pub memory_free: u64,
    pub load: f64,
    /// Sent as they are instead of the real answer, by request such as `GET /flows`.
    pub raw: BTreeMap<String, Vec<u8>>,
    tokens: Vec<Token>,
    attempts: Vec<Attempt>,
    counter: u32,
    /// Added to the clock, so that a test does not have to wait.
    ahead: Duration,
    started: Instant,
}

impl Default for Runtime {
    /// A new installation: open to everybody, with an empty program.
    fn default() -> Self {
        Self {
            version: "5.0.12".into(),
            root: String::new(),
            door: Door::Open,
            users: Vec::new(),
            strangers: None,
            limit: Limit::New,
            token_life: 604_800,
            flows: vec![json!({"id": "f1", "type": "tab", "label": "Flow 1"})],
            is_loaded: true,
            sets: vec![
                NodeSet::new("node-red", "5.0.12", "inject", &["inject"]),
                NodeSet::new("node-red", "5.0.12", "debug", &["debug"]),
                NodeSet::new("node-red", "5.0.12", "function", &["function"]),
                NodeSet::new("node-red", "5.0.12", "junction", &["junction"]),
                NodeSet::new("node-red", "5.0.12", "exec", &["exec"]),
                NodeSet::new(
                    "node-red",
                    "5.0.12",
                    "mqtt",
                    &["mqtt in", "mqtt out", "mqtt-broker"],
                ),
            ],
            plugins: Vec::new(),
            run: Run::Start,
            never_starts: false,
            rival: None,
            project: None,
            diagnostics: true,
            memory_total: 4 << 30,
            memory_free: 3 << 30,
            load: 0.12,
            raw: BTreeMap::new(),
            tokens: Vec::new(),
            attempts: Vec::new(),
            counter: 0,
            ahead: Duration::ZERO,
            started: Instant::now(),
        }
    }
}

impl Runtime {
    /// A filling line on a small computer, with an account that may only read. The
    /// program needs the module `node-red-dashboard`.
    pub fn filling_line(user: &str, password: &str) -> Self {
        let dashboard =
            |name, types: &[&str]| NodeSet::new("node-red-dashboard", "3.6.6", name, types);
        let mut runtime = Self {
            door: Door::Password,
            users: vec![User {
                name: user.into(),
                password: password.into(),
                permissions: vec!["read".into()],
            }],
            flows: filling_flows(),
            memory_total: 1 << 30,
            memory_free: 512 << 20,
            ..Self::default()
        };
        runtime.sets.extend([
            dashboard("ui_base", &["ui_base", "ui_tab", "ui_group"]),
            dashboard("ui_gauge", &["ui_gauge"]),
        ]);
        runtime
    }

    /// Takes a module away, as a failed update does. The program then no longer starts,
    /// although the runtime still says so. Returns what [`Self::install`] brings back.
    pub fn uninstall(&mut self, module: &str) -> Vec<NodeSet> {
        let (gone, left) = std::mem::take(&mut self.sets)
            .into_iter()
            .partition(|s| s.module == module);
        self.sets = left;
        gone
    }

    pub fn install(&mut self, sets: Vec<NodeSet>) {
        self.sets.extend(sets);
    }

    /// Another person deploys: changes one property of a node.
    pub fn edit(&mut self, node: &str, property: &str, value: impl Into<Value>) {
        let node = self.flows.iter_mut().find(|n| n["id"] == node);
        if let Some(Value::Object(node)) = node {
            node.insert(property.into(), value.into());
        }
    }

    /// Lets time pass for tokens and sign-in limits.
    pub fn wait(&mut self, time: Duration) {
        self.ahead += time;
    }

    /// Tokens that still open a door.
    pub fn live_tokens(&self) -> usize {
        let now = self.now();
        self.tokens.iter().filter(|t| now < t.until).count()
    }

    pub fn rev(&self) -> String {
        sha256_hex(Value::from(self.flows.clone()).to_string().as_bytes())
    }

    /// Whether the program is really running, which the API does not tell.
    pub fn is_running(&self) -> bool {
        self.state() == "start" && self.has_all_types()
    }

    fn state(&self) -> &'static str {
        match self.run {
            _ if !self.is_loaded => "stop",
            Run::Start => "start",
            Run::Stop => "stop",
            Run::Safe => "safe",
        }
    }

    /// `5` of `5.0.12`.
    fn major(&self) -> u32 {
        let first = self.version.split('.').next();
        first.and_then(|n| n.parse().ok()).unwrap_or(0)
    }

    fn has_all_types(&self) -> bool {
        let known = |kind: &str| {
            matches!(kind, "tab" | "group" | "subflow")
                || kind
                    .strip_prefix("subflow:")
                    .is_some_and(|id| self.flows.iter().any(|n| n["id"] == id))
                || self
                    .sets
                    .iter()
                    .any(|s| s.enabled && s.err.is_none() && s.types.iter().any(|t| t == kind))
        };
        self.flows
            .iter()
            .all(|n| n["type"].as_str().is_some_and(known))
    }

    fn now(&self) -> Instant {
        Instant::now() + self.ahead
    }
}

fn filling_flows() -> Vec<Value> {
    serde_json::from_value(json!([
        {"id": "d100000000000001", "type": "tab", "label": "Dolum 1", "disabled": false,
         "info": "Sayaç ve basınç değerlerini toplar."},
        {"id": "d100000000000002", "type": "mqtt in", "z": "d100000000000001", "name": "basınç",
         "topic": "dolum/1/basinc", "qos": "1", "broker": "c100000000000001",
         "x": 120, "y": 80, "wires": [["d100000000000003"]]},
        {"id": "d100000000000003", "type": "function", "z": "d100000000000001", "name": "sınır",
         "func": "const limit = 6.5;\nif (msg.payload > limit) {\n    node.warn(\"Basınç yüksek\");\n}\nreturn msg;",
         "outputs": 1, "timeout": 0, "initialize": "", "finalize": "", "libs": [],
         "x": 290, "y": 80, "wires": [["d100000000000004"]]},
        {"id": "d100000000000004", "type": "ui_gauge", "z": "d100000000000001", "name": "Basınç",
         "group": "c100000000000002", "min": 0, "max": 10, "x": 460, "y": 80, "wires": []},
        {"id": "c100000000000001", "type": "mqtt-broker", "name": "fabrika", "broker": "127.0.0.1",
         "port": "1883", "usetls": false},
        {"id": "c100000000000002", "type": "ui_group", "name": "Dolum", "tab": "c100000000000003"},
        {"id": "c100000000000003", "type": "ui_tab", "name": "Hat 1"},
    ]))
    .expect("the program above is a list")
}

/// A request as it arrived.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    pub method: String,
    /// Without the root of the runtime.
    pub path: String,
    /// Names in lower case.
    pub headers: BTreeMap<String, String>,
    pub body: Vec<u8>,
}

impl Seen {
    fn parse(frame: &[u8]) -> Option<Self> {
        let head_end = end_of_head(frame)?;
        let head = std::str::from_utf8(&frame[..head_end]).ok()?;
        let mut lines = head.split("\r\n");
        let mut first = lines.next()?.split(' ');
        let headers = lines.filter_map(|l| l.split_once(':'));
        Some(Self {
            method: first.next()?.into(),
            path: first.next()?.into(),
            headers: headers
                .map(|(k, v)| (k.to_ascii_lowercase(), v.trim().to_owned()))
                .collect(),
            body: frame[head_end..].to_vec(),
        })
    }

    fn header(&self, name: &str) -> &str {
        self.headers.get(name).map_or("", String::as_str)
    }

    pub fn form(&self) -> BTreeMap<String, String> {
        let body = String::from_utf8_lossy(&self.body);
        body.split('&')
            .filter_map(|pair| pair.split_once('='))
            .map(|(k, v)| (from_form(k), from_form(v)))
            .collect()
    }
}

fn from_form(text: &str) -> String {
    let mut out = Vec::new();
    let mut bytes = text.bytes();
    while let Some(b) = bytes.next() {
        out.push(match b {
            b'+' => b' ',
            b'%' => {
                let digits: String = bytes.by_ref().take(2).map(char::from).collect();
                u8::from_str_radix(&digits, 16).unwrap_or(b'?')
            }
            other => other,
        });
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn end_of_head(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n").map(|n| n + 4)
}

pub struct NodeRed {
    runtime: Mutex<Runtime>,
    seen: Mutex<Vec<Seen>>,
}

impl NodeRed {
    pub fn new(runtime: Runtime) -> Self {
        Self {
            runtime: Mutex::new(runtime),
            seen: Mutex::default(),
        }
    }

    /// Reads or changes the runtime while it is running.
    pub fn with<R>(&self, f: impl FnOnce(&mut Runtime) -> R) -> R {
        f(&mut lock(&self.runtime))
    }

    /// Every request so far, in order.
    pub fn seen(&self) -> Vec<Seen> {
        lock(&self.seen).clone()
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Wire for NodeRed {
    type Session = ();

    fn frame_len(buf: &[u8]) -> Option<usize> {
        let head = end_of_head(buf)?;
        let request = Seen::parse(&buf[..head])?;
        let body = request.header("content-length").parse().unwrap_or(0);
        Some(head + body)
    }

    fn reply(&self, (): &mut (), frame: &[u8]) -> Vec<Vec<u8>> {
        let Some(mut request) = Seen::parse(frame) else {
            return vec![Reply::empty(400).bytes()];
        };
        let mut runtime = lock(&self.runtime);
        let inside = request.path.strip_prefix(&runtime.root).map(str::to_owned);
        if let Some(path) = &inside {
            request.path = path.clone();
        }
        lock(&self.seen).push(request.clone());
        let name = format!("{} {}", request.method, request.path);
        if let Some(raw) = runtime.raw.get(&name) {
            return vec![raw.clone()];
        }
        let reply = match inside {
            Some(_) => runtime.answer(&request),
            None => Reply::html(404),
        };
        vec![reply.bytes()]
    }
}

struct Reply {
    status: u16,
    kind: &'static str,
    body: Vec<u8>,
}

impl Reply {
    fn json(status: u16, body: Value) -> Self {
        Self {
            status,
            kind: "application/json; charset=utf-8",
            body: body.to_string().into_bytes(),
        }
    }

    fn empty(status: u16) -> Self {
        Self {
            status,
            kind: "text/plain",
            body: Vec::new(),
        }
    }

    fn html(status: u16) -> Self {
        Self {
            status,
            kind: "text/html; charset=utf-8",
            body: b"<!DOCTYPE html><html></html>".to_vec(),
        }
    }

    fn bytes(self) -> Vec<u8> {
        let words = match self.status {
            200 => "OK",
            204 => "No Content",
            400 => "Bad Request",
            401 => "Unauthorized",
            403 => "Forbidden",
            404 => "Not Found",
            409 => "Conflict",
            429 => "Too Many Requests",
            _ => "Internal Server Error",
        };
        let mut out = format!(
            "HTTP/1.1 {} {words}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: keep-alive\r\n\r\n",
            self.status,
            self.kind,
            self.body.len()
        )
        .into_bytes();
        out.extend(self.body);
        out
    }
}

impl Runtime {
    fn answer(&mut self, request: &Seen) -> Reply {
        let origin = request.header("origin");
        let own = format!("http://{}", request.header("host"));
        if request.method != "GET" && !origin.is_empty() && origin != own {
            return Reply::empty(403);
        }
        let needed = match (request.method.as_str(), request.path.as_str()) {
            ("GET", "/flows/state" | "/diagnostics") if self.major() < 3 => {
                return Reply::html(404);
            }
            ("GET", "/auth/login") => return self.login_page(),
            ("POST", "/auth/token") => return self.sign_in(request),
            ("POST", "/auth/revoke") if self.door == Door::Open => return Reply::html(404),
            ("POST", "/auth/revoke") => "",
            ("GET", "/settings") => "settings.read",
            ("GET", "/diagnostics") => "diagnostics.read",
            ("GET", "/flows" | "/flows/state") => "flows.read",
            ("POST", "/flows") => "flows.write",
            ("GET", "/nodes") => "nodes.read",
            ("GET", "/plugins") => "plugins.read",
            _ => return Reply::html(404),
        };
        let Some((user, rights)) = self.visitor(request) else {
            return Reply::empty(401);
        };
        if !may(&rights, needed) {
            return Reply::empty(401);
        }
        let wants_list = request.header("accept") == "application/json";
        match (request.method.as_str(), request.path.as_str()) {
            ("POST", "/auth/revoke") => {
                let gone = request.form().remove("token");
                self.tokens.retain(|t| Some(&t.value) != gone.as_ref());
                Reply::empty(200)
            }
            (_, "/settings") => self.settings(user, &rights),
            (_, "/diagnostics") => self.diagnostics(),
            (_, "/flows/state") => Reply::json(200, json!({"state": self.state()})),
            (_, "/nodes" | "/plugins") if !wants_list => Reply::html(200),
            (_, "/nodes") => Reply::json(200, self.sets.iter().map(set_entry).collect()),
            (_, "/plugins") => Reply::json(200, self.plugins.iter().map(plugin_entry).collect()),
            ("GET", _) => match request.header("node-red-api-version") {
                "v2" if !self.is_loaded => Reply::json(200, Value::Null),
                "v2" => Reply::json(200, json!({"flows": self.flows, "rev": self.rev()})),
                "" | "v1" => Reply::json(200, self.flows.clone().into()),
                _ => failure(400, "invalid_api_version"),
            },
            _ => self.deploy(request),
        }
    }

    /// Name and rights of who asks. `None` when nobody is let in like this.
    fn visitor(&self, request: &Seen) -> Option<(Option<&str>, Vec<String>)> {
        if self.door == Door::Open {
            return Some((None, vec!["*".into()]));
        }
        let now = self.now();
        let bearer = request.header("authorization").strip_prefix("Bearer ");
        let mut tokens = self.tokens.iter().filter(|t| now < t.until);
        let known = bearer
            .and_then(|value| tokens.find(|t| t.value == value))
            .and_then(|t| Some((t, self.users.iter().find(|u| u.name == t.user)?)));
        match known {
            Some((token, user)) => Some((Some(&user.name), token.scope.clone())),
            // Also with a token that is not known any more: Node-RED tries one way in
            // after the other, and the last one is that of strangers.
            None => Some((None, self.strangers.clone()?)),
        }
    }

    fn login_page(&self) -> Reply {
        Reply::json(
            200,
            match self.door {
                Door::Open | Door::FixedTokens => json!({}),
                Door::Password => json!({"type": "credentials", "prompts": [
                    {"id": "username", "type": "text", "label": "user.username"},
                    {"id": "password", "type": "password", "label": "user.password"},
                ]}),
                Door::Service => json!({"type": "strategy", "prompts": [
                    {"type": "button", "label": "Sign in", "url": "auth/strategy"},
                ]}),
            },
        )
    }

    fn sign_in(&mut self, request: &Seen) -> Reply {
        let oauth = |status, error: &str, text: &str| {
            Reply::json(status, json!({"error": error, "error_description": text}))
        };
        if self.door != Door::Password {
            return Reply::html(404);
        }
        let form = request.form();
        let field = |name: &str| form.get(name).map_or("", String::as_str);
        if field("client_id") != "node-red-admin" || field("grant_type") != "password" {
            return oauth(401, "invalid_client", "Unknown client");
        }
        let (name, scope) = (field("username").to_owned(), field("scope").to_owned());
        let now = self.now();
        self.attempts.retain(|a| now.duration_since(a.at) < WINDOW);
        let count = |failed_only: bool| {
            let of_user = self.attempts.iter().filter(|a| a.user == name);
            of_user.filter(|a| a.failed || !failed_only).count()
        };
        const LOCKED: &str = "Too many login attempts. Wait 10 minutes and try again";
        match self.limit {
            Limit::New if count(true) >= 5 || count(false) >= 50 => {
                return oauth(429, "invalid_request", LOCKED);
            }
            Limit::Old if count(true) >= 5 => {
                self.attempts.push(Attempt {
                    user: name,
                    failed: true,
                    at: now,
                });
                return oauth(500, "server_error", LOCKED);
            }
            _ => {}
        }
        let user = self.users.iter().find(|u| u.name == name);
        let scope: Vec<String> = scope.split(' ').map(str::to_owned).collect();
        let succeeded = user.is_some_and(|u| {
            u.password == field("password") && scope.iter().all(|s| may(&u.permissions, s))
        });
        self.attempts.push(Attempt {
            user: name.clone(),
            failed: !succeeded,
            at: now,
        });
        if !succeeded {
            return oauth(403, "invalid_grant", "Invalid resource owner credentials");
        }
        for attempt in self.attempts.iter_mut().filter(|a| a.user == name) {
            attempt.failed = false;
        }
        self.counter += 1;
        // Real ones are Base64 and have these signs, which a form has to escape.
        let hash = sha256_hex(format!("{name}{}", self.counter).as_bytes());
        let value = format!("+{hash}/==");
        self.tokens.push(Token {
            value: value.clone(),
            user: name,
            scope,
            until: now + Duration::from_secs(self.token_life),
        });
        Reply::json(
            200,
            json!({"access_token": value, "expires_in": self.token_life, "token_type": "Bearer"}),
        )
    }

    fn settings(&self, user: Option<&str>, rights: &[String]) -> Reply {
        let mut body = json!({
            "httpNodeRoot": "/",
            "version": self.version,
            "context": {"default": "memory", "stores": ["memory"]},
            "flowEncryptionType": "system",
            "diagnostics": {"enabled": self.diagnostics, "ui": true},
            "runtimeState": {"enabled": false, "ui": false},
        });
        if self.door != Door::Open {
            // The rights of the person, even if the token has less. One is sent as a text,
            // several as a list.
            let of_user = self.users.iter().find(|u| Some(u.name.as_str()) == user);
            let rights = match of_user.map_or(rights, |u| &u.permissions) {
                [one] => json!(one),
                many => json!(many),
            };
            body["user"] = match user {
                Some(name) => json!({"username": name, "permissions": rights}),
                None => json!({"anonymous": true, "permissions": rights}),
            };
        }
        if let Some(name) = &self.project {
            body["project"] = json!({"name": name});
        }
        Reply::json(200, body)
    }

    fn diagnostics(&self) -> Reply {
        if !self.diagnostics {
            return failure(403, "diagnostics.disabled");
        }
        let modules: BTreeMap<_, _> = self.sets.iter().map(|s| (&s.module, &s.version)).collect();
        let up = self.now().duration_since(self.started).as_secs_f64();
        let set = |on| if on { "SET" } else { "UNSET" };
        Reply::json(
            200,
            json!({
                "report": "diagnostics",
                "scope": "basic",
                "nodejs": {
                    "version": "v24.24.0", "arch": "arm64", "platform": "linux",
                    "memoryUsage": {"rss": 98_566_144, "heapTotal": 52_428_800, "heapUsed": 41_943_040},
                },
                "os": {
                    "containerised": false, "totalmem": self.memory_total,
                    "freemem": self.memory_free, "arch": "arm64",
                    "loadavg": [self.load, self.load, self.load], "platform": "linux",
                    "release": "6.12.47", "type": "Linux", "uptime": 86_400.0 + up,
                    "version": "#1 SMP PREEMPT",
                },
                "runtime": {
                    "version": self.version, "isStarted": true,
                    "flows": {"state": self.state(), "started": self.state() == "start"},
                    "modules": modules,
                    "settings": {"adminAuth": set(self.door != Door::Open), "uiHost": "UNSET"},
                },
            }),
        )
    }

    fn deploy(&mut self, request: &Seen) -> Reply {
        if let Some(rival) = self.rival.take() {
            self.flows = rival;
        }
        let Ok(body) = serde_json::from_slice::<Value>(&request.body) else {
            return Reply::html(400);
        };
        let with_rev = request.header("node-red-api-version") == "v2";
        let flows = if with_rev { &body["flows"] } else { &body };
        let Some(flows) = flows.as_array() else {
            return failure(400, "invalid_flow");
        };
        // Without a revision Node-RED overwrites whatever is there.
        if let Some(rev) = body.get("rev").and_then(Value::as_str)
            && rev != self.rev()
        {
            return failure(409, "version_mismatch");
        }
        self.flows = flows.clone();
        // Leaves the safe mode. Flows that somebody stopped stay stopped, and missing node
        // types change nothing about this answer.
        if self.run == Run::Safe && !self.never_starts {
            self.run = Run::Start;
        }
        match with_rev {
            true => Reply::json(200, json!({"rev": self.rev()})),
            false => Reply::empty(204),
        }
    }
}

fn failure(status: u16, code: &str) -> Reply {
    Reply::json(status, json!({"code": code, "message": "Error"}))
}

fn set_entry(set: &NodeSet) -> Value {
    let mut entry = json!({
        "id": format!("{}/{}", set.module, set.name), "name": set.name, "types": set.types,
        "enabled": set.enabled, "local": set.module != "node-red", "user": false,
        "module": set.module, "version": set.version,
    });
    if let Some(err) = &set.err {
        entry["err"] = err.clone();
    }
    entry
}

fn plugin_entry((module, version, id): &(String, String, String)) -> Value {
    json!({
        "id": format!("{module}/{id}"), "name": id, "enabled": true, "local": true,
        "user": false, "module": module, "version": version,
        "plugins": [{"id": id, "type": "node-red-theme", "module": module}],
    })
}

/// The rules of Node-RED: `*` for everything, `read` for all that ends in `.read`.
fn may(rights: &[String], needed: &str) -> bool {
    let kind = |of: &str| needed == of || needed.ends_with(&format!(".{of}"));
    needed.is_empty()
        || rights.iter().any(|right| match right.as_str() {
            "*" => true,
            "read" | "*.read" => kind("read"),
            "write" | "*.write" => kind("write"),
            exact => exact == needed,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(device: &NodeRed, method: &str, path: &str, headers: &str, body: &str) -> (u16, Value) {
        let request = format!(
            "{method} {path} HTTP/1.1\r\nHost: pi:1880\r\n{headers}Content-Length: {}\r\n\r\n{body}",
            body.len()
        );
        assert_eq!(NodeRed::frame_len(request.as_bytes()), Some(request.len()));
        let answer = device.reply(&mut (), request.as_bytes()).remove(0);
        let end = end_of_head(&answer).unwrap();
        let status = std::str::from_utf8(&answer[9..12]).unwrap();
        let body = serde_json::from_slice(&answer[end..]).unwrap_or(Value::Null);
        (status.parse().unwrap(), body)
    }

    fn sign_in(device: &NodeRed, password: &str) -> (u16, Value) {
        let form = format!(
            "client_id=node-red-admin&grant_type=password&scope=read&username=ay%C5%9Fe&password={password}"
        );
        ask(device, "POST", "/auth/token", "", &form)
    }

    fn line() -> NodeRed {
        NodeRed::new(Runtime::filling_line("ayşe", "a b"))
    }

    #[test]
    fn a_token_opens_what_it_was_made_for() {
        let device = line();
        assert_eq!(ask(&device, "GET", "/flows", "", "").0, 401);
        let (status, answer) = sign_in(&device, "a+b");
        assert_eq!((status, &answer["expires_in"]), (200, &json!(604_800)));
        let token = answer["access_token"].as_str().unwrap();
        let v2 = format!("Authorization: Bearer {token}\r\nNode-RED-API-Version: v2\r\n");
        let (status, flows) = ask(&device, "GET", "/flows", &v2, "");
        assert_eq!((status, flows["flows"].as_array().unwrap().len()), (200, 7));
        assert_eq!(ask(&device, "POST", "/flows", &v2, "{}").0, 401);
        device.with(|r| r.wait(Duration::from_secs(604_801)));
        assert_eq!(ask(&device, "GET", "/flows", &v2, "").0, 401);
    }

    #[test]
    fn an_unknown_token_leads_to_the_rights_of_strangers() {
        let device = line();
        let lost = "Authorization: Bearer lost\r\n";
        assert_eq!(ask(&device, "GET", "/settings", lost, "").0, 401);
        device.with(|r| r.strangers = Some(vec!["settings.read".into()]));
        let (status, about) = ask(&device, "GET", "/settings", lost, "");
        assert_eq!((status, &about["user"]["anonymous"]), (200, &json!(true)));
        assert_eq!(ask(&device, "GET", "/flows", lost, "").0, 401);
    }

    #[test]
    fn a_success_clears_failed_sign_ins_only_for_the_small_limit() {
        for (limit, status) in [(Limit::New, 429), (Limit::Old, 200)] {
            let device = line();
            device.with(|r| r.limit = limit);
            for _ in 0..10 {
                for _ in 0..4 {
                    assert_eq!(sign_in(&device, "wrong").0, 403);
                }
                assert_eq!(sign_in(&device, "a+b").0, 200);
            }
            assert_eq!(sign_in(&device, "a+b").0, status, "{limit:?}");
        }
    }

    #[test]
    fn new_versions_count_successful_sign_ins_too() {
        let device = line();
        for _ in 0..50 {
            assert_eq!(sign_in(&device, "a+b").0, 200);
        }
        assert_eq!(sign_in(&device, "a+b").0, 429);
        device.with(|r| r.wait(WINDOW));
        assert_eq!(sign_in(&device, "a+b").0, 200);
    }

    #[test]
    fn wrong_passwords_lock_the_name_in_both_versions() {
        for (limit, status) in [(Limit::New, 429), (Limit::Old, 500)] {
            let device = line();
            device.with(|r| r.limit = limit);
            for _ in 0..5 {
                assert_eq!(sign_in(&device, "wrong").0, 403, "{limit:?}");
            }
            let (got, answer) = sign_in(&device, "a+b");
            assert_eq!(got, status);
            let text = answer["error_description"].as_str().unwrap();
            assert!(text.starts_with("Too many login attempts"));
        }
    }

    #[test]
    fn a_program_is_only_replaced_when_the_revision_fits() {
        let device = NodeRed::new(Runtime::default());
        let v2 = "Node-RED-API-Version: v2\r\n";
        let rev = device.with(|r| r.rev());
        let wrong = ask(&device, "POST", "/flows", v2, r#"{"flows":[],"rev":"x"}"#);
        assert_eq!(
            (wrong.0, &wrong.1["code"]),
            (409, &json!("version_mismatch"))
        );
        let body = json!({"flows": [{"id": "1", "type": "serial in"}], "rev": rev}).to_string();
        let (status, answer) = ask(&device, "POST", "/flows", v2, &body);
        assert_eq!(
            (status, &answer["rev"]),
            (200, &json!(device.with(|r| r.rev())))
        );
        // The type is missing: nothing runs, and the state does not say so.
        assert_eq!(
            ask(&device, "GET", "/flows/state", "", "").1["state"],
            "start"
        );
        assert!(!device.with(|r| r.is_running()));
    }

    #[test]
    fn a_removed_module_is_the_fault_of_the_demo_plant() {
        let device = line();
        assert!(device.with(|r| r.is_running()));
        let gone = device.with(|r| r.uninstall("node-red-dashboard"));
        assert_eq!(gone.len(), 2);
        assert!(!device.with(|r| r.is_running()));
        device.with(|r| r.install(gone));
        assert!(device.with(|r| r.is_running()));
    }

    #[test]
    fn requests_from_foreign_pages_are_refused() {
        let device = NodeRed::new(Runtime::default());
        let foreign = "Origin: http://evil.test\r\n";
        assert_eq!(ask(&device, "POST", "/flows", foreign, "[]").0, 403);
        let own = "Origin: http://pi:1880\r\n";
        assert_eq!(ask(&device, "POST", "/flows", own, "[]").0, 204);
    }
}
