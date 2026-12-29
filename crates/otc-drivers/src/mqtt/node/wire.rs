//! The messages of a board, as `docs/protokol/otc-dugumu.md` defines them. A message
//! that breaks the contract is not used in parts.

use std::collections::BTreeMap;

use otc_core::{Direction, IoPoint};
use serde::{Deserialize, de::DeserializeOwned};

use super::super::{hub::Keep, text::clean};

pub const MAX_PINS: usize = 64;

#[derive(Deserialize)]
struct Envelope {
    v: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Status {
    pub online: bool,
    pub chip: Option<String>,
    pub mac: Option<String>,
    pub ip: Option<String>,
    pub lib: Option<String>,
    pub project: Option<String>,
    pub version: Option<String>,
    pub elf: Option<String>,
    pub slot: Option<String>,
    /// Chip revision as major * 100 + minor.
    pub rev: Option<u16>,
    pub confirmed: Option<bool>,
    pub returned: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct Health {
    pub up: Option<u64>,
    pub heap: Option<u64>,
    pub heap_min: Option<u64>,
    pub block: Option<u64>,
    pub rssi: Option<i32>,
    pub reset: Option<String>,
    pub crash: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct Reply {
    pub id: String,
    pub state: String,
    pub why: Option<String>,
    /// Bytes that a download has brought so far.
    pub done: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct Report {
    pub seq: u64,
    pub full: bool,
    pub pins: Vec<Pin>,
}

#[derive(Debug, Deserialize)]
pub struct Pin {
    a: String,
    d: String,
    #[serde(default)]
    an: bool,
    v: Option<f64>,
    #[serde(default)]
    u: String,
    #[serde(default)]
    f: String,
    #[serde(default)]
    n: String,
}

/// `None` for anything but version 1 of the contract.
pub fn parse<T: DeserializeOwned>(payload: &[u8]) -> Option<T> {
    let envelope: Envelope = serde_json::from_slice(payload).ok()?;
    if envelope.v != 1 {
        return None;
    }
    serde_json::from_slice(payload).ok()
}

/// Unreadable messages are kept as well: they say that what came before is over.
pub fn sort(tail: &str, payload: &[u8]) -> Keep {
    match tail {
        "status" => Keep::Last("status"),
        "health" => Keep::Last("health"),
        // A full report makes everything before it worthless.
        "pins" if parse::<Report>(payload).is_some_and(|r| r.full) => Keep::Last("pins"),
        "pins" => Keep::Append("pins"),
        _ if tail.starts_with("reply/") && parse::<Reply>(payload).is_some() => {
            Keep::Append("replies")
        }
        _ => Keep::No,
    }
}

/// The state of all pins after a full report and the changes that followed. `None` when
/// a report in between is missing or unreadable.
pub fn picture(reports: impl Iterator<Item = Option<Report>>) -> Option<Vec<IoPoint>> {
    let mut seq: Option<u64> = None;
    let mut order = Vec::new();
    let mut points = BTreeMap::new();
    for report in reports {
        let report = report?;
        match seq {
            None if !report.full => return None,
            Some(last) if report.seq == last => continue,
            Some(last) if last.checked_add(1) != Some(report.seq) => return None,
            _ => {}
        }
        seq = Some(report.seq);
        for point in report.pins.into_iter().filter_map(Pin::point) {
            if !points.contains_key(&point.address) {
                if order.len() >= MAX_PINS {
                    return None;
                }
                order.push(point.address.clone());
            }
            points.insert(point.address.clone(), point);
        }
    }
    seq?;
    Some(order.iter().filter_map(|a| points.remove(a)).collect())
}

impl Pin {
    fn point(self) -> Option<IoPoint> {
        let known = (1..=24).contains(&self.a.len())
            && self
                .a
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'));
        if !known {
            return None;
        }
        let direction = match self.d.as_str() {
            "in" => Direction::Input,
            "out" => Direction::Output,
            _ => Direction::Other,
        };
        let mut point = match self.v {
            Some(v) if self.an => IoPoint::analog(self.a, direction, v),
            // Only 0 and 1 are levels; anything else is no value, not "on".
            Some(v) if v == 0.0 || v == 1.0 => IoPoint::digital(self.a, direction, v == 1.0),
            _ => IoPoint {
                analog: self.an,
                ..IoPoint::silent(self.a, direction, "")
            },
        };
        point.unit = clean(&self.u, 12);
        point.function = clean(&self.f, 40);
        point.label = clean(&self.n, 60);
        Some(point)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(seq: u64, full: bool, pins: &str) -> Report {
        let text = format!(r#"{{"v":1,"seq":{seq},"full":{full},"pins":[{pins}]}}"#);
        parse(text.as_bytes()).unwrap()
    }

    #[test]
    fn the_example_of_the_contract_is_understood() {
        let points = picture(
            [Some(report(
                418,
                true,
                r#"{"a":"GPIO4","d":"in","v":1,"n":"Kapı"},
                   {"a":"GPIO21","d":"other","f":"I2C SDA"},
                   {"a":"GPIO34","d":"in","an":true,"v":1650,"u":"mV","n":"Basınç"},
                   {"a":"GPIO25","d":"out","v":0,"n":"Vana"}"#,
            ))]
            .into_iter(),
        )
        .unwrap();
        assert_eq!(points[0].label, "Kapı");
        assert_eq!(points[0].value, Some(1.0));
        assert_eq!(
            (points[1].value, points[1].function.as_str()),
            (None, "I2C SDA")
        );
        assert_eq!((points[2].value, points[2].analog), (Some(1650.0), true));
        assert_eq!(points[2].unit, "mV");
        assert_eq!(points[3].direction, Direction::Output);
    }

    #[test]
    fn changes_follow_a_full_report_without_a_gap() {
        let full = || report(7, true, r#"{"a":"GPIO4","d":"in","v":0}"#);
        let change = |seq| report(seq, false, r#"{"a":"GPIO4","d":"in","v":1}"#);
        let value =
            |reports: Vec<Report>| picture(reports.into_iter().map(Some)).map(|p| p[0].value);
        assert_eq!(value(vec![full(), change(8)]), Some(Some(1.0)));
        assert_eq!(value(vec![full(), change(7)]), Some(Some(0.0)));
        assert_eq!(value(vec![full(), change(9)]), None);
        assert_eq!(value(vec![change(8)]), None);
        let last = report(u64::MAX, true, "");
        assert_eq!(value(vec![last, change(0)]), None);
        assert_eq!(value(vec![]), None);
        assert_eq!(picture([Some(full()), None].into_iter()), None);
    }

    #[test]
    fn what_is_no_value_is_not_shown_as_one() {
        let pins = r#"{"a":"GPIO1","d":"in","v":7},{"a":"GPIO2","d":"in"},
                      {"a":"../../x","d":"in","v":1}"#;
        let points = picture([Some(report(1, true, pins))].into_iter()).unwrap();
        assert_eq!(points.len(), 2);
        assert!(points.iter().all(|p| p.value.is_none()));
    }

    #[test]
    fn foreign_versions_and_nonsense_are_not_understood() {
        assert!(parse::<Status>(br#"{"v":1,"online":true}"#).is_some());
        let deep = [b"{\"v\":1,\"online\":true,\"x\":".as_slice(), &[b'['; 8000]].concat();
        for payload in [
            &br#"{"v":2,"online":true}"#[..],
            br#"{"online":true}"#,
            br#"[1]"#,
            b"\xff\xfe",
            b"",
            &deep,
        ] {
            assert!(parse::<Status>(payload).is_none());
        }
    }

    #[test]
    fn an_unreadable_message_takes_the_place_of_the_one_before() {
        assert_eq!(sort("status", b"{"), Keep::Last("status"));
        assert_eq!(sort("health", b""), Keep::Last("health"));
        assert_eq!(sort("pins", b"{"), Keep::Append("pins"));
        assert_eq!(sort("reply/1", b"{"), Keep::No);
        assert_eq!(sort("cmd/pins", br#"{"v":1}"#), Keep::No);
    }
}
