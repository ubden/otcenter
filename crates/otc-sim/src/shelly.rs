//! Virtual Shelly devices: one of the first generation with its pages and one of a later
//! generation with JSON-RPC and digest sign-in.
//!
//! Written from shelly-api-docs.shelly.cloud, not from the driver. Like the real ones they
//! switch for everybody who asks in the right way; `obeyed` shows what they were told.

use std::{collections::BTreeMap, sync::Mutex, time::Instant};

use otc_core::sha256_hex;
use serde_json::{Value, json};

use crate::{
    Wire,
    http::{self, Seen, answer, lock},
};

#[derive(Debug, Clone)]
pub struct Script {
    pub id: u32,
    pub name: String,
    pub enable: bool,
    pub running: bool,
    pub code: String,
}

/// How a device misbehaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Trouble {
    #[default]
    None,
    /// Too many sign-ins: no answer to any of them for now.
    Busy,
    /// `enhanced_security`: sends everybody to HTTPS.
    OnlyHttps,
    /// Says there is more of a script, without end.
    EndlessScript,
    /// Offers a sign-in with MD5.
    OldDigest,
    /// Has forgotten every challenge by the time it is answered.
    Forgetful,
}

#[derive(Debug, Clone)]
pub struct Device {
    /// 1, or 2 and later.
    pub generation: u8,
    pub id: &'static str,
    pub model: &'static str,
    pub application: &'static str,
    pub mac: &'static str,
    pub firmware: String,
    pub name: &'static str,
    pub password: Option<String>,
    /// Only the first generation lets people choose it.
    pub user: String,
    pub output: bool,
    pub input: Option<bool>,
    pub power: f64,
    pub temperature: f64,
    /// Words of the documentation, such as `overtemp`.
    pub errors: Vec<String>,
    pub mqtt: bool,
    pub mqtt_connected: bool,
    pub mqtt_control: bool,
    pub signal: i32,
    pub update: Option<&'static str>,
    pub restart_required: bool,
    pub scripts: Vec<Script>,
    pub schedules: Value,
    /// Input, output and power change by themselves, for the demo plant.
    pub moving: bool,
    pub trouble: Trouble,
    /// Sent as they are instead of the real answer, by page or method.
    pub raw: BTreeMap<String, Vec<u8>>,
    /// Requests that changed the device.
    pub obeyed: Vec<String>,
    nonces: Vec<String>,
    counter: u32,
    started: Instant,
}

const CODE: &str = r#"// Fanı sıcaklığa göre çalıştırır.
let LIMIT = 35;
Shelly.addStatusHandler(function (e) {
  if (e.component !== "temperature:100") return;
  Shelly.call("Switch.Set", { id: 0, on: e.delta.tC > LIMIT });
});
"#;

impl Device {
    /// A fan behind a relay with power meter, second generation.
    pub fn fan_relay(password: Option<&str>) -> Self {
        Self {
            generation: 2,
            id: "shellyplus1pm-441793a1b2c4",
            model: "SNSW-001P16EU",
            application: "Plus1PM",
            mac: "441793A1B2C4",
            firmware: "1.7.5".into(),
            name: "Pano fanı",
            password: password.map(Into::into),
            user: "admin".into(),
            output: true,
            input: Some(false),
            power: 41.7,
            temperature: 48.3,
            errors: Vec::new(),
            mqtt: false,
            mqtt_connected: true,
            mqtt_control: true,
            signal: -57,
            update: None,
            restart_required: false,
            scripts: vec![Script {
                id: 1,
                name: "fan".into(),
                enable: true,
                running: true,
                code: CODE.into(),
            }],
            schedules: json!([{"id": 1, "enable": true, "timespec": "0 0 6 * * MON-FRI",
                "calls": [{"method": "Switch.Set", "params": {"id": 0, "on": true}}]}]),
            moving: false,
            trouble: Trouble::None,
            raw: BTreeMap::new(),
            obeyed: Vec::new(),
            nonces: Vec::new(),
            counter: 0,
            started: Instant::now(),
        }
    }

    /// A lamp behind a relay of the first generation.
    pub fn old_lamp(password: Option<&str>) -> Self {
        Self {
            generation: 1,
            id: "shelly1pm-5ECF7F1632E8",
            model: "SHSW-PM",
            application: "",
            mac: "5ECF7F1632E8",
            firmware: "20230913-114010/v1.14.0-gcb84623".into(),
            name: "Depo lambası",
            scripts: Vec::new(),
            schedules: json!([]),
            ..Self::fan_relay(password)
        }
    }

    /// The device gets too hot and switches off.
    pub fn overheat(&mut self) {
        (self.output, self.temperature) = (false, 97.5);
        self.errors = vec!["overtemp".into()];
    }

    pub fn recover(&mut self) {
        (self.output, self.temperature) = (true, 48.3);
        self.errors.clear();
    }

    fn turn(&self) -> bool {
        (self.started.elapsed().as_secs() / 7).is_multiple_of(2)
    }

    fn is_on(&self) -> bool {
        if self.moving && self.errors.is_empty() {
            return self.turn();
        }
        self.output
    }

    fn input(&self) -> Option<bool> {
        if self.moving {
            Some(self.turn())
        } else {
            self.input
        }
    }

    fn watts(&self) -> f64 {
        if self.is_on() { self.power } else { 0.0 }
    }

    fn uptime(&self) -> u64 {
        7200 + self.started.elapsed().as_secs()
    }

    fn greeting(&self) -> Value {
        match self.generation {
            1 => json!({
                "type": self.model, "mac": self.mac, "auth": self.password.is_some(),
                "fw": self.firmware, "longid": 1, "discoverable": false,
            }),
            generation => json!({
                "name": self.name, "id": self.id, "mac": self.mac, "slot": 0,
                "model": self.model, "gen": generation,
                "fw_id": format!("20260915-081210/{}-g1b2c3d4", self.firmware),
                "ver": self.firmware, "app": self.application,
                "auth_en": self.password.is_some(),
                "auth_domain": self.password.as_ref().map(|_| self.id),
            }),
        }
    }

    fn old_settings(&self) -> Value {
        json!({
            "device": {"type": self.model, "mac": self.mac, "hostname": self.id},
            "wifi_ap": {"enabled": false, "ssid": self.id, "key": "ap-geheim"},
            "wifi_sta": {"enabled": true, "ssid": "Fabrika-IoT", "ipv4_method": "dhcp",
                "ip": null},
            "mqtt": {"enable": self.mqtt, "server": "10.0.1.5:1883", "user": "lamba",
                "id": self.id, "max_qos": 0},
            "login": {"enabled": self.password.is_some(), "unprotected": false,
                "username": self.user},
            "pin_code": "481216", "name": self.name, "fw": self.firmware,
            "cloud": {"enabled": false, "connected": false},
            "time": "16:40", "unixtime": 1_798_000_000 + self.uptime(),
            "relays": [{"name": "Lamba", "ison": self.is_on(), "has_timer": false,
                "default_state": "off", "btn_type": "toggle", "auto_off": 0.0, "power": 0.0}],
            "max_power": 3500,
        })
    }

    fn old_status(&self) -> Value {
        let hot = self.errors.iter().any(|e| e == "overtemp");
        let input = self.input().map(u8::from);
        json!({
            "wifi_sta": {"connected": true, "ssid": "Fabrika-IoT", "ip": "10.0.4.33",
                "rssi": self.signal},
            "cloud": {"enabled": false, "connected": false},
            "mqtt": {"connected": self.mqtt && self.mqtt_connected},
            "time": "16:40", "unixtime": 1_798_000_000 + self.uptime(), "serial": 1,
            "has_update": self.update.is_some(), "mac": self.mac,
            "relays": [{"ison": self.is_on(), "has_timer": false,
                "overpower": self.errors.iter().any(|e| e == "overpower"), "source": "input"}],
            "meters": [{"power": self.watts(), "is_valid": true, "total": 4}],
            "inputs": [{"input": input, "event": "", "event_cnt": 0}],
            "ext_sensors": {}, "ext_temperature": {}, "ext_humidity": {},
            "temperature": self.temperature, "overtemperature": hot,
            "tmp": {"tC": self.temperature, "tF": 119.0, "is_valid": true},
            "update": {"status": "idle", "has_update": self.update.is_some(),
                "new_version": self.update.unwrap_or(&self.firmware),
                "old_version": self.firmware},
            "ram_total": 50_648, "ram_free": 38_376, "fs_size": 233_681, "fs_free": 145_580,
            "uptime": self.uptime(),
        })
    }

    fn status(&self) -> Value {
        let mut switch = json!({
            "id": 0, "source": "init", "output": self.is_on(), "apower": self.watts(),
            "voltage": 231.4, "freq": 50.0, "current": 0.19, "pf": 0.94,
            "aenergy": {"total": 1250.4, "by_minute": [0.0, 0.0, 0.0], "minute_ts": 1_798_000_000},
            "temperature": {"tC": self.temperature, "tF": 119.0},
        });
        if !self.errors.is_empty() {
            switch["errors"] = json!(self.errors);
        }
        let updates = match self.update {
            Some(version) => json!({"stable": {"version": version}}),
            None => json!({}),
        };
        let mut status = json!({
            "ble": {}, "cloud": {"connected": false},
            "input:0": {"id": 0, "state": self.input()},
            "mqtt": {"connected": self.mqtt && self.mqtt_connected},
            "switch:0": switch,
            "temperature:100": {"id": 100, "tC": 31.6, "tF": 88.9},
            "sys": {"mac": self.mac, "restart_required": self.restart_required,
                "time": "16:40", "unixtime": 1_798_000_000 + self.uptime(),
                "uptime": self.uptime(), "ram_size": 260_000, "ram_free": 141_312,
                "fs_size": 393_216, "fs_free": 110_592, "cfg_rev": 14, "kvs_rev": 0,
                "schedule_rev": 1, "webhook_rev": 0, "available_updates": updates},
            "wifi": {"sta_ip": "10.0.4.34", "status": "got ip", "ssid": "Fabrika-IoT",
                "rssi": self.signal},
            "ws": {"connected": false},
        });
        for script in &self.scripts {
            status[format!("script:{}", script.id)] =
                json!({"id": script.id, "running": script.running, "mem_used": 1200});
        }
        status
    }

    fn config(&self) -> Value {
        json!({
            "ble": {"enable": false}, "cloud": {"enable": false, "server": null},
            "input:0": {"id": 0, "name": null, "type": "switch", "enable": true,
                "invert": false},
            "mqtt": {"enable": self.mqtt, "server": "10.0.1.5:1883", "client_id": self.id,
                "user": "fan", "topic_prefix": self.id, "rpc_ntf": true, "status_ntf": false,
                "ssl_ca": null, "enable_rpc": self.mqtt_control,
                "enable_control": self.mqtt_control},
            "switch:0": {"id": 0, "name": "Fan", "in_mode": "follow",
                "initial_state": "match_input", "power_limit": 2800, "current_limit": 10.0},
            "temperature:100": {"id": 100, "name": "Pano içi", "report_thr_C": 5.0,
                "offset_C": 0.0},
            "sys": {"device": {"name": self.name, "mac": self.mac, "eco_mode": false},
                "location": {"tz": "Europe/Istanbul", "lat": null, "lon": null},
                "cfg_rev": 14},
            "wifi": {"ap": {"ssid": self.id, "is_open": true, "enable": false},
                "sta": {"ssid": "Fabrika-IoT", "is_open": false, "enable": true}},
        })
    }

    /// Result of a method, or code and words of an error.
    fn call(&mut self, method: &str, params: &Value) -> Result<Vec<u8>, (i32, String)> {
        let done = |v: Value| Ok(v.to_string().into_bytes());
        match method {
            "Shelly.GetDeviceInfo" => done(self.greeting()),
            "Shelly.GetStatus" => done(self.status()),
            "Shelly.GetConfig" => done(self.config()),
            "Schedule.List" => done(json!({"jobs": self.schedules, "rev": 1})),
            "Script.List" => {
                let all = self.scripts.iter();
                let all = all.map(|s| {
                    json!({"id": s.id, "name": s.name, "enable": s.enable, "running": s.running})
                });
                done(json!({"scripts": all.collect::<Vec<_>>()}))
            }
            "Script.GetCode" => {
                let id = params["id"].as_u64().unwrap_or(0);
                let found = self.scripts.iter().find(|s| u64::from(s.id) == id);
                let Some(script) = found else {
                    let words = format!("Argument 'id', value {id} not found!");
                    return Err((-105, words));
                };
                let code = script.code.as_bytes();
                let from = params["offset"].as_u64().unwrap_or(0) as usize;
                let from = from.min(code.len());
                let len = params["len"].as_u64().unwrap_or(u64::MAX);
                let len = usize::try_from(len).unwrap_or(usize::MAX);
                let to = from.saturating_add(len).min(code.len());
                let left = match self.trouble {
                    Trouble::EndlessScript => 1000,
                    _ => code.len() - to,
                };
                let piece: &[u8] = match (&code[from..to], self.trouble) {
                    ([], Trouble::EndlessScript) => b"again ",
                    (piece, _) => piece,
                };
                let mut out = b"{\"data\":\"".to_vec();
                escape(piece, &mut out);
                out.extend(format!("\",\"left\":{left}}}").bytes());
                Ok(out)
            }
            _ => {
                self.obeyed.push(method.into());
                done(json!({"was_on": self.output}))
            }
        }
    }

    fn rpc(&mut self, request: &Seen) -> Vec<u8> {
        let Ok(frame) = serde_json::from_slice::<Value>(&request.body) else {
            return http::json(500, &json!({"code": -103, "message": "Invalid frame"}));
        };
        let method = frame["method"].as_str().unwrap_or_default().to_owned();
        if let Some(raw) = self.raw.get(&method) {
            return raw.clone();
        }
        let head = format!("{{\"id\":{},\"src\":\"{}\",", frame["id"], self.id);
        let body = match self.call(&method, &frame["params"]) {
            Ok(result) => [head.as_bytes(), b"\"result\":", &result, b"}"].concat(),
            Err((code, message)) => {
                let error = json!({"code": code, "message": message});
                format!("{head}\"error\":{error}}}").into_bytes()
            }
        };
        answer(200, "", "application/json", &body)
    }

    /// Whether the header proves that somebody knows the password.
    fn knows(&mut self, request: &Seen, password: &str) -> bool {
        let header = request.header("authorization");
        let Some(fields) = header.strip_prefix("Digest ") else {
            return false;
        };
        let of = |key: &str| {
            let mut all = fields.split(',').filter_map(|f| f.trim().split_once('='));
            let found = all.find(|(k, _)| *k == key);
            found.map_or("", |(_, v)| v.trim_matches('"')).to_owned()
        };
        let nonce = of("nonce");
        // This firmware takes each one only once.
        let known = self.nonces.iter().position(|n| *n == nonce);
        let fresh = known.map(|i| self.nonces.remove(i)).is_some();
        let who = sha256_hex(format!("admin:{}:{password}", self.id).as_bytes());
        let what = sha256_hex(format!("{}:{}", request.method, request.path).as_bytes());
        let all = [&who, &nonce, &of("nc"), &of("cnonce"), "auth", &what].map(String::from);
        fresh
            && of("username") == "admin"
            && of("realm") == self.id
            && of("uri") == request.path
            && of("response") == sha256_hex(all.join(":").as_bytes())
    }

    fn challenge(&mut self) -> Vec<u8> {
        self.counter += 1;
        let nonce = format!("{:08x}", 0x65f1_a2b3u32.wrapping_add(self.counter * 7919));
        let algorithm = match self.trouble {
            Trouble::OldDigest => "MD5",
            _ => "SHA-256",
        };
        let header = format!(
            "WWW-Authenticate: Digest qop=\"auth\", realm=\"{}\", nonce=\"{nonce}\", \
             algorithm={algorithm}{}",
            self.id,
            if self.trouble == Trouble::Forgetful {
                ", stale=true"
            } else {
                ""
            }
        );
        self.nonces.push(nonce);
        answer(401, &header, "text/plain", b"")
    }

    fn visit(&mut self, request: &Seen) -> Vec<u8> {
        let page = request.path.as_str();
        if self.trouble == Trouble::OnlyHttps {
            return answer(302, "Location: https://10.0.4.34/", "text/plain", b"");
        }
        if let Some(raw) = self.raw.get(page) {
            return raw.clone();
        }
        if page == "/shelly" {
            return http::json(200, &self.greeting());
        }
        let password = self.password.clone();
        if self.generation > 1 {
            if page != "/rpc" {
                return answer(404, "", "text/plain", b"Not Found");
            }
            if let Some(password) = password {
                if self.trouble == Trouble::Busy {
                    return answer(429, "", "text/plain", b"");
                }
                if !self.knows(request, &password) || self.trouble == Trouble::Forgetful {
                    return self.challenge();
                }
            }
            return self.rpc(request);
        }
        let account = password.map(|p| (self.user.clone(), p));
        if account.is_some() && request.basic() != account {
            let header = "WWW-Authenticate: Basic realm=\"shelly\"";
            return answer(401, header, "text/plain", b"401 Unauthorized");
        }
        // Whatever stands behind the address is an order.
        if !request.query.is_empty() || page == "/reboot" {
            self.obeyed.push(page.into());
        }
        match page {
            "/settings" => http::json(200, &self.old_settings()),
            "/status" => http::json(200, &self.old_status()),
            "/reboot" | "/relay/0" => http::json(200, &json!({"ison": self.output})),
            _ => answer(404, "", "text/plain", b"Not Found"),
        }
    }
}

/// The device cuts by bytes, so half a letter can stand here. It goes out as it is.
fn escape(piece: &[u8], out: &mut Vec<u8>) {
    for b in piece {
        match b {
            b'"' | b'\\' => out.extend([b'\\', *b]),
            b'\n' => out.extend(b"\\n"),
            b'\r' => out.extend(b"\\r"),
            b'\t' => out.extend(b"\\t"),
            0..0x20 => out.extend(format!("\\u{b:04x}").bytes()),
            _ => out.push(*b),
        }
    }
}

pub struct Shelly {
    device: Mutex<Device>,
    seen: Mutex<Vec<Seen>>,
}

impl Shelly {
    pub fn new(device: Device) -> Self {
        Self {
            device: Mutex::new(device),
            seen: Mutex::default(),
        }
    }

    /// Reads or changes the device while it is running.
    pub fn with<R>(&self, f: impl FnOnce(&mut Device) -> R) -> R {
        f(&mut lock(&self.device))
    }

    /// Every request so far, in order.
    pub fn seen(&self) -> Vec<Seen> {
        lock(&self.seen).clone()
    }
}

impl Wire for Shelly {
    type Session = ();

    fn frame_len(buf: &[u8]) -> Option<usize> {
        http::frame_len(buf)
    }

    fn reply(&self, (): &mut (), frame: &[u8]) -> Vec<Vec<u8>> {
        let Some(request) = Seen::parse(frame) else {
            return vec![];
        };
        lock(&self.seen).push(request.clone());
        vec![lock(&self.device).visit(&request)]
    }
}
