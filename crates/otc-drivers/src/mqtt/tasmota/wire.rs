//! Answers of Tasmota, as read in the sources of versions 13.3 to 16.1 (`CmndStatus`,
//! `CmndGpio`, `CmndGpioRead`). All fields are optional: a build may leave some out.

use std::{collections::BTreeMap, time::Duration};

use otc_core::{Direction, IoPoint};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Map, Value};

use super::super::{hub::Keep, permit::Release, text::clean};

/// Slot for messages nobody could make sense of; only the fact is of use.
pub const UNREADABLE: &str = "unreadable";

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct Device {
    pub device_name: Option<String>,
    pub module: Option<u32>,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct Parameters {
    pub restart_reason: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct Firmware {
    pub version: Option<String>,
    pub build_date_time: Option<String>,
    pub core: Option<String>,
    pub hardware: Option<String>,
}

impl Firmware {
    /// `14.5.0.2(tasmota32)` is release 14.5.0; the fourth number marks a test version.
    pub fn release(&self) -> Option<Release> {
        let text = self.version.as_deref()?;
        let numbers = text
            .split(|c: char| !(c.is_ascii_digit() || c == '.'))
            .next()?;
        let mut parts = numbers.split('.').map(|n| n.parse().ok());
        Some((parts.next()??, parts.next()??, parts.next()??))
    }
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct Network {
    pub hostname: Option<String>,
    #[serde(rename = "IPAddress")]
    pub ip: Option<String>,
    pub mac: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct Running {
    pub uptime_sec: Option<u64>,
    /// Kilobytes.
    pub heap: Option<f64>,
    pub mqtt_count: Option<u32>,
    pub wifi: Option<Wifi>,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct Wifi {
    /// dBm; the field `RSSI` next to it is a percentage.
    pub signal: Option<i32>,
}

/// The only member of a `Status` answer, by its name.
pub fn part<T: DeserializeOwned>(payload: &[u8], name: &str) -> Option<T> {
    let mut all: Map<String, Value> = serde_json::from_slice(payload).ok()?;
    serde_json::from_value(all.remove(name).filter(Value::is_object)?).ok()
}

/// Slot and content of every answer to `Status`.
const PARTS: [(&str, &str, &str); 6] = [
    ("STATUS", "device", "Status"),
    ("STATUS1", "parameters", "StatusPRM"),
    ("STATUS2", "firmware", "StatusFWR"),
    ("STATUS5", "network", "StatusNET"),
    ("STATUS11", "running", "StatusSTS"),
    ("STATUS12", "crash", "StatusSTK"),
];

pub fn sort(tail: &str, payload: &[u8]) -> Keep {
    if tail == "LWT" {
        return Keep::Last("lwt");
    }
    let Ok(all) = serde_json::from_slice::<Map<String, Value>>(payload) else {
        return Keep::Last(UNREADABLE);
    };
    // `{"Command":"Error"}`, for example to `Status 12` without a crash record.
    if all.contains_key("Command") {
        return Keep::No;
    }
    if tail == "STATE" {
        return Keep::Last("state");
    }
    if let Some((_, slot, name)) = PARTS.iter().find(|(t, ..)| *t == tail) {
        let fits = all.get(*name).is_some_and(Value::is_object);
        return Keep::Last(if fits { slot } else { UNREADABLE });
    }
    // Every command answers under RESULT, also those of other programs.
    if let Some(levels) = all.get("GPIORead") {
        let slot = if levels.is_object() {
            "levels"
        } else {
            UNREADABLE
        };
        return Keep::Last(slot);
    }
    let list = !all.is_empty() && all.iter().all(|(k, v)| gpio(k).is_some() && v.is_object());
    if list || has_no_list(&all) {
        return Keep::Last("functions");
    }
    Keep::No
}

/// `{"GPIO":"Not supported"}`: the template of the board leaves no pin to the user.
fn has_no_list(answer: &Map<String, Value>) -> bool {
    answer.get("GPIO").is_some_and(Value::is_string)
}

fn gpio(name: &str) -> Option<u8> {
    name.strip_prefix("GPIO")?.parse().ok().filter(|n| *n < 64)
}

/// What a function number says about a pin: its direction and whether its level means
/// anything. Beyond these the numbers differ between ESP8266 and ESP32.
fn kind(code: u32) -> (Direction, bool) {
    match code >> 5 {
        // Buttons, switches and counters.
        1..=6 | 11 | 12 => (Direction::Input, true),
        // Relays, LEDs, buzzer and link LED.
        7..=10 | 15..=18 => (Direction::Output, true),
        // The level of a PWM pin is a moment of its wave.
        13 | 14 => (Direction::Output, false),
        _ => (Direction::Other, false),
    }
}

/// Name and number of a function: `{"Relay1":224}`, before version 14.6 `{"224":"Relay1"}`.
fn function(entry: &Value) -> Option<(&str, u32)> {
    let (key, value) = entry.as_object()?.iter().next()?;
    match value {
        Value::String(name) => Some((name, key.parse().ok()?)),
        number => Some((key, u32::try_from(number.as_u64()?).ok()?)),
    }
}

/// Pins from the list of functions and, where it is meaningful, the level.
pub fn points(functions: &[u8], levels: &[u8]) -> Option<Vec<IoPoint>> {
    let mut functions: Map<String, Value> = serde_json::from_slice(functions).ok()?;
    if has_no_list(&functions) {
        functions.clear();
    }
    let mut levels: Map<String, Value> = serde_json::from_slice(levels).ok()?;
    let Some(Value::Object(levels)) = levels.remove("GPIORead") else {
        return None;
    };
    // A pin may have a level and be missing in the list. What it does stays unknown then,
    // and with it what its level means.
    let mut pins: BTreeMap<u8, IoPoint> = levels
        .keys()
        .filter_map(|address| gpio(address))
        .map(|n| (n, IoPoint::silent(format!("GPIO{n}"), Direction::Other, "")))
        .collect();
    for (address, entry) in &functions {
        let number = gpio(address)?;
        let (name, code) = function(entry)?;
        let address = format!("GPIO{number}");
        let (direction, shown) = kind(code);
        let level = levels.get(&address).and_then(Value::as_u64);
        let mut point = match level {
            Some(level @ 0..=1) if shown => IoPoint::digital(&*address, direction, level == 1),
            _ => IoPoint::silent(&*address, direction, ""),
        };
        let name = clean(name, 40);
        match code >> 5 {
            0 => {}
            _ if direction == Direction::Other => point.function = name,
            13 | 14 => point.function = name,
            _ => point.label = name,
        }
        pins.insert(number, point);
    }
    Some(pins.into_values().collect())
}

/// Reasons of a restart that nobody wanted; the texts of ESP8266 and ESP32 differ.
pub fn bad_reset(reason: &str) -> Option<(&'static str, &'static str)> {
    let r = reason.to_ascii_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| r.contains(w));
    if has(&["vdd voltage", "brown"]) {
        Some((
            "besleme gerilimi düştü; adaptörü ve kabloyu denetleyin",
            "the supply voltage dropped; check power supply and cable",
        ))
    } else if has(&["glitch"]) {
        Some((
            "beslemede kısa kesinti; adaptörü ve kabloyu denetleyin",
            "a short break in the supply; check power supply and cable",
        ))
    } else if has(&["watchdog", "watch dog", "blocked loop"])
        || (has(&["time group"]) && has(&["reset cpu"]))
    {
        Some((
            "program takıldı, bekçi devreye girdi",
            "the program hung and the watchdog stepped in",
        ))
    } else if has(&["exception", "panic"]) {
        Some(("program hatası", "a program error"))
    } else {
        None
    }
}

/// Tasmota writes its state every 300 seconds unless somebody changed that.
pub const STATE_AGE: Duration = Duration::from_secs(660);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_are_told_apart_by_their_content() {
        for (tail, payload, keep) in [
            ("LWT", "Online", Keep::Last("lwt")),
            (
                "RESULT",
                r#"{"GPIORead":{"GPIO0":1}}"#,
                Keep::Last("levels"),
            ),
            (
                "RESULT",
                r#"{"GPIO0":{"None":0},"GPIO2":{"Relay1":224}}"#,
                Keep::Last("functions"),
            ),
            (
                "RESULT",
                r#"{"GPIO2":{"224":"Relay1"}}"#,
                Keep::Last("functions"),
            ),
            (
                "GPIO",
                r#"{"GPIO":"Not supported"}"#,
                Keep::Last("functions"),
            ),
            ("RESULT", r#"{"GPIO":[32,0,224]}"#, Keep::No),
            ("RESULT", "{}", Keep::No),
            ("RESULT", r#"{"POWER":"ON"}"#, Keep::No),
            ("RESULT", r#"{"GPIO0":1,"GPIO1":2}"#, Keep::No),
            ("STATUS1", r#"{"StatusPRM":{}}"#, Keep::Last("parameters")),
            ("STATUS1", r#"{"StatusPRM":4}"#, Keep::Last(UNREADABLE)),
            ("STATUS1", r#"{"Stat"#, Keep::Last(UNREADABLE)),
            (
                "STATUS",
                r#"{"Command":"Error","Input":"STATUS 12"}"#,
                Keep::No,
            ),
        ] {
            assert_eq!(sort(tail, payload.as_bytes()), keep, "{tail} {payload}");
        }
    }

    #[test]
    fn only_a_meaningful_level_is_a_value() {
        let functions = br#"{"GPIO12":{"Relay1":224},"GPIO0":{"Button1":32},"GPIO1":{"None":0},
            "GPIO15":{"PWM1":416},"GPIO4":{"I2C SDA1":640},"GPIO13":{"Led_i1":320}}"#;
        let levels = br#"{"GPIORead":{"GPIO0":1,"GPIO12":0,"GPIO15":1,"GPIO4":1}}"#;
        let points = points(functions, levels).unwrap();
        let shown: Vec<_> = points
            .iter()
            .map(|p| {
                let text = format!("{}{}", p.label, p.function);
                (p.address.as_str(), p.direction, p.value, text)
            })
            .collect();
        use Direction::*;
        assert_eq!(
            shown,
            [
                ("GPIO0", Input, Some(1.0), "Button1".into()),
                ("GPIO1", Other, None, String::new()),
                ("GPIO4", Other, None, "I2C SDA1".into()),
                ("GPIO12", Output, Some(0.0), "Relay1".into()),
                ("GPIO13", Output, None, "Led_i1".into()),
                ("GPIO15", Output, None, "PWM1".into()),
            ]
        );
    }

    /// 14.6 changed the order of name and number.
    #[test]
    fn both_forms_of_the_list_say_the_same() {
        let levels = br#"{"GPIORead":{"GPIO12":1,"GPIO14":0}}"#;
        let new = br#"{"GPIO12":{"Relay1":224},"GPIO14":{"Switch1":160},"GPIO1":{"None":0}}"#;
        let old = br#"{"GPIO12":{"224":"Relay1"},"GPIO14":{"160":"Switch1"},"GPIO1":{"0":"None"}}"#;
        let all = points(new, levels).unwrap();
        assert_eq!(all.len(), 3);
        assert_eq!(points(old, levels).unwrap(), all);
        for wrong in [
            &br#"{"GPIO12":{}}"#[..],
            br#"{"GPIO12":{"Relay1":"x"}}"#,
            br#"{"GPIO12":{"Relay1":-1}}"#,
            br#"{"GPIO12":{"Relay1":99999999999}}"#,
            br#"{"GPIO12":5}"#,
        ] {
            assert_eq!(points(wrong, levels), None);
        }
    }

    #[test]
    fn a_pin_missing_in_the_list_has_no_value() {
        let levels = br#"{"GPIORead":{"GPIO12":1}}"#;
        let points = points(br#"{"GPIO":"Not supported"}"#, levels).unwrap();
        assert_eq!(points, [IoPoint::silent("GPIO12", Direction::Other, "")]);
    }

    #[test]
    fn the_release_is_read_from_the_version() {
        for (version, release) in [
            ("16.1.0(release-tasmota)", Some((16, 1, 0))),
            ("14.5.0.2(tasmota32)", Some((14, 5, 0))),
            ("13.2.0", Some((13, 2, 0))),
            ("14.6(x)", None),
            ("", None),
            ("v14.6.0", None),
            ("99999999999.0.0", None),
        ] {
            let firmware = Firmware {
                version: Some(version.into()),
                ..Default::default()
            };
            assert_eq!(firmware.release(), release, "{version}");
        }
    }

    #[test]
    fn restarts_of_both_chips() {
        for bad in [
            "Exception",
            "Hardware Watchdog",
            "Software Watchdog",
            "Blocked Loop",
            "Time Group0 reset CPU",
            "Reset when the vdd voltage is not stable",
            "Power glitch reset digital core and rtc module",
        ] {
            assert!(bad_reset(bad).is_some(), "{bad}");
        }
        for fine in [
            "Power On",
            "Software/System restart",
            "Vbat power on reset",
            "Software reset CPU",
            "Deep-Sleep Wake",
            "External System",
        ] {
            assert!(bad_reset(fine).is_none(), "{fine}");
        }
    }
}
