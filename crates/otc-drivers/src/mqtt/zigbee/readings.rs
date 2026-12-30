//! What arrives under the name of one device: its values, or whether it can be reached.

use std::{
    collections::BTreeMap,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use otc_core::{Direction, IoPoint};
use serde_json::{Map, Value};
use tokio::time::Instant;

use super::{
    super::hub::{Picture, Sort, Subject},
    member::{Expose, Kind},
    wire::reach,
};

/// Real messages stay far below.
const MAX_MESSAGE: usize = 64 * 1024;
const MAX_VALUES: usize = 256;
const MAX_WORD: usize = 64;
/// Zigbee2MQTT is younger than this, in milliseconds since 1970.
const FIRST_TIME: i64 = 1_400_000_000_000;
/// By how much their clock may be ahead of ours.
const AHEAD: Duration = Duration::from_secs(3600);

/// Sensors that a technician looks for among the inputs. Everything else that is only yes
/// or no is about the device itself.
const INPUTS: [&str; 9] = [
    "contact",
    "occupancy",
    "presence",
    "water_leak",
    "smoke",
    "gas",
    "carbon_monoxide",
    "vibration",
    "tamper",
];

/// Kept for a topic with the values of a device and for one that ends in `/availability`
/// alike, because a device may be called `mutfak/availability`.
#[derive(Default)]
pub struct Readings {
    values: BTreeMap<String, Heard>,
    /// What Zigbee2MQTT says about reaching the device.
    pub reach: Option<bool>,
    /// Milliseconds since 1970, by the clock of Zigbee2MQTT.
    last_seen: Option<i64>,
    /// The last message that was not stored.
    pub live: Option<Instant>,
}

#[derive(Debug, Clone, PartialEq)]
struct Heard {
    value: Scalar,
    /// `None` for a stored message, whose age nobody knows.
    at: Option<Instant>,
    /// The message told when the device had spoken.
    is_dated: bool,
}

#[derive(Debug, Clone, PartialEq)]
enum Scalar {
    Flag(bool),
    Number(f64),
    Word(String),
}

impl Readings {
    /// `topic` is the exact one.
    pub fn subject(topic: String) -> Subject {
        Subject {
            heads: vec![format!("{topic}/")],
            filters: vec![topic],
            sort: Sort::Picture(|| Box::new(Self::default())),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Age of the last message of the device itself, if Zigbee2MQTT tells it.
    pub fn seen(&self) -> Option<Duration> {
        since(self.last_seen?)
    }

    pub fn number(&self, property: &str) -> Option<f64> {
        match self.values.get(property)?.value {
            Scalar::Number(n) => Some(n),
            _ => None,
        }
    }

    pub fn knows(&self, property: &str) -> bool {
        self.values.contains_key(property)
    }

    pub fn is_true(&self, property: &str) -> bool {
        let heard = self.values.get(property);
        heard.is_some_and(|h| h.value == Scalar::Flag(true))
    }

    /// `None` when the age is unknown.
    pub fn age(&self, property: &str) -> Option<Duration> {
        self.values.get(property)?.at.map(|at| at.elapsed())
    }

    /// Whether the device itself has said the value. Without a time in the message it may be an
    /// old one that the broker had stored, or that Zigbee2MQTT repeated before `news_from`.
    pub fn has_said(&self, property: &str, news_from: Option<Instant>) -> bool {
        let heard = self.values.get(property);
        heard
            .is_some_and(|h| h.is_dated || h.at.is_some_and(|at| news_from.is_none_or(|n| at >= n)))
    }

    /// `None` when it was not heard, or in a word that was not announced.
    pub fn is_on(&self, expose: &Expose) -> Option<bool> {
        let Kind::Binary { on, off } = &expose.kind else {
            return None;
        };
        match &self.values.get(&expose.property)?.value {
            // Taken as it is: a closed contact is true, although its "on" value is false.
            Scalar::Flag(flag) => Some(*flag),
            Scalar::Word(word) if Some(word) == on.as_ref() => Some(true),
            Scalar::Word(word) if Some(word) == off.as_ref() => Some(false),
            _ => None,
        }
    }

    /// The input or output behind a value, if it is one.
    pub fn point(&self, expose: &Expose) -> Option<IoPoint> {
        let known = match expose.switches {
            true => expose.name == "state",
            false => INPUTS.contains(&&*expose.name),
        };
        if !known || !matches!(expose.kind, Kind::Binary { .. }) {
            return None;
        }
        let direction = match expose.writable {
            true => Direction::Output,
            false => Direction::Input,
        };
        Some(IoPoint {
            value: self.is_on(expose).map(f64::from),
            label: expose.label.clone(),
            ..IoPoint::silent(&expose.property, direction, "")
        })
    }

    fn merge(&mut self, all: Map<String, Value>, at: Option<Instant>) {
        let time = all.get("last_seen").and_then(time_of);
        let is_dated = time.and_then(since).is_some();
        self.last_seen = time.or(self.last_seen);
        for (property, value) in all {
            if property == "last_seen" {
                continue;
            }
            let value = match value {
                Value::Bool(flag) => Scalar::Flag(flag),
                Value::Number(n) => match n.as_f64().filter(|n| n.is_finite()) {
                    Some(n) => Scalar::Number(n),
                    None => continue,
                },
                Value::String(word) if word.len() <= MAX_WORD => Scalar::Word(word),
                // Known to be unknown, which is neither off nor zero.
                Value::Null => {
                    self.values.remove(&property);
                    continue;
                }
                _ => continue,
            };
            if self.values.len() < MAX_VALUES || self.values.contains_key(&property) {
                let heard = Heard {
                    value,
                    at,
                    is_dated,
                };
                self.values.insert(property, heard);
            }
        }
    }
}

impl Picture for Readings {
    fn take(&mut self, tail: &str, payload: &[u8], at: Instant, retained: bool) -> bool {
        if !tail.is_empty() || payload.len() > MAX_MESSAGE {
            return false;
        }
        if payload.is_empty() {
            // The device was removed or has another name now.
            *self = Self::default();
            return true;
        }
        if let Some(reach) = reach(payload) {
            self.reach = Some(reach);
        } else if let Ok(all) = serde_json::from_slice(payload) {
            self.merge(all, (!retained).then_some(at));
        } else {
            return false;
        }
        if !retained {
            self.live = Some(at);
        }
        true
    }
}

/// `last_seen` is a text with a time zone or a number of milliseconds.
fn time_of(value: &Value) -> Option<i64> {
    let time = match value {
        Value::Number(ms) => ms.as_i64()?,
        Value::String(text) => text.parse::<jiff::Timestamp>().ok()?.as_millisecond(),
        _ => return None,
    };
    (time >= FIRST_TIME).then_some(time)
}

/// `None` for a time that cannot be.
fn since(time: i64) -> Option<Duration> {
    let time = Duration::from_millis(u64::try_from(time).ok()?);
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?;
    (time <= now + AHEAD).then(|| now.saturating_sub(time))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heard(messages: &[&str]) -> Readings {
        let mut readings = Readings::default();
        for text in messages {
            readings.take("", text.as_bytes(), Instant::now(), false);
        }
        readings
    }

    fn binary(name: &str, on: Option<&str>, off: Option<&str>) -> Expose {
        Expose {
            property: name.into(),
            name: name.into(),
            label: name.into(),
            writable: false,
            switches: name == "state",
            kind: Kind::Binary {
                on: on.map(str::to_owned),
                off: off.map(str::to_owned),
            },
        }
    }

    #[test]
    fn a_closed_contact_is_true() {
        let contact = binary("contact", None, None);
        let value = |text| heard(&[text]).point(&contact).unwrap().value;
        assert_eq!(value(r#"{"contact":true}"#), Some(1.0));
        assert_eq!(value(r#"{"contact":false}"#), Some(0.0));
        for text in [
            r#"{"contact":null}"#,
            "{}",
            r#"{"contact":"true"}"#,
            r#"{"contact":1}"#,
        ] {
            assert_eq!(value(text), None, "{text}");
        }
        assert_eq!(heard(&[]).point(&binary("battery_low", None, None)), None);
    }

    #[test]
    fn words_count_only_as_they_were_announced() {
        let state = binary("state", Some("ON"), Some("OFF"));
        let value = |text| heard(&[text]).point(&state).unwrap().value;
        assert_eq!(value(r#"{"state":"ON"}"#), Some(1.0));
        assert_eq!(value(r#"{"state":"OFF"}"#), Some(0.0));
        assert_eq!(value(r#"{"state":"on"}"#), None);
    }

    #[test]
    fn values_come_together_from_several_messages() {
        let readings = heard(&[
            r#"{"battery":87,"temperature":21.4,"device":{"ieeeAddr":"x"}}"#,
            r#"{"temperature":22}"#,
            "not json",
            r#"{"temperature":1e999}"#,
        ]);
        assert_eq!(readings.number("battery"), Some(87.0));
        assert_eq!(readings.number("temperature"), Some(22.0));
        assert_eq!(readings.values.len(), 2);
        assert!(heard(&[r#"{"battery":87}"#, ""]).is_empty());
    }

    #[test]
    fn an_endless_number_of_values_is_not_kept() {
        let one = |i: usize| format!(r#"{{"value{i}":{i}}}"#);
        let mut readings = Readings::default();
        for i in 0..2 * MAX_VALUES {
            readings.take("", one(i).as_bytes(), Instant::now(), false);
        }
        assert_eq!(readings.values.len(), MAX_VALUES);
        let long = format!(r#"{{"a":"{}"}}"#, "x".repeat(MAX_MESSAGE));
        assert!(!readings.take("", long.as_bytes(), Instant::now(), false));
    }

    #[test]
    fn a_stored_value_has_no_age() {
        let mut readings = Readings::default();
        readings.take("", br#"{"battery":5}"#, Instant::now(), true);
        assert_eq!((readings.age("battery"), readings.live), (None, None));
        readings.take("", br#"{"battery":5}"#, Instant::now(), false);
        assert!(readings.age("battery").is_some() && readings.live.is_some());
    }

    #[test]
    fn a_stored_value_with_a_time_was_said_by_the_device() {
        let said = |text: &str| {
            let mut readings = Readings::default();
            readings.take("", text.as_bytes(), Instant::now(), true);
            readings.has_said("battery", None)
        };
        let now = jiff::Timestamp::now();
        assert!(said(&format!(r#"{{"battery":5,"last_seen":"{now}"}}"#)));
        let wrong = now + jiff::SignedDuration::from_hours(30);
        assert!(!said(&format!(r#"{{"battery":5,"last_seen":"{wrong}"}}"#)));
        assert!(!said(r#"{"battery":5}"#) && !said("{}"));
    }

    #[test]
    fn last_seen_in_every_form() {
        let hours = |text: &str| heard(&[text]).seen().map(|d| d.as_secs() / 3600);
        let ago = |h: i64| jiff::Timestamp::now() - jiff::SignedDuration::from_hours(h);
        assert_eq!(hours(&format!(r#"{{"last_seen":"{}"}}"#, ago(3))), Some(3));
        let local = ago(5).display_with_offset(jiff::tz::offset(3));
        assert_eq!(hours(&format!(r#"{{"last_seen":"{local}"}}"#)), Some(5));
        let epoch = ago(2).as_millisecond();
        assert_eq!(hours(&format!(r#"{{"last_seen":{epoch}}}"#)), Some(2));
        let ahead = jiff::Timestamp::now() + jiff::SignedDuration::from_mins(5);
        assert_eq!(hours(&format!(r#"{{"last_seen":"{ahead}"}}"#)), Some(0));
        let wrong = format!(r#"{{"last_seen":"{}"}}"#, ago(-30));
        for text in [
            &*wrong,
            r#"{"last_seen":"dün"}"#,
            r#"{"last_seen":5}"#,
            r#"{"last_seen":[]}"#,
        ] {
            assert_eq!(hours(text), None, "{text}");
        }
    }
}
