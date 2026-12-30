//! The allow-lists of the monitoring drivers, one per kind of connection. Everything they
//! send passes a [`List`] first; the only other packets are the greeting, confirmations and
//! pings of the client library. Loading a program has a list of its own, see
//! `node/load/permit.rs`.
//!
//! On a broker one wrong word switches a relay: `cmnd/x/GPIO` without content lists the
//! pins, with a number behind the name it changes the board. So topic, content, delivery
//! and the retained flag are checked together.

use otc_core::{DriverError, DriverResult};
use serde::Deserialize;

use super::text::is_visible;

/// A longer topic is neither subscribed nor read.
pub const MAX_TOPIC: usize = 256;
const BRIDGE: &str = "bridge";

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

/// Below the base topic of Zigbee2MQTT: what the installation tells about itself.
pub const BRIDGE_TOPICS: [&str; 4] = ["state", "info", "devices", "health"];

/// Finds installations of Zigbee2MQTT with a base topic of one level. A wildcard for more
/// would take in the values of every device.
pub const ZIGBEE_STATES: &str = "+/bridge/state";

/// The whole answer to a backup, network key included, comes under this name.
pub const BACKUP_ANSWER: &str = "bridge/response/backup";
const BACKUP_REQUEST: &str = "bridge/request/backup";

/// The one request to Zigbee2MQTT that is ever sent.
pub fn backup_request(base: &str, id: &str) -> Packet {
    Packet::Publish {
        topic: format!("{base}/{BACKUP_REQUEST}"),
        payload: format!(r#"{{"transaction":"{id}"}}"#).into_bytes(),
        // With 1 the same request could arrive twice.
        qos: 0,
        // The broker would hand a stored request to Zigbee2MQTT at every start.
        retain: false,
    }
}

/// What a connection may carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum List<'a> {
    Boards,
    /// Zigbee2MQTT and the devices behind it. Nothing is ever published there: whoever may
    /// write below the base topic can switch every device and open the network.
    Zigbee,
    /// One backup of the installation with this base topic.
    ZigbeeBackup(&'a str),
}

impl List<'_> {
    pub fn check(self, packet: &Packet) -> DriverResult<()> {
        let blocked = |what: &str, topic: &str| {
            let topic: String = topic.chars().take(100).collect();
            Err(DriverError::Blocked(format!("MQTT {what} {topic:?}")))
        };
        match packet {
            Packet::Publish { topic, .. } | Packet::AllPins(topic, _) => {
                if !self.may_publish(packet) {
                    return blocked("publish to", topic);
                }
            }
            Packet::Subscribe(filters) | Packet::Unsubscribe(filters) => {
                if let Some(f) = filters.iter().find(|f| !self.may_listen(f)) {
                    return blocked("subscription to", f);
                }
            }
        }
        Ok(())
    }

    fn may_publish(self, packet: &Packet) -> bool {
        match (self, packet) {
            (
                Self::Boards,
                Packet::Publish {
                    topic,
                    payload,
                    qos,
                    retain,
                },
            ) => {
                let known = live_request(topic, payload, *qos) || question(topic, payload, *qos);
                known && !retain
            }
            // Allowed where the list without content is.
            (Self::Boards, Packet::AllPins(topic, _)) => {
                topic.ends_with("/GPIO") && question(topic, b"", 0)
            }
            (Self::ZigbeeBackup(base), Packet::Publish { payload, .. }) => {
                let id = std::str::from_utf8(payload)
                    .ok()
                    .and_then(|p| p.strip_prefix(r#"{"transaction":""#)?.strip_suffix(r#""}"#));
                id.is_some_and(is_transaction)
                    && is_base_topic(base)
                    && *packet == backup_request(base, id.unwrap_or_default())
            }
            _ => false,
        }
    }

    fn may_listen(self, filter: &str) -> bool {
        match self {
            Self::Boards => may_listen(filter),
            Self::Zigbee => filter == ZIGBEE_STATES || is_zigbee_topic(filter),
            Self::ZigbeeBackup(base) => {
                let below = filter
                    .strip_prefix(base)
                    .and_then(|rest| rest.strip_prefix('/'));
                is_base_topic(base) && matches!(below, Some("bridge/state" | BACKUP_ANSWER))
            }
        }
    }
}

/// The list of the boards.
pub fn check(packet: &Packet) -> DriverResult<()> {
    List::Boards.check(packet)
}

fn is_transaction(id: &str) -> bool {
    (1..=32).contains(&id.len()) && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Text that names exactly one topic, whatever else it contains. Spaces and letters of any
/// language are common in the names of Zigbee devices.
fn is_exact(topic: &str) -> bool {
    (1..=MAX_TOPIC).contains(&topic.len())
        && !topic.starts_with(['/', '$'])
        && !topic.ends_with('/')
        && !topic
            .chars()
            .any(|c| matches!(c, '+' | '#') || c.is_control())
}

/// The setting `mqtt.base_topic` of Zigbee2MQTT. A person reads and types it, so one that
/// only looks like another is left out.
pub fn is_base_topic(base: &str) -> bool {
    base.len() <= 100
        && is_exact(base)
        && base.trim() == base
        && base.chars().all(is_visible)
        && base.split('/').all(|l| !l.is_empty() && l != BRIDGE)
}

/// Whether a device with this name can be listened to: the rule of Zigbee2MQTT itself, and
/// no name that would be taken for a topic of the installation.
pub fn is_zigbee_name(name: &str) -> bool {
    let ends_in_number = name
        .rsplit_once('/')
        .is_some_and(|(_, last)| last.bytes().all(|b| b.is_ascii_digit()));
    is_exact(name) && !ends_in_number && name.split('/').all(|l| l != BRIDGE)
}

/// One of the four topics of an installation, or that of a device behind it.
fn is_zigbee_topic(filter: &str) -> bool {
    if let Some((base, what)) = filter.rsplit_once("/bridge/") {
        return is_base_topic(base) && BRIDGE_TOPICS.contains(&what);
    }
    is_exact(filter) && filter.contains('/') && filter.split('/').all(|l| l != BRIDGE)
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

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "ev/zigbee";
    const ID: &str = "7f3a9c";

    /// What else Zigbee2MQTT 2.14.4 obeys below `bridge/request/`, after chapter 6 of
    /// `docs/protokol/zigbee2mqtt.md`.
    const FORBIDDEN: &str = "health_check coordinator_check networkmap restart permit_join \
        install_code/add options action extension/save extension/remove converter/save \
        converter/remove device/remove device/rename device/options device/interview \
        device/configure device/bind device/unbind device/binds/clear \
        device/reporting/configure device/configure_reporting device/reporting/read \
        device/generate_external_definition device/ota_update/check \
        device/ota_update/check/downgrade device/ota_update/update \
        device/ota_update/update/downgrade device/ota_update/update/abort \
        device/ota_update/schedule device/ota_update/schedule/downgrade \
        device/ota_update/unschedule group/add group/remove group/rename group/options \
        group/members/add group/members/remove group/members/remove_all touchlink/scan \
        touchlink/identify touchlink/factory_reset";

    fn publish(topic: &str, payload: &str, qos: u8, retain: bool) -> Packet {
        Packet::Publish {
            topic: topic.into(),
            payload: payload.into(),
            qos,
            retain,
        }
    }

    fn is_blocked(list: List<'_>, packet: &Packet) {
        let answer = list.check(packet);
        let blocked = matches!(answer, Err(DriverError::Blocked(_)));
        assert!(blocked, "{list:?} let {packet:?} pass");
    }

    #[test]
    fn a_backup_is_requested_in_one_shape_only() {
        let list = List::ZigbeeBackup(BASE);
        assert_eq!(list.check(&backup_request(BASE, ID)), Ok(()));
        let topic = "ev/zigbee/bridge/request/backup";
        let content = r#"{"transaction":"7f3a9c"}"#;
        assert_eq!(list.check(&publish(topic, content, 0, false)), Ok(()));

        is_blocked(list, &publish(topic, content, 1, false));
        is_blocked(list, &publish(topic, content, 2, false));
        // The broker would repeat a stored request at every start of Zigbee2MQTT.
        is_blocked(list, &publish(topic, content, 0, true));
        for payload in [
            "",
            "{}",
            r#"{"transaction":""}"#,
            r#"{"transaction":7}"#,
            r#"{"transaction": "7f3a9c"}"#,
            r#"{"transaction":"7F3A9C"}"#,
            r#"{"transaction":"7f3a9c","x":1}"#,
            r#"{"transaction":"7f","force":"1"}"#,
            r#"{"transaction":"0123456789abcdef0123456789abcdef0"}"#,
            r#" {"transaction":"7f3a9c"}"#,
        ] {
            is_blocked(list, &publish(topic, payload, 0, false));
        }
        for topic in [
            // The real one does not care about the case; the list does.
            "ev/zigbee/bridge/request/BACKUP",
            "ev/zigbee/bridge/request/backup/",
            "ev/zigbee/bridge/response/backup",
            "ev/zigbee/bridge/state",
            "ev/zigbee/backup/set",
            "zigbee2mqtt/bridge/request/backup",
            "/ev/zigbee/bridge/request/backup",
            "",
        ] {
            is_blocked(list, &publish(topic, content, 0, false));
        }
        assert_eq!(FORBIDDEN.split_whitespace().count(), 42);
        for request in FORBIDDEN.split_whitespace() {
            let topic = format!("ev/zigbee/bridge/request/{request}");
            for payload in ["", "{}", content] {
                is_blocked(list, &publish(&topic, payload, 0, false));
                is_blocked(List::Zigbee, &publish(&topic, payload, 0, false));
            }
        }
        is_blocked(list, &backup_request("zigbee2mqtt", ID));
        // A base topic that is none is no way around.
        for base in [
            "",
            "#",
            "a/#",
            "a//b",
            "a/bridge",
            "zigbee2mqtt ",
            "zigbee\u{200b}2mqtt",
            "\u{202e}ttqm2eebgiz",
        ] {
            is_blocked(List::ZigbeeBackup(base), &backup_request(base, ID));
        }
    }

    /// With the right to write below the base topic everything can be switched.
    #[test]
    fn the_shared_connection_to_zigbee_publishes_nothing() {
        for packet in [
            backup_request(BASE, ID),
            publish("ev/zigbee/bridge/request/health_check", "", 0, false),
            publish("ev/zigbee/priz/set", r#"{"state":"OFF"}"#, 0, false),
            publish("ev/zigbee/priz/get", r#"{"state":""}"#, 0, false),
            // Allowed for boards, and still not here.
            publish("cmnd/pompa/Status", "0", 0, false),
        ] {
            is_blocked(List::Zigbee, &packet);
        }
        is_blocked(List::Boards, &backup_request(BASE, ID));
    }

    #[test]
    fn only_exact_topics_are_listened_to() {
        let ask = |filter: &str| Packet::Subscribe(vec![filter.into()]);
        for filter in [
            ZIGBEE_STATES,
            "ev/zigbee/bridge/info",
            "zigbee2mqtt/bridge/health",
            "zigbee2mqtt/kapı/pano 1",
            "zigbee2mqtt/kapı/pano 1/availability",
        ] {
            assert_eq!(List::Zigbee.check(&ask(filter)), Ok(()), "{filter}");
        }
        for filter in [
            "",
            "#",
            "+/#",
            "zigbee2mqtt/#",
            "zigbee2mqtt/+",
            "zigbee2mqtt/bridge/#",
            "zigbee2mqtt/bridge/logging",
            // These carry program code.
            "zigbee2mqtt/bridge/converters",
            "zigbee2mqtt/bridge/extensions",
            "zigbee2mqtt/bridge/definitions",
            "zigbee2mqtt/bridge/response/backup",
            "+/bridge/info",
            "+/+/bridge/state",
            "a/bridge/bridge/info",
            "bridge/info",
            "zigbee2mqtt",
            "$SYS/broker",
            "zigbee2mqtt/a\nb",
        ] {
            is_blocked(List::Zigbee, &ask(filter));
        }
        let list = List::ZigbeeBackup(BASE);
        for tail in ["bridge/state", BACKUP_ANSWER] {
            assert_eq!(list.check(&ask(&format!("{BASE}/{tail}"))), Ok(()));
            is_blocked(list, &ask(&format!("zigbee2mqtt/{tail}")));
        }
        is_blocked(list, &ask("ev/zigbee/bridge/info"));
        is_blocked(list, &ask("ev/zigbee/#"));
    }
}
