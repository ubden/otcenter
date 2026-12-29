//! The web server of a virtual board with Tasmota: commands over `/cm`.
//!
//! Written from the sources of Tasmota 13.3, 14.5, 14.6 and 16.1: `HandleHttpCommand`,
//! `HttpCheckPriviledgedAccess`, `CmndStatus`, `CmndGpio` and `CmndGpioRead`. Like the
//! real one it obeys every command; `obeyed` shows what it was told to do.

use std::{collections::BTreeMap, sync::Mutex, time::Instant};

use serde_json::{Map, Value, json};

use crate::{
    Wire,
    http::{self, Seen, answer, lock},
    mqtt::function,
};

type Release = (u32, u32, u32);

/// Function number and name of a pin.
#[derive(Debug, Clone, Copy)]
pub struct Pin {
    pub code: u16,
    pub name: &'static str,
    /// Set by the template of the board, so nobody can change it in the settings.
    pub fixed: bool,
}

const fn pin(code: u16, name: &'static str, fixed: bool) -> Pin {
    Pin { code, name, fixed }
}

#[derive(Debug, Clone)]
pub struct Board {
    pub version: String,
    pub hardware: &'static str,
    pub name: &'static str,
    pub mac: &'static str,
    pub ip: &'static str,
    /// `WebPassword`
    pub password: Option<String>,
    /// SetOption128: commands over HTTP are allowed without coming from the own page.
    pub allows_commands: bool,
    /// Web server in user mode: every address shows the main page.
    pub only_pages: bool,
    pub pins: BTreeMap<u8, Pin>,
    pub levels: BTreeMap<u8, bool>,
    pub up: u64,
    /// Kilobytes.
    pub heap: u32,
    pub signal: i32,
    pub restart_reason: &'static str,
    pub crashed: bool,
    /// The switch and the relay change by themselves, for the demo plant.
    pub moving: bool,
    /// Sent as they are instead of the real answer, by command such as `Status 0`.
    pub raw: BTreeMap<String, Vec<u8>>,
    /// Commands that changed the board.
    pub obeyed: Vec<String>,
    started: Instant,
}

const RELAY: u8 = 12;
const SWITCH: u8 = 14;

impl Board {
    /// A relay for a pump with an ESP8266, whose relay and LED are fixed by its template.
    pub fn pump_relay(password: Option<&str>) -> Self {
        use function::*;
        Self {
            version: "16.1.0(release-tasmota)".into(),
            hardware: "ESP8266EX",
            name: "Drenaj pompası",
            mac: "5C:CF:7F:44:55:66",
            ip: "10.0.4.32",
            password: password.map(Into::into),
            allows_commands: true,
            only_pages: false,
            pins: BTreeMap::from([
                (0, pin(BUTTON1, "Button1", true)),
                (1, pin(NONE, "None", false)),
                (4, pin(I2C_SDA, "I2C SDA1", false)),
                (5, pin(I2C_SCL, "I2C SCL1", false)),
                (RELAY, pin(RELAY1, "Relay1", true)),
                (13, pin(LED1_INVERTED, "Led_i1", true)),
                (SWITCH, pin(SWITCH1, "Switch1", false)),
            ]),
            levels: BTreeMap::from([(0, true), (4, true), (5, true), (RELAY, true)]),
            up: 172_800,
            heap: 24,
            signal: -63,
            restart_reason: "Power On",
            crashed: false,
            moving: false,
            raw: BTreeMap::new(),
            obeyed: Vec::new(),
            started: Instant::now(),
        }
    }

    /// The program ran into an exception and started again.
    pub fn crash(&mut self) {
        (self.restart_reason, self.crashed) = ("Exception", true);
        (self.up, self.started) = (20, Instant::now());
    }

    pub fn recover(&mut self) {
        (self.restart_reason, self.crashed) = ("Power On", false);
        (self.up, self.heap, self.signal) = (172_800, 24, -63);
    }

    fn release(&self) -> Release {
        let numbers: Vec<u32> = self
            .version
            .split(|c: char| !c.is_ascii_digit())
            .map_while(|n| n.parse().ok())
            .collect();
        match numbers[..] {
            [a, b, c, ..] => (a, b, c),
            _ => (0, 0, 0),
        }
    }

    fn level(&self, n: u8) -> bool {
        let on = self.levels.get(&n).copied().unwrap_or(false);
        let turn = (self.started.elapsed().as_secs() / 5).is_multiple_of(2);
        match n {
            RELAY | SWITCH if self.moving => turn,
            _ => on,
        }
    }

    /// All parts of an answer end up in one object.
    fn status(&self, wanted: &str) -> Value {
        let wanted: u8 = wanted.trim().parse().unwrap_or(0);
        let up = self.up + self.started.elapsed().as_secs();
        let parts = [
            (
                99,
                "Status",
                json!({
                    "Module": 1, "DeviceName": self.name, "FriendlyName": [self.name],
                    "Topic": "drenaj", "ButtonTopic": "0", "Power": "1", "PowerOnState": 3,
                }),
            ),
            (
                1,
                "StatusPRM",
                json!({
                    "Baudrate": 115_200, "SerialConfig": "8N1", "GroupTopic": "tasmotas",
                    "RestartReason": self.restart_reason, "Uptime": "2T00:00:00", "BootCount": 9,
                }),
            ),
            (
                2,
                "StatusFWR",
                json!({
                    "Version": self.version, "BuildDateTime": "2026-11-20T09:15:00", "Boot": 31,
                    "Core": "2_7_8", "SDK": "2.2.2-dev(38a443e)", "CpuFrequency": 80,
                    "Hardware": self.hardware, "CR": "372/699",
                }),
            ),
            (
                3,
                "StatusLOG",
                json!({"SSId": ["Fabrika-IoT", ""], "TelePeriod": 300}),
            ),
            (
                5,
                "StatusNET",
                json!({
                    "Hostname": "drenaj-1382", "IPAddress": self.ip, "Gateway": "10.0.4.1",
                    "Mac": self.mac, "Webserver": 2, "HTTP_API": 1,
                }),
            ),
            (
                11,
                "StatusSTS",
                json!({
                    "Time": "2026-12-29T10:00:00", "Uptime": "2T00:00:00", "UptimeSec": up,
                    "Heap": self.heap, "SleepMode": "Dynamic", "LoadAvg": 19, "MqttCount": 0,
                    "POWER": if self.level(RELAY) { "ON" } else { "OFF" },
                    "Wifi": {
                        "AP": 1, "SSId": "Fabrika-IoT", "Channel": 6, "Mode": "11n",
                        "RSSI": (2 * (self.signal + 100)).clamp(0, 100), "Signal": self.signal,
                        "LinkCount": 1, "Downtime": "0T00:00:03",
                    },
                }),
            ),
            (
                12,
                "StatusSTK",
                json!({
                    "Exception": 28, "Reason": self.restart_reason, "EPC": ["40212a1c", "00000000"],
                }),
            ),
        ];
        let shown = parts
            .into_iter()
            .filter(|(n, ..)| wanted == 0 || wanted == *n)
            .filter(|(n, ..)| *n != 12 || self.crashed);
        Value::Object(shown.map(|(_, name, v)| (name.to_owned(), v)).collect())
    }

    fn functions(&self, with_fixed: bool) -> Value {
        let pins = self.pins.iter().filter(|(_, p)| with_fixed || !p.fixed);
        let list: Map<String, Value> = pins
            .map(|(n, p)| {
                let mut one = Map::new();
                match self.release() >= (14, 6, 0) {
                    true => one.insert(p.name.into(), p.code.into()),
                    false => one.insert(p.code.to_string(), p.name.into()),
                };
                (format!("GPIO{n}"), Value::Object(one))
            })
            .collect();
        match list.is_empty() {
            true => json!({"GPIO": "Not supported"}),
            false => Value::Object(list),
        }
    }

    fn obey(&mut self, command: &str) -> Value {
        let (word, rest) = command.split_once(' ').unwrap_or((command, ""));
        let unknown = json!({"Command": "Unknown"});
        match (word.to_ascii_uppercase().as_str(), rest.trim()) {
            ("STATUS", part) => self.status(part),
            ("GPIO", "") => self.functions(false),
            ("GPIO", "255") => {
                // These know a relay 32, whose number this is.
                let stores = !self.hardware.starts_with("ESP82")
                    && ((14, 4, 0)..(14, 6, 0)).contains(&self.release());
                if stores {
                    self.obeyed.push(command.into());
                    self.pins.insert(1, pin(255, "Relay32", false));
                }
                self.functions(true)
            }
            ("GPIOREAD", _) if self.release() < (13, 3, 0) => unknown,
            ("GPIOREAD", _) => {
                let used = self.pins.iter().filter(|(_, p)| p.code != function::NONE);
                let levels = used.map(|(n, _)| (format!("GPIO{n}"), u8::from(self.level(*n))));
                json!({"GPIORead": levels.collect::<BTreeMap<_, _>>()})
            }
            (word, _) => {
                self.obeyed.push(command.into());
                if word.starts_with("POWER") {
                    let on = !self.level(RELAY);
                    self.levels.insert(RELAY, on);
                    return json!({"POWER": if on { "ON" } else { "OFF" }});
                }
                unknown
            }
        }
    }

    /// `None` when the board says nothing at all.
    fn visit(&mut self, request: &Seen) -> Option<Vec<u8>> {
        const PAGE: &[u8] = b"<!DOCTYPE html><html><title>Tasmota</title></html>";
        if self.only_pages || request.path == "/" {
            return Some(answer(200, "", "text/html", PAGE));
        }
        if request.path != "/cm" {
            return Some(answer(404, "", "text/plain", b"File Not Found"));
        }
        let own = format!("http://{}/", self.ip);
        if !self.allows_commands && !request.header("referer").starts_with(&own) {
            return None;
        }
        let given = |key: &str| request.query.get(key).cloned().unwrap_or_default();
        if let Some(password) = &self.password {
            let account = ("admin".to_owned(), password.clone());
            let by_address = (given("user"), given("password")) == account;
            if !by_address && request.basic().as_ref() != Some(&account) {
                let need = json!({"WARNING": "Need user=<username>&password=<password>"});
                return Some(http::json(401, &need));
            }
        }
        let command = given("cmnd");
        if let Some(raw) = self.raw.get(&command) {
            return Some(raw.clone());
        }
        Some(http::json(200, &self.obey(&command)))
    }
}

pub struct TasmotaHttp {
    board: Mutex<Board>,
    seen: Mutex<Vec<Seen>>,
}

impl TasmotaHttp {
    pub fn new(board: Board) -> Self {
        Self {
            board: Mutex::new(board),
            seen: Mutex::default(),
        }
    }

    /// Reads or changes the board while it is running.
    pub fn with<R>(&self, f: impl FnOnce(&mut Board) -> R) -> R {
        f(&mut lock(&self.board))
    }

    /// Every request so far, in order.
    pub fn seen(&self) -> Vec<Seen> {
        lock(&self.seen).clone()
    }
}

impl Wire for TasmotaHttp {
    type Session = ();

    fn frame_len(buf: &[u8]) -> Option<usize> {
        http::frame_len(buf)
    }

    fn reply(&self, (): &mut (), frame: &[u8]) -> Vec<Vec<u8>> {
        let Some(request) = Seen::parse(frame) else {
            return vec![];
        };
        lock(&self.seen).push(request.clone());
        lock(&self.board).visit(&request).into_iter().collect()
    }
}
