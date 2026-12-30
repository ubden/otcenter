//! A virtual board that speaks `docs/protokol/otc-dugumu.md`.

mod fetch;
mod form;
mod image;
mod load;
mod state;

use std::{
    io,
    net::SocketAddr,
    sync::{Arc, Mutex},
    time::Duration,
};

use serde::Deserialize;
use serde_json::{Value, json};
use tokio::{task::JoinHandle, time::Instant};

use super::{packet::Publish, station::Station};
use form::{Id, One, Whole, parse};
use load::{Bay, LoadCommand, refusal, reply};

pub use image::{NodeProgram, program_file};
pub use load::{LoadTrouble, NodeTrust};
pub use state::{NodePin, NodeState, NodeTrouble};

/// How often the board looks at its own pins.
const LOOK: Duration = Duration::from_millis(20);
/// Pause of a moving board between two changes.
const MOVE: Duration = Duration::from_secs(1);

const GONE: &str = r#"{"v":1,"online":false}"#;

/// Pace of what the board does by itself.
#[derive(Debug, Clone, Copy)]
pub struct NodePace {
    pub health: Duration,
    pub report: Duration,
    /// How long a restart takes.
    pub start: Duration,
    /// A new program that nobody confirms for this long is given up.
    pub trial: Duration,
}

impl Default for NodePace {
    fn default() -> Self {
        Self {
            health: Duration::from_secs(60),
            report: Duration::from_secs(60),
            start: Duration::from_secs(2),
            trial: Duration::from_secs(180),
        }
    }
}

/// A running board. Dropping it pulls the plug: the broker sends the will.
pub struct VirtualNode {
    pub state: Arc<Mutex<NodeState>>,
    broker: SocketAddr,
    name: String,
    login: Option<(String, String)>,
    pace: NodePace,
    task: Option<JoinHandle<()>>,
}

impl Drop for VirtualNode {
    fn drop(&mut self) {
        self.unplug();
    }
}

impl VirtualNode {
    /// Connects, and connects again whenever the broker was away.
    pub fn start(
        broker: SocketAddr,
        name: &str,
        login: Option<(String, String)>,
        state: NodeState,
        pace: NodePace,
    ) -> Self {
        let mut node = Self {
            state: Arc::new(Mutex::new(state)),
            broker,
            name: name.into(),
            login,
            pace,
            task: None,
        };
        node.plug_in();
        node
    }

    pub fn set(&self, change: impl FnOnce(&mut NodeState)) {
        change(&mut self.state.lock().unwrap());
    }

    /// The connection breaks off without a goodbye.
    pub fn unplug(&mut self) {
        if let Some(task) = self.task.take() {
            task.abort();
        }
    }

    pub fn plug_in(&mut self) {
        self.unplug();
        let mut board = Board {
            state: self.state.clone(),
            root: format!("otc/v1/{}", self.name),
            name: self.name.clone(),
            pace: self.pace,
            seq: 0,
            beat: 0,
            bay: Bay::default(),
            started: Instant::now(),
        };
        {
            // A program on trial does not survive a power cut.
            let mut state = self.state.lock().unwrap();
            if state.previous.is_some() {
                load::start(&mut state, None);
                state.reset = "power_on";
            }
        }
        let (broker, name, login) = (self.broker, self.name.clone(), self.login.clone());
        self.task = Some(tokio::spawn(async move {
            loop {
                let will = (format!("{}/status", board.root), GONE.into());
                let filter = format!("{}/cmd/#", board.root);
                if let Ok(station) =
                    Station::connect(broker, &name, login.clone(), will, filter).await
                    && let Ok(program) = board.work(station).await
                {
                    board.restart(program).await;
                } else if board.trial_is_over() {
                    board.restart(None).await;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        }));
    }
}

/// What a running live request asked for.
struct Live {
    until: Instant,
    every: Duration,
    sent: Instant,
}

struct Board {
    state: Arc<Mutex<NodeState>>,
    name: String,
    root: String,
    pace: NodePace,
    seq: u64,
    beat: u64,
    bay: Bay,
    started: Instant,
}

/// What follows from a command.
enum Next {
    GoOn,
    Report(Live),
    /// With the program that is to start, if there is one.
    Restart(Option<NodeProgram>),
}

#[derive(Deserialize)]
struct Watch {
    #[serde(rename = "v")]
    _v: One,
    id: Id,
    every_ms: Whole,
    for_s: Whole,
}

#[derive(Deserialize)]
struct Restart {
    #[serde(rename = "v")]
    _v: One,
    id: Id,
    load: String,
    sig: String,
}

#[derive(Deserialize)]
struct Confirm {
    #[serde(rename = "v")]
    _v: One,
    id: Id,
    elf: String,
    sig: String,
}

impl Board {
    /// Runs until the connection breaks, or returns what the restart is to start.
    async fn work(&mut self, mut station: Station) -> io::Result<Option<NodeProgram>> {
        let mut told = self.copy();
        self.status(&mut station, &told).await?;
        self.health(&mut station, &told).await?;
        self.report(&mut station, &told, None).await?;
        let start = Instant::now();
        let (mut health_at, mut report_at) = (start + self.pace.health, start + self.pace.report);
        let mut moved = start;
        let mut live: Option<Live> = None;
        loop {
            let command = station.command(LOOK).await?;
            let now = Instant::now();
            if now.duration_since(moved) >= MOVE {
                moved = now;
                self.beat += 1;
                let mut state = self.state.lock().unwrap();
                state.up += MOVE.as_secs();
                if state.moving {
                    state.step(self.beat);
                }
            }
            let state = self.copy();
            if state.trouble == NodeTrouble::Mute {
                continue;
            }
            // What the broker had stored is no command of today.
            if let Some(command) = command.filter(|c| !c.retain) {
                match self.answer(&mut station, &state, &command).await? {
                    Next::GoOn => {}
                    Next::Report(asked) => {
                        self.report(&mut station, &state, None).await?;
                        (told, live) = (state, Some(asked));
                        continue;
                    }
                    Next::Restart(program) => {
                        let _ = self.leave(&mut station).await;
                        return Ok(program);
                    }
                }
            }
            if let Some(news) = self.bay.news() {
                self.reply(&mut station, &state, news).await?;
            }
            if self.trial_is_over() {
                let _ = self.leave(&mut station).await;
                return Ok(None);
            }
            if state.status() != told.status() {
                self.status(&mut station, &state).await?;
            }
            // `up` alone moves every second and is no reason to report.
            let news = NodeState {
                up: told.up,
                ..state.clone()
            }
            .health()
                != told.health()
                || state.up < told.up;
            if news || now >= health_at {
                health_at = now + self.pace.health;
                self.health(&mut station, &state).await?;
            }
            live = live.filter(|l| now < l.until);
            if now >= report_at {
                report_at = now + self.pace.report;
                self.report(&mut station, &state, None).await?;
            } else if let Some(l) = &mut live {
                if now.duration_since(l.sent) < l.every {
                    told = NodeState {
                        pins: told.pins,
                        ..state
                    };
                    continue;
                }
                if state.pins != told.pins {
                    l.sent = now;
                    self.report(&mut station, &state, Some(&told.pins)).await?;
                }
            }
            told = state;
        }
    }

    fn copy(&self) -> NodeState {
        self.state.lock().unwrap().clone()
    }

    fn trial_is_over(&self) -> bool {
        let on_trial = self.state.lock().unwrap().previous.is_some();
        on_trial && self.started.elapsed() >= self.pace.trial
    }

    /// Says goodbye before a restart.
    async fn leave(&self, station: &mut Station) -> io::Result<()> {
        let topic = format!("{}/status", self.root);
        station.publish(topic, GONE, 1, true).await?;
        // A connection that is closed with something unread takes the last words with it.
        while station.command(LOOK * 3).await?.is_some() {}
        Ok(())
    }

    async fn restart(&mut self, program: Option<NodeProgram>) {
        self.bay = Bay::default();
        if self.copy().loading == LoadTrouble::StaysAway {
            std::future::pending::<()>().await;
        }
        tokio::time::sleep(self.pace.start).await;
        load::start(&mut self.state.lock().unwrap(), program);
        self.started = Instant::now();
    }

    async fn say(
        &self,
        station: &mut Station,
        state: &NodeState,
        what: &str,
        value: Value,
        (qos, retain): (u8, bool),
    ) -> io::Result<()> {
        let payload = match state.trouble {
            NodeTrouble::Garbage => br#"{"v":1,"pins":[{"a":"#.to_vec(),
            NodeTrouble::Oversized => vec![b'x'; 100_000],
            _ => value.to_string().into_bytes(),
        };
        let topic = format!("{}/{what}", self.root);
        station.publish(topic, payload, qos, retain).await
    }

    async fn status(&self, station: &mut Station, state: &NodeState) -> io::Result<()> {
        self.say(station, state, "status", state.status(), (1, true))
            .await
    }

    async fn health(&self, station: &mut Station, state: &NodeState) -> io::Result<()> {
        self.say(station, state, "health", state.health(), (1, true))
            .await
    }

    /// All pins, or only those that differ from `before`.
    async fn report(
        &mut self,
        station: &mut Station,
        state: &NodeState,
        before: Option<&[NodePin]>,
    ) -> io::Result<()> {
        self.seq += 1;
        if before.is_some() && state.trouble == NodeTrouble::Loses && self.seq.is_multiple_of(2) {
            return Ok(());
        }
        let pins: Vec<Value> = state
            .pins
            .iter()
            .filter(|p| before.is_none_or(|b| !b.contains(p)))
            .map(NodePin::json)
            .collect();
        let value = json!({
            "v": state.contract(), "seq": self.seq, "full": before.is_none(), "pins": pins,
        });
        self.say(station, state, "pins", value, (0, false)).await
    }

    async fn reply(
        &self,
        station: &mut Station,
        state: &NodeState,
        mut value: Value,
    ) -> io::Result<()> {
        if state.loading == LoadTrouble::ForeignId {
            value["id"] = json!("f0e1");
        }
        let topic = format!("reply/{}", value["id"].as_str().unwrap_or_default());
        self.say(station, state, &topic, value, (1, false)).await
    }

    async fn answer(
        &mut self,
        station: &mut Station,
        state: &NodeState,
        command: &Publish,
    ) -> io::Result<Next> {
        let topic = command.topic.strip_prefix(&self.root).unwrap_or_default();
        let (value, next) = match topic {
            "/cmd/pins" => match self.watch(state, &command.payload) {
                Some(answer) => answer,
                None => return Ok(Next::GoOn),
            },
            "/cmd/load" => {
                let Some(ask) = parse::<LoadCommand>(&command.payload) else {
                    return Ok(Next::GoOn);
                };
                let mut state = self.state.lock().unwrap();
                (self.bay.take(&mut state, &self.name, &ask), Next::GoOn)
            }
            "/cmd/restart" => {
                let Some(ask) = parse::<Restart>(&command.payload) else {
                    return Ok(Next::GoOn);
                };
                let program = self.bay.release(state, &self.name, &ask.load, &ask.sig);
                match program {
                    Ok(program) => (reply(&ask.id.0, "accepted"), Next::Restart(program)),
                    Err(why) => (refusal(&ask.id.0, "refused", why), Next::GoOn),
                }
            }
            "/cmd/confirm" if state.loading != LoadTrouble::Deaf => {
                let Some(ask) = parse::<Confirm>(&command.payload) else {
                    return Ok(Next::GoOn);
                };
                (self.confirm(&ask), Next::GoOn)
            }
            _ => return Ok(Next::GoOn),
        };
        self.reply(station, state, value).await?;
        Ok(next)
    }

    fn confirm(&self, ask: &Confirm) -> Value {
        let mut state = self.state.lock().unwrap();
        let may = self.bay.may_confirm(&state, &self.name, &ask.elf, &ask.sig);
        if let Err(why) = may {
            return refusal(&ask.id.0, "refused", why);
        }
        (state.confirmed, state.previous) = (true, None);
        reply(&ask.id.0, "accepted")
    }

    /// Answers `cmd/pins`.
    fn watch(&self, state: &NodeState, payload: &[u8]) -> Option<(Value, Next)> {
        let ask: Watch = parse(payload)?;
        let (id, every, seconds) = (&ask.id.0, ask.every_ms.0, ask.for_s.0);
        if !(200..=60_000).contains(&every) || !(1..=60).contains(&seconds) {
            return None;
        }
        if state.trouble == NodeTrouble::Busy {
            return Some((refusal(id, "refused", "busy"), Next::GoOn));
        }
        let now = Instant::now();
        let live = Live {
            until: now + Duration::from_secs(seconds),
            every: Duration::from_millis(every),
            sent: now,
        };
        Some((reply(id, "accepted"), Next::Report(live)))
    }
}
