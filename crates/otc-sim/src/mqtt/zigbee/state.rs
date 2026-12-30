//! What an installation of Zigbee2MQTT is, and what it writes about itself.

use std::time::Duration;

use serde_json::{Map, Value, json};

use super::{ZigbeeBackup, ZigbeeMember};

/// Texts that stand where a real installation has a secret. None of them may be seen in
/// anything that is shown or written down in readable form.
pub const ZIGBEE_SECRETS: [&str; 10] = [
    "GIZLI-ag-anahtari",
    "GIZLI-mqtt-adi",
    "GIZLI-mqtt-parolasi",
    "GIZLI-arayuz-anahtari",
    "GIZLI-eklenti-parolasi",
    "GIZLI-tclk",
    "GIZLI-baglanti-anahtari",
    "GIZLI-gp-anahtari",
    "GIZLI-kilit-pini",
    "GIZLI-dosyasi",
];

#[derive(Debug, Clone)]
pub struct ZigbeeState {
    pub version: String,
    /// `0x` and 16 hexadecimal digits.
    pub stick: String,
    /// `zStack3x0`, `EmberZNet`, `ConBee2/RaspBee2` …
    pub stick_kind: &'static str,
    pub devices: Vec<ZigbeeMember>,
    /// The settings as `bridge/info` shows them; the names of the devices are filled in.
    pub config: Value,
    pub pairing: bool,
    pub restart_required: bool,
    /// Writes `online` instead of `{"state":"online"}`, as 1.x does.
    pub plain: bool,
    /// Off for the setting `force_disable_retain`.
    pub retains: bool,
    /// Time between two reports about its health, or `None` for releases before 2.5.
    pub health_every: Option<Duration>,
    pub uptime: u64,
    pub queued: u64,
    pub backup: ZigbeeBackup,
    /// How long it works on a backup.
    pub backup_takes: Duration,
    /// The last archive that went out.
    pub sent: Option<Vec<u8>>,
    /// Changes values by itself, for the demo plant.
    pub moving: bool,
    /// Every request and command that arrived, with its content.
    pub obeyed: Vec<(String, String)>,
}

impl ZigbeeState {
    /// A small plant: eight devices, one of each kind. Their messages say when they spoke,
    /// which the real program adds only if somebody turned it on.
    pub fn plant() -> Self {
        let [_, user, password, _, extension, ..] = ZIGBEE_SECRETS;
        Self {
            version: "2.14.4".into(),
            stick: "0x00124b0012345678".into(),
            stick_kind: "zStack3x0",
            devices: vec![
                ZigbeeMember::contact("0x00158d0001020304", "kapı/pano 1"),
                ZigbeeMember::temperature("0x00124b0022aa0001", "Depo sıcaklığı"),
                ZigbeeMember::leak("0xa4c13800000000b1", "kompresör su"),
                ZigbeeMember::motion("0x0017880100000c01", "Koridor"),
                ZigbeeMember::plug("0xa4c13800000000d1", "pres prizi"),
                ZigbeeMember::relay("0x04cf8c0000000e01", "röle kutusu"),
                ZigbeeMember::router("0x00124b0022ff0001", "tekrarlayici"),
                ZigbeeMember::unsupported("0xa4c13800000000f1"),
            ],
            config: json!({
                "advanced": { "cache_state": true, "channel": 11, "last_seen": "ISO_8601",
                    "log_level": "info", "output": "json", "pan_id": 6754 },
                "availability": { "enabled": false },
                "devices": {},
                "frontend": { "enabled": true, "port": 8080 },
                "health": { "interval": 10, "reset_on_check": false },
                "homeassistant": { "enabled": false },
                "mqtt": { "base_topic": "zigbee2mqtt", "keepalive": 60, "user": user,
                    "server": format!("mqtt://{user}:{password}@localhost:1883") },
                "my_extension": { "url": "http://10.0.4.2", "password": extension },
                "serial": { "adapter": "zstack", "port": "/dev/ttyUSB0" },
            }),
            pairing: false,
            restart_required: false,
            plain: false,
            retains: true,
            health_every: Some(Duration::from_secs(600)),
            uptime: 86_412,
            queued: 0,
            backup: ZigbeeBackup::Whole,
            backup_takes: Duration::ZERO,
            sent: None,
            moving: false,
            obeyed: Vec::new(),
        }
    }

    pub fn with_availability(mut self) -> Self {
        self.config["availability"]["enabled"] = true.into();
        self
    }

    /// # Panics
    /// If there is no device with this name.
    pub fn member(&mut self, name: &str) -> &mut ZigbeeMember {
        let found = self.devices.iter_mut().find(|d| d.name == name);
        found.unwrap_or_else(|| panic!("no Zigbee device {name}"))
    }

    /// The device sends these values, such as `{"contact": false}`.
    pub fn hear(&mut self, name: &str, values: Value) {
        self.whisper(name);
        let member = self.member(name);
        member
            .values
            .extend(values.as_object().cloned().unwrap_or_default());
        member.reports += 1;
    }

    /// The device says something without values; no message appears at the broker.
    pub fn whisper(&mut self, name: &str) {
        let member = self.member(name);
        member.messages += 1;
        member.seen = Some(jiff::Timestamp::now());
    }

    pub fn rename(&mut self, from: &str, to: &str) {
        self.member(from).name = to.into();
    }

    pub fn remove(&mut self, name: &str) {
        self.devices.retain(|d| d.name != name);
    }

    /// Gives the devices something to do.
    pub(super) fn step(&mut self, turn: u64) {
        let wave = (turn as f64 / 9.0).sin();
        for i in 0..self.devices.len() {
            // One after the other, as if each spoke when it has something to say.
            if turn as usize % self.devices.len() != i || !self.devices[i].supported {
                continue;
            }
            let (name, old) = {
                let d = &self.devices[i];
                (d.name.clone(), d.values.clone())
            };
            let mut new = Map::new();
            for (property, value) in &old {
                let value = match (&**property, value) {
                    ("temperature", _) => json!(((21.5 + 2.0 * wave) * 10.0).round() / 10.0),
                    ("power", _) => json!((410.0 + 40.0 * wave).round()),
                    ("contact" | "occupancy", Value::Bool(on)) => json!(!on),
                    _ => continue,
                };
                new.insert(property.clone(), value);
            }
            self.hear(&name, Value::Object(new));
        }
    }

    pub(super) fn reach(&self, online: bool) -> Vec<u8> {
        let word = if online { "online" } else { "offline" };
        match self.plain {
            true => word.into(),
            false => json!({ "state": word }).to_string().into_bytes(),
        }
    }

    fn watches(&self, member: &ZigbeeMember) -> bool {
        let own = &self.config["devices"][&member.ieee]["availability"];
        let general = &self.config["availability"];
        let general = general.as_bool().or(general["enabled"].as_bool());
        !member.disabled && own.as_bool().or(general).unwrap_or(false)
    }

    fn info(&self, base: &str) -> Value {
        let mut config = self.config.clone();
        config["mqtt"]["base_topic"] = base.into();
        for d in &self.devices {
            config["devices"][&d.ieee]["friendly_name"] = d.name.as_str().into();
        }
        // The real schema is as long, and it comes with every message.
        let schema: Map<String, Value> = (0..400)
            .map(|i| {
                (
                    format!("setting_{i}"),
                    json!({ "type": "string", "description": "x".repeat(80) }),
                )
            })
            .collect();
        json!({
            "version": self.version, "commit": "11eb3b11",
            "zigbee_herdsman": { "version": "11.3.0" },
            "zigbee_herdsman_converters": { "version": "26.139.0" },
            "os": { "version": "Linux - 6.12", "node_version": "v24.1.0", "cpus": "ARM (x4)", "memory_mb": 3906 },
            "mqtt": { "version": 4, "server": config["mqtt"]["server"] },
            "coordinator": { "ieee_address": self.stick, "type": self.stick_kind,
                "meta": { "transportrev": 2, "product": 1, "majorrel": 2, "minorrel": 7,
                    "maintrel": 1, "revision": "20210319" } },
            "network": { "channel": 11, "pan_id": 6754, "extended_pan_id": self.stick },
            "log_level": "info", "permit_join": self.pairing, "restart_required": self.restart_required,
            "config": config, "config_schema": schema,
        })
    }

    fn list(&self) -> Value {
        let coordinator = json!({
            "ieee_address": self.stick, "type": "Coordinator", "network_address": 0,
            "friendly_name": "Coordinator", "supported": false, "disabled": false,
            "interview_state": "SUCCESSFUL", "definition": null,
        });
        let devices = self.devices.iter().map(ZigbeeMember::entry);
        [coordinator].into_iter().chain(devices).collect()
    }

    pub(super) fn health(&self) -> Value {
        let spoke = self.devices.iter().filter(|d| d.messages > 0);
        let devices = spoke.map(|d| {
            let counts = json!({ "messages": d.messages, "messages_per_sec": 0.0011,
                "leave_count": 0, "network_address_changes": 0 });
            (d.ieee.clone(), counts)
        });
        json!({
            "response_time": jiff::Timestamp::now().as_millisecond(),
            "os": { "load_average": [0.1, 0.2, 0.2], "memory_used_mb": 812.4, "memory_percent": 20.9 },
            "process": { "uptime_sec": self.uptime, "memory_used_mb": 148.2, "memory_percent": 3.8 },
            "mqtt": { "connected": true, "queued": self.queued, "received": 120, "published": 5230 },
            "devices": Value::Object(devices.collect()),
        })
    }

    pub(super) fn resets_counters(&self) -> bool {
        self.config["health"]["reset_on_check"] == true
    }

    fn values(&self, member: &ZigbeeMember) -> Vec<u8> {
        let mut all = member.values.clone();
        let seen =
            member
                .seen
                .and_then(|t| match self.config["advanced"]["last_seen"].as_str()? {
                    "ISO_8601" => Some(json!(t.to_string())),
                    "epoch" => Some(json!(t.as_millisecond())),
                    _ => None,
                });
        all.extend(seen.map(|t| ("last_seen".into(), t)));
        Value::Object(all).to_string().into_bytes()
    }

    /// All topics below the base topic with what stands there now.
    pub(super) fn topics(&self, base: &str) -> Vec<Written> {
        let one = |topic: &str, payload: Vec<u8>, qos, retain| Written {
            topic: topic.into(),
            payload,
            qos,
            retain,
            revision: 0,
            watches: None,
        };
        let mut all = vec![
            one("bridge/state", self.reach(true), 1, true),
            one("bridge/info", self.info(base).to_string().into(), 0, true),
            one("bridge/devices", self.list().to_string().into(), 0, true),
        ];
        for d in &self.devices {
            all.push(Written {
                revision: d.reports,
                ..one(&d.name, self.values(d), 0, d.retain)
            });
            if self.watches(d) {
                let topic = format!("{}/availability", d.name);
                all.push(Written {
                    watches: Some(d.ieee.clone()),
                    ..one(&topic, self.reach(d.online), 1, true)
                });
            }
        }
        all
    }
}

#[derive(Clone, PartialEq)]
pub(super) struct Written {
    /// Below the base topic.
    pub topic: String,
    pub payload: Vec<u8>,
    pub qos: u8,
    pub retain: bool,
    /// Goes up when a device says the same again.
    pub revision: u64,
    /// The device, if this tells whether it can be reached.
    pub watches: Option<String>,
}
