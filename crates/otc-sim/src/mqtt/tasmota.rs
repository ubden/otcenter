//! A virtual board with Tasmota, written from the sources of Tasmota 13.2 to 16.1:
//! `support_command.ino`, `support_tasmota.ino` and `xdrv_12_discovery.ino`.
//!
//! Like the real one it obeys whoever may write to its topic: `Power` switches the
//! relay and `GPIO<n> <value>` changes the board. On some releases even `GPIO 255`,
//! meant as a question, does. Tests look at `obeyed` to prove that nobody asked for it.

use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    net::SocketAddr,
    sync::{Arc, Mutex},
    time::Duration,
};

use serde_json::{Map, Value, json};
use tokio::{task::JoinHandle, time::Instant};

use super::station::Station;

const MOVE: Duration = Duration::from_secs(1);

/// Function numbers of `tasmota_template.h`: place in the list times 32, plus the index.
pub mod function {
    pub const NONE: u16 = 0;
    pub const BUTTON1: u16 = 32;
    pub const SWITCH1: u16 = 160;
    pub const RELAY1: u16 = 224;
    pub const LED1_INVERTED: u16 = 320;
    pub const PWM1: u16 = 416;
    pub const I2C_SCL: u16 = 608;
    pub const I2C_SDA: u16 = 640;
}

/// How a board misbehaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TasmotaTrouble {
    #[default]
    None,
    /// Connected, but answers nothing.
    Mute,
    /// Answers with broken JSON.
    Garbage,
    /// Answers with valid JSON of the wrong shape.
    Nonsense,
}

#[derive(Debug, Clone)]
pub struct TasmotaState {
    pub version: String,
    pub hardware: &'static str,
    pub module: &'static str,
    pub name: &'static str,
    /// Twelve hexadecimal digits without colons.
    pub mac: &'static str,
    pub ip: &'static str,
    /// Function number and name of every GPIO.
    pub pins: BTreeMap<u8, (u16, &'static str)>,
    /// Those whose function comes with the module; the user cannot change it.
    pub fixed: BTreeSet<u8>,
    /// Level at the pins; missing ones are low.
    pub levels: BTreeMap<u8, bool>,
    pub up: u64,
    /// Kilobytes, as Tasmota counts.
    pub heap: u32,
    pub signal: i32,
    pub restart_reason: &'static str,
    pub crashed: bool,
    /// SetOption4: answers under the name of the command instead of `RESULT`.
    pub own_topics: bool,
    /// Changes its switch by itself, for the demo plant.
    pub moving: bool,
    pub trouble: TasmotaTrouble,
    /// Commands other than questions, whether they changed the board or not.
    pub obeyed: Vec<(String, String)>,
}

impl TasmotaState {
    /// A relay box with an ESP8266.
    pub fn relay_box() -> Self {
        Self {
            version: "16.1.0(release-tasmota)".into(),
            hardware: "ESP8266EX",
            module: "Sonoff Basic",
            name: "Pompa",
            mac: "5CCF7F112233",
            ip: "10.0.4.31",
            pins: BTreeMap::from([
                (0, (function::BUTTON1, "Button1")),
                (1, (function::NONE, "None")),
                (4, (function::I2C_SDA, "I2C SDA1")),
                (5, (function::I2C_SCL, "I2C SCL1")),
                (12, (function::RELAY1, "Relay1")),
                (13, (function::LED1_INVERTED, "Led_i1")),
                (14, (function::SWITCH1, "Switch1")),
                (15, (function::PWM1, "PWM1")),
            ]),
            fixed: BTreeSet::from([0, 12, 13]),
            levels: BTreeMap::from([(0, true), (4, true), (5, true), (12, true), (14, false)]),
            up: 90_000,
            heap: 25,
            signal: -58,
            restart_reason: "Power On",
            crashed: false,
            own_topics: false,
            moving: false,
            trouble: TasmotaTrouble::None,
            obeyed: Vec::new(),
        }
    }

    /// An ESP32 with the last release that takes `GPIO 255` for an order.
    pub fn old_esp32() -> Self {
        Self {
            version: "14.5.0(release-tasmota32)".into(),
            hardware: "ESP32-D0WD-V3 v3.0",
            module: "ESP32-DevKit",
            pins: BTreeMap::from([
                (1, (function::NONE, "None")),
                (5, (function::LED1_INVERTED, "Led_i1")),
                (12, (function::RELAY1, "Relay1")),
                (14, (function::SWITCH1, "Switch1")),
            ]),
            fixed: BTreeSet::from([5]),
            levels: BTreeMap::from([(5, true), (12, true)]),
            heap: 160,
            ..Self::relay_box()
        }
    }

    /// Major and minor number of the version.
    fn release(&self) -> (u32, u32) {
        let mut parts = self.version.split('.').map_while(|p| p.parse().ok());
        (parts.next().unwrap_or(0), parts.next().unwrap_or(0))
    }

    /// `CmndGpio` without a number in the command means GPIO1. Up to 14.5 it stores every
    /// function the board knows, and an ESP32 has a relay 32, number 255, from 14.4 on.
    fn stores_255(&self) -> bool {
        self.hardware.starts_with("ESP32")
            && ((14, 4)..(14, 6)).contains(&self.release())
            && self.pins.contains_key(&1)
            && !self.fixed.contains(&1)
    }

    /// The program ran into an exception and started again.
    pub fn crash(&mut self) {
        (self.restart_reason, self.crashed, self.up) = ("Exception", true, 30);
    }

    pub fn recover(&mut self) {
        (self.restart_reason, self.crashed, self.up) = ("Power On", false, 90_000);
        self.trouble = TasmotaTrouble::None;
    }

    fn sts(&self) -> Value {
        json!({
            "Time": "2026-12-29T10:00:00",
            "Uptime": format!("{}T{:02}:{:02}:{:02}",
                self.up / 86_400, self.up / 3600 % 24, self.up / 60 % 60, self.up % 60),
            "UptimeSec": self.up, "Heap": self.heap, "SleepMode": "Dynamic", "Sleep": 50,
            "LoadAvg": 19, "MqttCount": 1,
            "POWER": if self.levels.get(&12) == Some(&true) { "ON" } else { "OFF" },
            "Wifi": {
                "AP": 1, "SSId": "Fabrika-IoT", "BSSId": "AA:BB:CC:00:11:22", "Channel": 6,
                "Mode": "11n", "RSSI": (2 * (self.signal + 100)).clamp(0, 100),
                "Signal": self.signal, "LinkCount": 1, "Downtime": "0T00:00:03",
            },
            "Hostname": "pompa-8755", "IPAddress": self.ip,
        })
    }

    fn mac_with_colons(&self) -> String {
        let pairs: Vec<&str> = (0..6).map(|i| &self.mac[2 * i..2 * i + 2]).collect();
        pairs.join(":")
    }

    /// One part of the answer to `Status`, or `None` when the board skips it.
    fn status(&self, part: u8, topic: &str) -> Option<Value> {
        Some(match part {
            0 => json!({ "Status": {
                "Module": 1, "DeviceName": self.name, "FriendlyName": [self.name],
                "Topic": topic, "ButtonTopic": "0", "Power": "1", "PowerOnState": 3,
            }}),
            1 => json!({ "StatusPRM": {
                "Baudrate": 115_200, "SerialConfig": "8N1", "GroupTopic": "tasmotas",
                "RestartReason": self.restart_reason, "Uptime": "1T01:00:00", "Sleep": 50,
                "BootCount": 12, "SaveCount": 40,
            }}),
            2 => json!({ "StatusFWR": {
                "Version": self.version, "BuildDateTime": "2026-11-20T09:15:00", "Boot": 31,
                "Core": "2_7_8", "SDK": "2.2.2-dev(38a443e)", "CpuFrequency": 80,
                "Hardware": self.hardware, "CR": "372/699",
            }}),
            3 => json!({ "StatusLOG": { "SSId": ["Fabrika-IoT", ""], "TelePeriod": 300 } }),
            4 => json!({ "StatusMEM": { "ProgramSize": 650, "Free": 352, "Heap": self.heap } }),
            5 => json!({ "StatusNET": {
                "Hostname": "pompa-8755", "IPAddress": self.ip, "Gateway": "10.0.4.1",
                "Mac": self.mac_with_colons(), "Webserver": 2, "HTTP_API": 1,
            }}),
            6 => json!({ "StatusMQT": { "MqttHost": "10.0.1.5", "MqttUser": "pompa" } }),
            7 => json!({ "StatusTIM": { "UTC": "2026-12-29T07:00:00Z" } }),
            8 | 10 => json!({ "StatusSNS": { "Time": "2026-12-29T10:00:00" } }),
            11 => json!({ "StatusSTS": self.sts() }),
            12 if self.crashed => json!({ "StatusSTK": {
                "Exception": 28, "Reason": self.restart_reason,
                "EPC": ["40212a1c", "00000000", "00000000"], "EXCVADDR": "00000000",
            }}),
            _ => return None,
        })
    }

    fn functions(&self, with_fixed: bool) -> Value {
        let shown = self
            .pins
            .iter()
            .filter(|(n, _)| with_fixed || !self.fixed.contains(n));
        let pins: Map<String, Value> = shown
            .map(|(n, (code, name))| {
                let one = if self.release() < (14, 6) {
                    json!({ code.to_string(): name })
                } else {
                    json!({ *name: code })
                };
                (format!("GPIO{n}"), one)
            })
            .collect();
        if pins.is_empty() {
            return json!({ "GPIO": "Not supported" });
        }
        Value::Object(pins)
    }

    fn levels(&self) -> Value {
        let pins = self.pins.iter().filter(|(_, (code, _))| *code != 0);
        let levels = pins.map(|(n, _)| {
            let on = self.levels.get(n).copied().unwrap_or(false);
            (format!("GPIO{n}"), json!(u8::from(on)))
        });
        json!({ "GPIORead": Value::Object(levels.collect()) })
    }

    fn announcement(&self, topic: &str, full_topic: &str) -> Value {
        json!({
            "ip": self.ip, "dn": self.name, "fn": [self.name, null], "hn": "pompa-8755",
            "mac": self.mac, "md": self.module, "ty": 0, "if": 0, "cam": 0,
            "ofln": "Offline", "onln": "Online", "state": ["OFF", "ON", "TOGGLE", "HOLD"],
            "sw": self.version.split('(').next(), "t": topic, "ft": full_topic,
            "tp": ["cmnd", "stat", "tele"], "rl": [1, 0], "so": { "4": u8::from(self.own_topics) },
            "ver": 1,
        })
    }
}

/// A running board. Dropping it pulls the plug: the broker sends the will.
pub struct VirtualTasmota {
    pub state: Arc<Mutex<TasmotaState>>,
    task: JoinHandle<()>,
}

impl Drop for VirtualTasmota {
    fn drop(&mut self) {
        self.task.abort();
    }
}

pub const FULL_TOPIC: &str = "%prefix%/%topic%/";

impl VirtualTasmota {
    /// `full_topic` is the FullTopic setting, normally [`FULL_TOPIC`].
    pub fn start(
        broker: SocketAddr,
        topic: &str,
        full_topic: &str,
        login: Option<(String, String)>,
        state: TasmotaState,
    ) -> Self {
        let state = Arc::new(Mutex::new(state));
        let board = Board {
            state: state.clone(),
            topic: topic.into(),
            full_topic: full_topic.into(),
        };
        let task = tokio::spawn(async move {
            loop {
                let will = (board.name("tele", "LWT"), b"Offline".to_vec());
                let client = format!("DVES_{}", board.topic);
                let filter = board.name("cmnd", "#");
                if let Ok(station) =
                    Station::connect(broker, &client, login.clone(), will, filter).await
                {
                    let _ = board.work(station).await;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        });
        Self { state, task }
    }

    pub fn set(&self, change: impl FnOnce(&mut TasmotaState)) {
        change(&mut self.state.lock().unwrap());
    }
}

struct Board {
    state: Arc<Mutex<TasmotaState>>,
    topic: String,
    full_topic: String,
}

impl Board {
    fn name(&self, prefix: &str, what: &str) -> String {
        let head = self.full_topic.replace("%prefix%", prefix);
        format!("{}{what}", head.replace("%topic%", &self.topic))
    }

    fn copy(&self) -> TasmotaState {
        self.state.lock().unwrap().clone()
    }

    async fn work(&self, mut station: Station) -> io::Result<()> {
        let state = self.copy();
        station
            .publish(self.name("tele", "LWT"), "Online", 0, true)
            .await?;
        let found = state.announcement(&self.topic, &self.full_topic);
        let topic = format!("tasmota/discovery/{}/config", state.mac);
        station.publish(topic, found.to_string(), 0, true).await?;
        let mut told = Instant::now();
        let mut moved = told;
        let mut beat = 0u64;
        self.tell_state(&mut station).await?;
        loop {
            let command = station.command(Duration::from_millis(50)).await?;
            if moved.elapsed() >= MOVE {
                moved = Instant::now();
                beat += 1;
                let mut state = self.state.lock().unwrap();
                state.up += MOVE.as_secs();
                if state.moving {
                    state.levels.insert(14, (beat / 4).is_multiple_of(2));
                }
            }
            if told.elapsed() >= Duration::from_secs(300) {
                told = Instant::now();
                self.tell_state(&mut station).await?;
            }
            if let Some(said) = command {
                let payload = String::from_utf8_lossy(&said.payload).into_owned();
                let command = said.topic.rsplit('/').next().unwrap_or_default().to_owned();
                self.obey(&mut station, &command, &payload).await?;
            }
        }
    }

    async fn tell_state(&self, station: &mut Station) -> io::Result<()> {
        let state = self.copy();
        let topic = self.name("tele", "STATE");
        station
            .publish(topic, state.sts().to_string(), 0, false)
            .await
    }

    async fn obey(&self, station: &mut Station, command: &str, payload: &str) -> io::Result<()> {
        let state = self.copy();
        let number = |c: &str| {
            c.trim_start_matches(|c: char| c.is_ascii_alphabetic())
                .len()
        };
        let upper = command.to_ascii_uppercase();
        let indexed = number(command) > 0;
        match upper.as_str() {
            "STATUS" => {
                let parts: Vec<u8> = match payload.trim() {
                    "" => vec![0],
                    "0" => (0..=13).filter(|n| *n != 8).collect(),
                    n => match n.parse() {
                        Ok(n @ 1..=13) => vec![n],
                        _ => return Ok(()),
                    },
                };
                if parts == [12] && !state.crashed {
                    let value = json!({ "Command": "Error", "Input": "STATUS 12" });
                    return self.result(station, &state, "STATUS", value).await;
                }
                for part in parts {
                    let Some(value) = state.status(part, &self.topic) else {
                        continue;
                    };
                    let what = match part {
                        0 => "STATUS".into(),
                        n => format!("STATUS{n}"),
                    };
                    self.reply(station, &state, &what, value).await?;
                }
                Ok(())
            }
            "STATE" => self.result(station, &state, "STATE", state.sts()).await,
            "GPIO" if !indexed && payload.is_empty() => {
                let list = state.functions(false);
                self.result(station, &state, "GPIO", list).await
            }
            "GPIO" if !indexed && payload == "255" => {
                let list = {
                    let mut state = self.state.lock().unwrap();
                    if state.stores_255() {
                        state.obeyed.push((command.into(), payload.into()));
                        state.pins.insert(1, (255, "Relay32"));
                        state.up = 0;
                    }
                    state.functions(true)
                };
                self.result(station, &state, "GPIO", list).await
            }
            "GPIOREAD" if state.release() < (13, 3) => {
                let value = json!({ "Command": "Unknown", "Input": "GPIOREAD" });
                self.result(station, &state, "COMMAND", value).await
            }
            "GPIOREAD" => {
                self.result(station, &state, "GPIOREAD", state.levels())
                    .await
            }
            _ => {
                let mut state = self.state.lock().unwrap();
                state.obeyed.push((command.into(), payload.into()));
                if upper.starts_with("POWER") {
                    let old = state.levels.get(&12).copied().unwrap_or(false);
                    let new = match payload.to_ascii_uppercase().as_str() {
                        "0" | "OFF" | "FALSE" => false,
                        "1" | "ON" | "TRUE" => true,
                        "2" | "TOGGLE" => !old,
                        _ => old,
                    };
                    state.levels.insert(12, new);
                }
                Ok(())
            }
        }
    }

    async fn result(
        &self,
        station: &mut Station,
        state: &TasmotaState,
        command: &str,
        value: Value,
    ) -> io::Result<()> {
        let what = if state.own_topics { command } else { "RESULT" };
        self.reply(station, state, what, value).await
    }

    async fn reply(
        &self,
        station: &mut Station,
        state: &TasmotaState,
        what: &str,
        value: Value,
    ) -> io::Result<()> {
        let text = match state.trouble {
            TasmotaTrouble::Mute => return Ok(()),
            TasmotaTrouble::Garbage => {
                let text = value.to_string();
                text.chars().take(text.len() / 2).collect()
            }
            TasmotaTrouble::Nonsense => {
                json!({ "GPIORead": [1, 2], "StatusSTS": "yes", "StatusNET": 5 }).to_string()
            }
            TasmotaTrouble::None => value.to_string(),
        };
        station
            .publish(self.name("stat", what), text, 0, false)
            .await
    }
}
