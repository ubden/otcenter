//! A server with network access, a broker and one virtual board that trusts the server.

use std::{net::TcpListener, sync::Arc, time::Duration};

use otc_server::LoadPace;
use otc_sim::mqtt::*;
use serde_json::{Value, json};

use crate::common::{Reply, Server, no_cards};

pub const BOARD: &str = "dolum-1";
pub const NAME: &str = "Dolum kartı";
pub const OLD: &str = "3f";
pub const NEW: &str = "4e";

pub fn quick() -> LoadPace {
    let mut pace = LoadPace::default();
    pace.patience.answer = Duration::from_secs(3);
    pace.patience.progress = Duration::from_secs(5);
    pace.patience.restart = Duration::from_secs(6);
    pace.patience.repeat = Duration::from_millis(500);
    pace.job = Duration::from_secs(60);
    pace
}

/// A program file for the chip, with chip revisions from 0 to 1.99.
pub fn program(chip: &str, elf: &str) -> Vec<u8> {
    let version = if elf == OLD { "1.4.0" } else { "1.5.0" };
    let program = NodeProgram {
        project: "dolum-olcum".into(),
        version: version.into(),
        elf: elf.repeat(32),
    };
    program_file(chip, (0, 199), &program, 100_000)
}

pub struct Plant {
    pub server: Server,
    pub broker: MqttBroker,
    pub board: VirtualNode,
    pub port: u16,
    pub id: String,
    /// Versions with the program that runs, and with the next one.
    pub old: String,
    pub new: String,
}

fn free_port() -> u16 {
    let probe = TcpListener::bind("127.0.0.1:0").unwrap();
    probe.local_addr().unwrap().port()
}

impl Plant {
    pub async fn new(state: NodeState, pace: LoadPace) -> Self {
        let dir = Arc::new(tempfile::tempdir().unwrap());
        Self::on(Server::start_at(dir, no_cards(), pace).await, state).await
    }

    pub async fn on(mut server: Server, state: NodeState) -> Self {
        server.set_up(false).await;
        let (chip, old) = (state.chip, state.elf[..2].to_owned());
        let broker = MqttBroker::start(([127, 0, 0, 1], 0), Rules::default());
        let broker = broker.await.unwrap();
        let pace = NodePace {
            health: Duration::from_millis(300),
            start: Duration::from_millis(200),
            trial: Duration::from_secs(2),
            ..NodePace::default()
        };
        let board = VirtualNode::start(broker.addr, BOARD, None, state, pace);
        let area = server.get("/areas").await.body[0]["id"].clone();
        let device = json!({ "area_id": area, "model_id": "espressif.esp32-s3.devkitc-1", "name": NAME,
                             "driver": "otc-node", "host": "127.0.0.1", "port": broker.addr.port(),
                             "poll_seconds": 3600, "options": { "device": BOARD } });
        let added = server.send("POST", "/devices", device).await;
        assert_eq!(added.status, 200, "{}", added.body);
        let id = added.body["id"].as_str().unwrap().to_owned();
        let mut plant = Self {
            server,
            broker,
            board,
            port: free_port(),
            id,
            old: String::new(),
            new: String::new(),
        };
        let files = [program(chip, &old), program(chip, NEW)];
        if chip == "esp8266" {
            // Such a board reports the hash of the whole file.
            plant.board.set(|s| s.elf = otc_core::sha256_hex(&files[0]));
        }
        // Until the board has spoken itself: what the broker has stored may be old.
        while plant.check().await["identity"].is_null() {
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        plant.old = plant.store(&[("dolum.bin", &files[0])]).await;
        plant.new = plant.store(&[("dolum.bin", &files[1])]).await;
        plant.network(true).await;
        plant.trust().await;
        plant
    }

    /// Monitoring looks at the board.
    pub async fn check(&self) -> Value {
        let path = format!("/devices/{}/check", self.id);
        let checked = self.server.send("POST", &path, json!({})).await;
        assert_eq!(checked.status, 200, "{}", checked.body);
        checked.body
    }

    /// Adds files to the history and returns the id of the new version.
    pub async fn store(&self, files: &[(&str, &[u8])]) -> String {
        let path = format!("/devices/{}/versions", self.id);
        let stored = self.server.upload(&path, files, "").await;
        assert_eq!(stored.status, 200, "{}", stored.body);
        let list = self.server.get(&path).await.body;
        let newest = list.as_array().unwrap().iter();
        let newest = newest.max_by_key(|v| v["number"].as_u64()).unwrap();
        newest["id"].as_str().unwrap().into()
    }

    pub async fn network(&self, enabled: bool) {
        let access = json!({ "enabled": enabled, "port": self.port, "address": "127.0.0.1" });
        let set = self.server.send("PUT", "/network", access).await;
        assert_eq!(set.status, 200, "{}", set.body);
        self.server
            .wait("/network", |n| n["running"] == enabled)
            .await;
    }

    /// What a person does once with a new board.
    pub async fn trust(&self) {
        let trust = self.server.get("/load/trust").await.body;
        let key = trust["key"].as_str().unwrap();
        assert_eq!(key.len(), 130);
        let key = (0..65).map(|i| u8::from_str_radix(&key[2 * i..2 * i + 2], 16).unwrap());
        let trust = NodeTrust {
            key: key.collect(),
            certificate: trust["certificate"].as_str().unwrap().into(),
        };
        self.board.set(|s| s.trust = Some(trust));
    }

    pub async fn look(&self, version: &str) -> Value {
        let path = format!("/devices/{}/load?version={version}", self.id);
        let look = self.server.get(&path).await;
        assert_eq!(look.status, 200, "{}", look.body);
        look.body
    }

    /// The codes of everything that is against loading the version.
    pub async fn doubts(&self, version: &str) -> Vec<String> {
        let look = self.look(version).await;
        let doubts = look["doubts"].as_array().unwrap().iter();
        doubts.map(|d| d["code"].as_str().unwrap().into()).collect()
    }

    /// Starts a load; `more` replaces what a careful person would say.
    pub async fn start(&self, version: &str, more: Value) -> Reply {
        let mut input = json!({ "version": version, "device_name": NAME, "safety": true });
        let more = more.as_object().unwrap().clone();
        input.as_object_mut().unwrap().extend(more);
        let path = format!("/devices/{}/load", self.id);
        self.server.send("POST", &path, input).await
    }

    /// Starts the load of the new version and returns the id of the job.
    pub async fn begin(&self) -> String {
        let begun = self.start(&self.new, json!({})).await;
        assert_eq!(begun.status, 200, "{}", begun.body);
        begun.body["id"].as_str().unwrap().into()
    }

    /// Pulls the plug of the board and waits until it is back.
    pub async fn replug(&mut self) {
        self.board.unplug();
        self.board.plug_in();
        for _ in 0..80 {
            if self.doubts(&self.new).await.is_empty() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!("the board does not come back");
    }

    pub async fn say(&self, word: &str, job: &str) -> Reply {
        let path = format!("/devices/{}/load/{word}", self.id);
        self.server.send("POST", &path, json!({ "job": job })).await
    }

    pub async fn job(&self, id: &str, test: impl Fn(&Value) -> bool) -> Value {
        find(&self.server, id, test).await
    }

    pub async fn ready(&self, job: &str) {
        self.job(job, |j| j["step"] == "ready").await;
    }

    pub async fn ended(&self, job: &str) -> Value {
        self.job(job, |j| !j["result"]["end"].is_null()).await
    }

    /// Loads the new version without a pause.
    pub async fn load(&self) -> Value {
        let job = self.begin().await;
        self.ready(&job).await;
        let said = self.say("restart", &job).await;
        assert_eq!(said.status, 204, "{}", said.body);
        self.ended(&job).await
    }

    /// Number of the version that the history says is running.
    pub async fn running(&self) -> Value {
        let path = format!("/devices/{}/running", self.id);
        self.server.get(&path).await.body["number"].clone()
    }

    /// Every command that a board of this broker was ever sent: topic, text and whether the
    /// broker was to keep it.
    pub fn commands(&self) -> Vec<(String, Value, bool)> {
        commands(&self.broker)
    }

    pub fn topics(&self) -> Vec<String> {
        let head = format!("otc/v1/{BOARD}/");
        let loads = self.commands().into_iter().filter_map(|(topic, _, _)| {
            let topic = topic.strip_prefix(&head).expect("another board").to_owned();
            (topic != "cmd/pins").then_some(topic)
        });
        loads.collect()
    }

    /// The address in the last job that was sent.
    pub fn address(&self) -> String {
        let commands = self.commands().into_iter().rev();
        let (_, command, _) = commands
            .into_iter()
            .find(|(topic, _, _)| topic.ends_with("cmd/load"))
            .expect("no job was sent");
        let job: Value = serde_json::from_str(command["job"].as_str().unwrap()).unwrap();
        job["url"].as_str().unwrap().into()
    }

    /// Kinds of the events of the board, the oldest first.
    pub async fn events(&self) -> Vec<String> {
        kinds(&self.server, "/events", "kind").await
    }

    /// What people did with loads, the oldest first.
    pub async fn audit(&self) -> Vec<String> {
        let all = kinds(&self.server, "/audit", "action").await;
        all.into_iter().filter(|a| a.starts_with("load.")).collect()
    }
}

pub fn commands(broker: &MqttBroker) -> Vec<(String, Value, bool)> {
    let seen = broker.seen().into_iter();
    seen.filter_map(|s| match s {
        Seen::Publish {
            topic,
            payload,
            retain,
            ..
        } if topic.contains("/cmd/") => {
            let command = serde_json::from_slice(&payload).unwrap_or_default();
            Some((topic, command, retain))
        }
        _ => None,
    })
    .collect()
}

pub async fn find(server: &Server, id: &str, test: impl Fn(&Value) -> bool) -> Value {
    let of = |v: &Value| v.as_array()?.iter().find(|j| j["id"] == id).cloned();
    let list = server.wait("/jobs", |v| of(v).is_some_and(|j| test(&j)));
    of(&list.await).unwrap()
}

pub async fn kinds(server: &Server, path: &str, field: &str) -> Vec<String> {
    let list = server.get(path).await.body;
    let list = list.get("events").unwrap_or(&list);
    let list = list.as_array().unwrap_or_else(|| panic!("{list}")).iter();
    list.rev()
        .map(|e| e[field].as_str().unwrap().into())
        .collect()
}
