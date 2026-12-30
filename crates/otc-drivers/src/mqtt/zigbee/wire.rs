//! What an installation of Zigbee2MQTT writes about itself, after
//! `docs/protokol/zigbee2mqtt.md`. The messages are long, so each one is reduced to what is
//! needed when it arrives. Secrets are dropped at the same moment.

use std::{collections::HashMap, time::Duration};

use serde_json::{Map, Value};

use super::super::text::clean;

/// Larger messages about the installation are taken as unreadable. The schema of the
/// settings alone has 50 KB.
const MAX_MESSAGE: usize = 1 << 20;
const MINUTE: f64 = 60.0;
/// What Zigbee2MQTT uses when the setting is absent.
const HEALTH_INTERVAL: f64 = 10.0;
/// First release that reports about itself at regular intervals.
const HEALTH_SINCE: Release = (2, 5, 0);

const HIDDEN: &str = "gizli";
/// Parts of a name that mark its value as secret. `pass` alone would hide `passlist`, the
/// devices that may join.
const SECRET_WORDS: [&str; 9] = [
    "key",
    "passw",
    "passphrase",
    "pwd",
    "token",
    "secret",
    "pin",
    "auth",
    "credential",
];

pub type Release = (u32, u32, u32);

/// `online` or `offline`, plain as 1.x writes it or as `{"state": …}`. Anything else is
/// unreadable, which is not the same as offline.
pub fn reach(payload: &[u8]) -> Option<bool> {
    if payload.len() > 256 {
        return None;
    }
    let text = std::str::from_utf8(payload).ok()?.trim();
    let state = match serde_json::from_str::<Value>(text) {
        Ok(value) => value.get("state")?.as_str()?.to_owned(),
        Err(_) => text.to_owned(),
    };
    match &*state {
        "online" => Some(true),
        "offline" => Some(false),
        _ => None,
    }
}

/// `0x` and 16 hexadecimal digits, in lower case.
pub fn ieee(text: &str) -> Option<String> {
    let digits = text.trim().strip_prefix("0x")?;
    let valid = digits.len() == 16 && digits.bytes().all(|b| b.is_ascii_hexdigit());
    valid.then(|| format!("0x{}", digits.to_ascii_lowercase()))
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Info {
    pub version: String,
    pub coordinator: Coordinator,
    pub channel: Option<u64>,
    pub pan: Option<u64>,
    /// New devices may join.
    pub pairing: bool,
    /// Settings were changed that apply only after a restart.
    pub restart: bool,
    /// All settings, with the secrets hidden.
    pub settings: Map<String, Value>,
}

/// The Zigbee stick.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Coordinator {
    pub ieee: Option<String>,
    pub kind: String,
    pub revision: Option<String>,
}

impl Coordinator {
    /// Kinds that can write their network into a fresh stick, as the documentation says.
    pub fn is_restorable(&self) -> bool {
        self.kind.starts_with("zStack") || self.kind.starts_with("EmberZNet")
    }
}

impl Info {
    pub fn of(payload: &[u8]) -> Option<Self> {
        let all = object(payload)?;
        let flag = |name: &str| all.get(name).and_then(Value::as_bool).unwrap_or(false);
        let coordinator = all.get("coordinator")?.as_object()?;
        let network = |name: &str| all.get("network")?.get(name)?.as_u64();
        let mut settings = match all.get("config") {
            Some(Value::Object(settings)) => settings.clone(),
            _ => Map::new(),
        };
        if let Some(Value::Object(mqtt)) = settings.get_mut("mqtt") {
            mqtt.remove("user");
        }
        settings.iter_mut().for_each(|(k, v)| hide(k, v));
        Some(Self {
            version: some(all.get("version")?.as_str()?, 40)?,
            coordinator: Coordinator {
                ieee: coordinator
                    .get("ieee_address")
                    .and_then(Value::as_str)
                    .and_then(ieee),
                kind: coordinator
                    .get("type")
                    .and_then(Value::as_str)
                    .map(|t| clean(t, 40))
                    .unwrap_or_default(),
                revision: match coordinator.get("meta").and_then(|m| m.get("revision")) {
                    Some(Value::String(text)) => some(text, 40),
                    Some(Value::Number(n)) => Some(n.to_string()),
                    _ => None,
                },
            },
            channel: network("channel"),
            pan: network("pan_id"),
            pairing: flag("permit_join"),
            restart: flag("restart_required"),
            settings,
        })
    }

    fn setting(&self, path: &[&str]) -> Option<&Value> {
        let (first, rest) = path.split_first()?;
        rest.iter()
            .try_fold(self.settings.get(*first)?, |value, name| value.get(name))
    }

    pub fn release(&self) -> Release {
        let mut parts = self.version.split('.').map(|part| {
            let digits = part.split(|c: char| !c.is_ascii_digit()).next();
            digits.and_then(|d| d.parse().ok()).unwrap_or(0)
        });
        let mut next = || parts.next().unwrap_or(0);
        (next(), next(), next())
    }

    /// The longest silence of a running installation, or `None` for an old one, which may
    /// say nothing for days.
    pub fn longest_silence(&self) -> Option<Duration> {
        if self.release() < HEALTH_SINCE {
            return None;
        }
        let minutes = self.setting(&["health", "interval"]);
        let minutes = minutes.and_then(Value::as_f64).unwrap_or(HEALTH_INTERVAL);
        let minutes = minutes.clamp(1.0, 24.0 * 60.0);
        Some(Duration::from_secs_f64((minutes * 2.0 + 1.0) * MINUTE))
    }

    /// The message counters start again with every report.
    pub fn resets_counters(&self) -> bool {
        self.setting(&["health", "reset_on_check"]) == Some(&Value::Bool(true))
    }

    /// Whether Zigbee2MQTT decides if this device can be reached. Off unless somebody
    /// turned it on; an old message about it may still lie at the broker.
    pub fn watches(&self, ieee: &str) -> bool {
        // The nearest one that is set counts. 1.x has no `enabled`: there the general
        // setting is on as soon as it holds anything.
        let set = |path: &[&str]| match self.setting(path)? {
            Value::Bool(on) => Some(*on),
            Value::Object(all) => Some(all.get("enabled") != Some(&Value::Bool(false))),
            _ => None,
        };
        set(&["devices", ieee, "availability"])
            .or_else(|| set(&["device_options", "availability"]))
            .or_else(|| set(&["availability"]))
            .unwrap_or(false)
    }

    /// Every value has a topic of its own instead of one message per device.
    pub fn splits_values(&self) -> bool {
        self.setting(&["advanced", "output"]) == Some(&"attribute".into())
    }
}

/// The regular report `bridge/health`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pulse {
    /// Seconds since Zigbee2MQTT started.
    pub uptime: Option<f64>,
    pub memory_mb: Option<f64>,
    /// Messages that wait for the MQTT broker.
    pub queued: Option<u64>,
    /// Counts what each device has sent.
    pub messages: HashMap<String, u64>,
}

impl Pulse {
    pub fn of(payload: &[u8]) -> Option<Self> {
        let all = object(payload)?;
        let process = all.get("process")?.as_object()?;
        let positive = |name: &str| {
            let n = process.get(name)?.as_f64()?;
            (n.is_finite() && n >= 0.0).then_some(n)
        };
        let devices = all.get("devices").and_then(Value::as_object);
        let messages = devices.into_iter().flatten().filter_map(|(address, d)| {
            let count = d.get("messages")?.as_u64()?;
            Some((ieee(address)?, count))
        });
        Some(Self {
            uptime: positive("uptime_sec"),
            memory_mb: positive("memory_used_mb"),
            queued: all
                .get("mqtt")
                .and_then(|m| m.get("queued"))
                .and_then(Value::as_u64),
            messages: messages.collect(),
        })
    }
}

fn object(payload: &[u8]) -> Option<Map<String, Value>> {
    let fits = payload.len() <= MAX_MESSAGE;
    fits.then(|| serde_json::from_slice(payload).ok())?
}

pub fn some(text: &str, max: usize) -> Option<String> {
    Some(clean(text, max)).filter(|t| !t.is_empty())
}

/// Keeps the name of a secret setting, so that a change shows where it was made.
fn hide(name: &str, value: &mut Value) {
    let name = name.to_lowercase();
    if name.ends_with("pass") || SECRET_WORDS.iter().any(|w| name.contains(w)) {
        *value = HIDDEN.into();
        return;
    }
    match value {
        Value::String(text) => {
            if let Some(shown) = without_secrets(text) {
                *text = shown;
            }
        }
        Value::Array(all) => all.iter_mut().for_each(|v| hide("", v)),
        Value::Object(all) => all.iter_mut().for_each(|(k, v)| hide(k, v)),
        _ => {}
    }
}

/// `mqtt://user:password@host/path?token=…` without the parts that sign in. Everything up
/// to the last `@` goes, because a password may contain one.
fn without_secrets(text: &str) -> Option<String> {
    let (scheme, rest) = text.split_once("://")?;
    let host = rest.rsplit_once('@').map_or(rest, |(_, host)| host);
    Some(match host.split_once('?') {
        Some((host, _)) => format!("{scheme}://{host}?{HIDDEN}"),
        None => format!("{scheme}://{host}"),
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn info(config: Value) -> Info {
        let text = json!({ "version": "2.14.4", "coordinator": {}, "config": config });
        Info::of(text.to_string().as_bytes()).unwrap()
    }

    #[test]
    fn both_ways_to_write_a_state() {
        for (text, wanted) in [
            ("online", Some(true)),
            ("offline\n", Some(false)),
            (r#"{"state":"online"}"#, Some(true)),
            (r#"{"state":"offline"}"#, Some(false)),
            (r#"{"state":"ON"}"#, None),
            (r#"{"state":1}"#, None),
            (r#""online""#, None),
            ("Offline", None),
            ("", None),
        ] {
            assert_eq!(reach(text.as_bytes()), wanted, "{text}");
        }
    }

    #[test]
    fn an_installation_needs_a_version_and_a_coordinator() {
        for text in [
            "",
            "[]",
            r#"{"version":"2.14.4"}"#,
            r#"{"version":2,"coordinator":{}}"#,
            r#"{"version":"\u0000 ","coordinator":{}}"#,
            r#"{"version":"2.14.4","coordinator":"zStack"}"#,
        ] {
            assert_eq!(Info::of(text.as_bytes()), None, "{text}");
        }
        let numbers = r#"{"version":"1.42.0-dev","network":{"channel":"x","pan_id":-1},
            "coordinator":{"ieee_address":"0x12","type":5,"meta":{"revision":20210319}}}"#;
        let info = Info::of(numbers.as_bytes()).unwrap();
        assert_eq!(info.release(), (1, 42, 0));
        assert_eq!(info.coordinator.revision.as_deref(), Some("20210319"));
        assert_eq!(
            (info.coordinator.ieee, info.channel, info.pan),
            (None, None, None)
        );
    }

    #[test]
    fn availability_of_a_device_goes_before_the_general_one() {
        let on = json!({ "availability": { "enabled": true }, "devices": {
            "0x1": { "availability": false }, "0x2": { "availability": { "timeout": 5 } } } });
        let on = info(on);
        assert_eq!(
            ["0x1", "0x2", "0x3"].map(|d| on.watches(d)),
            [false, true, true]
        );
        let off = json!({ "devices": { "0x1": { "availability": true } } });
        let off = info(off);
        assert_eq!(["0x1", "0x2"].map(|d| off.watches(d)), [true, false]);
        assert!(info(json!({ "availability": true })).watches("0x1"));
        // 1.x without `enabled`.
        assert!(info(json!({ "availability": { "active": { "timeout": 10 } } })).watches("0x1"));
        // What is set for all devices goes before the general one as well.
        let all = info(json!({ "availability": { "enabled": true },
            "device_options": { "availability": false },
            "devices": { "0x1": { "availability": true } } }));
        assert_eq!(["0x1", "0x2"].map(|d| all.watches(d)), [true, false]);
    }

    #[test]
    fn the_longest_silence_follows_the_interval() {
        let minutes = |config| info(config).longest_silence().unwrap().as_secs() / 60;
        assert_eq!(minutes(json!({})), 21);
        assert_eq!(minutes(json!({ "health": { "interval": 0 } })), 3);
        assert_eq!(minutes(json!({ "health": { "interval": "x" } })), 21);
        let mut old = info(json!({}));
        old.version = "2.4.0".into();
        assert_eq!(old.longest_silence(), None);
    }

    #[test]
    fn secrets_are_hidden_when_they_arrive() {
        let info = info(json!({
            "mqtt": { "user": "MARK1", "server": "mqtt://a:MARK2@x@host:1883", "key": "/MARK3" },
            "advanced": { "network_key": [1, 2, 3], "channel": 11 },
            "eklenti": { "Api_Token": { "deep": "MARK4" }, "list": ["http://MARK5@h", 1],
                "wifi_pwd": "MARK6", "db_pass": "MARK7", "url": "https://h/ota?t=MARK8" },
            "passlist": ["0x00158d0001020304"],
        }));
        let text = Value::Object(info.settings).to_string();
        assert!(
            !text.contains("MARK") && !text.contains("[1,2,3]"),
            "{text}"
        );
        assert!(text.contains(r#""server":"mqtt://host:1883""#));
        assert!(
            text.contains(r#""passlist":["0x00158d0001020304"]"#),
            "{text}"
        );
        assert!(text.contains(r#""url":"https://h/ota?gizli""#), "{text}");
        assert!(text.contains(r#""network_key":"gizli""#) && text.contains(r#""channel":11"#));
    }

    #[test]
    fn a_report_needs_the_process_and_forgives_the_rest() {
        assert_eq!(Pulse::of(b"{}"), None);
        let text = r#"{"process":{"uptime_sec":-5,"memory_used_mb":148.2},"mqtt":{"queued":"x"},
            "devices":{"0x00158D0001020304":{"messages":96},"0x2":{"messages":1},"a":5}}"#;
        let pulse = Pulse::of(text.as_bytes()).unwrap();
        assert_eq!((pulse.uptime, pulse.queued), (None, None));
        assert_eq!(pulse.messages.len(), 1);
        assert_eq!(pulse.messages["0x00158d0001020304"], 96);
    }
}
