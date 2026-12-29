//! The allow-list of the monitoring drivers. Everything they send passes [`check`] first;
//! the only other packets are the greeting, confirmations and pings of the client library.
//! Loading a program has a list of its own, see `node/load/permit.rs`.
//!
//! On a broker one wrong word switches a relay: `cmnd/x/GPIO` without content lists the
//! pins, with a number behind the name it changes the board. So topic, content, delivery
//! and the retained flag are checked together.

use otc_core::{DriverError, DriverResult};
use serde::Deserialize;

use super::text::is_visible;

/// What the driver may want to put on the wire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Packet {
    Publish {
        topic: String,
        payload: Vec<u8>,
        qos: u8,
        retain: bool,
    },
    /// `GPIO 255` to the board with this topic: lists also the pins that its template has
    /// fixed.
    AllPins(String, OnlyLists),
    Subscribe(Vec<String>),
    Unsubscribe(Vec<String>),
}

/// Major, minor and patch number of Tasmota.
pub type Release = (u32, u32, u32);

/// First release that takes `GPIO 255` for a question on every chip.
const ALWAYS_A_QUESTION: Release = (14, 6, 0);

/// Proof that a board only lists its pins when asked `GPIO 255`.
///
/// Read in the sources of 8.5 to 16.1 (`CmndGpio`): older releases store the number as the
/// function of pin 1 and restart, if it is a function they know. 255 is relay 32, which an
/// ESP32 knows from 14.4 on; an ESP8266 has never known more than 8 relays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OnlyLists(());

impl OnlyLists {
    pub fn of(release: Option<Release>, hardware: &str) -> Option<Self> {
        let newer = release.is_some_and(|r| r >= ALWAYS_A_QUESTION);
        (newer || hardware.starts_with("ESP82")).then_some(Self(()))
    }
}

/// What a board with our own library writes, below `otc/v1/<name>/`.
pub const NODE_ANSWERS: [&str; 4] = ["status", "health", "pins", "reply/+"];

/// Commands of Tasmota with the only content they may carry. They only show, in every
/// release. For `GPIO 255` that is not true, see [`OnlyLists`].
pub const QUESTIONS: [(&str, &str); 7] = [
    ("Status", "0"),
    ("Status", "1"),
    ("Status", "2"),
    ("Status", "11"),
    ("Status", "12"),
    ("GPIO", ""),
    ("GPIORead", ""),
];

/// Topic that reaches every Tasmota board at once.
pub const EVERYBODY: &str = "tasmotas";

/// Names under which Tasmota answers.
pub const TASMOTA_ANSWERS: [&str; 11] = [
    "LWT", "STATE", "STATUS", "STATUS1", "STATUS2", "STATUS5", "STATUS11", "STATUS12", "RESULT",
    "GPIO", "GPIOREAD",
];

/// Where devices announce themselves.
pub const ANNOUNCEMENTS: [&str; 7] = [
    "otc/v1/+/status",
    "homeassistant/+/+/config",
    "homeassistant/+/+/+/config",
    "tasmota/discovery/+/config",
    "shellies/announce",
    "shellies/+/online",
    "+/online",
];

pub fn check(packet: &Packet) -> DriverResult<()> {
    let blocked = |what: &str, topic: &str| {
        let topic: String = topic.chars().take(100).collect();
        Err(DriverError::Blocked(format!("MQTT {what} {topic:?}")))
    };
    match packet {
        Packet::Publish {
            topic,
            payload,
            qos,
            retain,
        } => {
            let known = live_request(topic, payload, *qos) || question(topic, payload, *qos);
            if *retain || !known {
                return blocked("publish to", topic);
            }
        }
        // Allowed where the list without content is.
        Packet::AllPins(topic, _) => {
            if !(topic.ends_with("/GPIO") && question(topic, b"", 0)) {
                return blocked("publish to", topic);
            }
        }
        Packet::Subscribe(filters) | Packet::Unsubscribe(filters) => {
            if let Some(f) = filters.iter().find(|f| !may_listen(f)) {
                return blocked("subscription to", f);
            }
        }
    }
    Ok(())
}

/// Name of a board in our own contract.
pub fn is_node_name(name: &str) -> bool {
    (1..=32).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// One level of a topic: no separator, no wildcard, nothing invisible.
pub fn is_level(level: &str) -> bool {
    (1..=64).contains(&level.len())
        && !level.starts_with('$')
        && level
            .chars()
            .all(|c| !matches!(c, '/' | '+' | '#' | '%') && !c.is_whitespace() && is_visible(c))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LiveRequest {
    v: u8,
    id: String,
    every_ms: u32,
    for_s: u32,
}

/// Asks a board to report its pins for a while.
fn live_request(topic: &str, payload: &[u8], qos: u8) -> bool {
    let name = topic
        .strip_prefix("otc/v1/")
        .and_then(|t| t.strip_suffix("/cmd/pins"));
    let Ok(ask) = serde_json::from_slice::<LiveRequest>(payload) else {
        return false;
    };
    name.is_some_and(is_node_name)
        && qos == 1
        && ask.v == 1
        && (1..=32).contains(&ask.id.len())
        && ask.id.bytes().all(|b| b.is_ascii_hexdigit())
        && (200..=60_000).contains(&ask.every_ms)
        && (1..=60).contains(&ask.for_s)
}

fn question(topic: &str, payload: &[u8], qos: u8) -> bool {
    let levels: Vec<&str> = topic.split('/').collect();
    let Some((command, path)) = levels.split_last() else {
        return false;
    };
    qos == 0
        && path.len() >= 2
        && path.iter().all(|l| is_level(l) && *l != EVERYBODY)
        && path.iter().filter(|l| **l == "cmnd").count() == 1
        && QUESTIONS
            .iter()
            .any(|(c, content)| c == command && content.as_bytes() == payload)
}

fn may_listen(filter: &str) -> bool {
    if ANNOUNCEMENTS.contains(&filter) {
        return true;
    }
    if let Some((name, tail)) = filter
        .strip_prefix("otc/v1/")
        .and_then(|rest| rest.split_once('/'))
    {
        return is_node_name(name) && NODE_ANSWERS.contains(&tail);
    }
    let levels: Vec<&str> = filter.split('/').collect();
    levels.split_last().is_some_and(|(what, path)| {
        path.len() >= 2
            && TASMOTA_ANSWERS.contains(what)
            && path.iter().all(|l| is_level(l))
            && path.iter().any(|l| matches!(*l, "stat" | "tele"))
    })
}
