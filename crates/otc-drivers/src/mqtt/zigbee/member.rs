//! The list of devices, `bridge/devices`. It can be many megabytes long and anybody who may
//! write to the broker can change it, so one device after the other is read and a wrong one
//! is left out.

use std::{collections::BTreeMap, fmt};

use otc_core::Identity;
use serde::{
    Deserializer,
    de::{SeqAccess, Visitor},
};
use serde_json::Value;

use super::{
    super::{
        permit::{MAX_TOPIC, is_zigbee_name},
        text::{clean, is_visible},
    },
    wire::{ieee, some},
};

/// More than one stick can carry. The rest of a longer list is not looked at.
pub const MAX_MEMBERS: usize = 500;
/// Values of one device.
const MAX_EXPOSES: usize = 128;
/// Only lights and thermostats have values inside others.
const MAX_DEPTH: usize = 4;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Members {
    /// By IEEE address, without the coordinator.
    pub all: BTreeMap<String, Member>,
    /// The list was longer than [`MAX_MEMBERS`].
    pub cut: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Member {
    pub ieee: String,
    /// Exactly as given, because it is part of the topic.
    name: String,
    /// `Router`, `EndDevice` …
    kind: Option<String>,
    pub maker: Option<String>,
    pub model: Option<String>,
    description: Option<String>,
    pub software: Option<String>,
    date_code: Option<String>,
    power: Option<String>,
    network_address: Option<u64>,
    pub supported: bool,
    pub disabled: bool,
    pub interview: Interview,
    pub exposes: Vec<Expose>,
}

/// How far Zigbee2MQTT is with getting to know a device.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Interview {
    #[default]
    Done,
    Open,
    Failed,
}

/// One value of a device.
#[derive(Debug, Clone, PartialEq)]
pub struct Expose {
    /// Where the value stands in the messages.
    pub property: String,
    /// What it is; the same for every channel of a relay.
    pub name: String,
    pub label: String,
    pub writable: bool,
    /// Part of a switch or a light.
    pub switches: bool,
    pub kind: Kind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Number {
        unit: String,
    },
    /// The words for on and off, where they are words.
    Binary {
        on: Option<String>,
        off: Option<String>,
    },
}

/// Why a device cannot be listened to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadName {
    Reserved,
    TooLong,
}

impl Members {
    pub fn of(payload: &[u8]) -> Option<Self> {
        let mut list = serde_json::Deserializer::from_slice(payload);
        let members = list.deserialize_seq(OneByOne).ok()?;
        list.end().ok()?;
        Some(members)
    }
}

struct OneByOne;

impl<'de> Visitor<'de> for OneByOne {
    type Value = Members;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a list of devices")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut list: A) -> Result<Members, A::Error> {
        let mut members = Members::default();
        while let Some(value) = list.next_element::<Value>()? {
            let Some(member) = Member::of(&value) else {
                continue;
            };
            if members.all.len() >= MAX_MEMBERS {
                members.cut = true;
            } else {
                members.all.insert(member.ieee.clone(), member);
            }
        }
        Ok(members)
    }
}

impl Member {
    /// `None` for the coordinator and for anything without an address.
    fn of(value: &Value) -> Option<Self> {
        let text = |name: &str| some(value.get(name)?.as_str()?, 80);
        let flag = |name: &str| value.get(name).and_then(Value::as_bool);
        let definition = |name: &str| some(value.get("definition")?.get(name)?.as_str()?, 80);
        let kind = text("type");
        if kind.as_deref() == Some("Coordinator") {
            return None;
        }
        let interview = match value.get("interview_state").and_then(Value::as_str) {
            Some("SUCCESSFUL") => Interview::Done,
            Some("FAILED") => Interview::Failed,
            Some(_) => Interview::Open,
            // Before 2.3 there were only these two.
            None if flag("interviewing") == Some(true) => Interview::Open,
            None if flag("interview_completed") == Some(false) => Interview::Failed,
            None => Interview::Done,
        };
        let mut exposes = Vec::new();
        if let Some(list) = value.get("definition").and_then(|d| d.get("exposes")) {
            collect(list, false, MAX_DEPTH, &mut exposes);
        }
        Some(Self {
            ieee: ieee(value.get("ieee_address")?.as_str()?)?,
            name: value.get("friendly_name")?.as_str()?.to_owned(),
            kind,
            maker: definition("vendor").or_else(|| text("manufacturer")),
            model: definition("model"),
            description: definition("description").or_else(|| text("model_id")),
            software: text("software_build_id"),
            date_code: text("date_code"),
            power: text("power_source"),
            network_address: value.get("network_address").and_then(Value::as_u64),
            supported: flag("supported") != Some(false),
            disabled: flag("disabled") == Some(true),
            interview,
            exposes,
        })
    }

    /// The name as a person may see it.
    pub fn shown_name(&self) -> String {
        some(&self.name, 80).unwrap_or_else(|| self.ieee.clone())
    }

    /// The topic of its values, below the base topic.
    pub fn topic(&self, base: &str) -> Result<String, BadName> {
        if !is_zigbee_name(&self.name) {
            // The length is part of that rule as well.
            let long = self.name.len() > MAX_TOPIC;
            return Err(if long {
                BadName::TooLong
            } else {
                BadName::Reserved
            });
        }
        let topic = format!("{base}/{}", self.name);
        if topic.len() + "/availability".len() > MAX_TOPIC {
            return Err(BadName::TooLong);
        }
        Ok(topic)
    }

    pub fn identity(&self) -> Identity {
        let extra = [
            ("type", self.kind.clone()),
            (
                "network_address",
                self.network_address.map(|n| n.to_string()),
            ),
            ("power_source", self.power.clone()),
            ("date_code", self.date_code.clone()),
        ];
        Identity {
            vendor: self.maker.clone(),
            model: self.description.clone(),
            order_code: self.model.clone(),
            serial: Some(self.ieee.clone()),
            firmware: self.software.clone(),
            hardware: None,
            name: Some(self.shown_name()),
            extra: extra
                .into_iter()
                .filter_map(|(key, value)| Some((key.to_owned(), value?)))
                .collect(),
        }
    }
}

fn collect(list: &Value, switches: bool, depth: usize, out: &mut Vec<Expose>) {
    let Some(list) = list.as_array().filter(|_| depth > 0) else {
        return;
    };
    for value in list {
        let text = |name: &str| value.get(name).and_then(Value::as_str);
        let kind = match text("type") {
            Some("numeric") => Kind::Number {
                unit: clean(text("unit").unwrap_or_default(), 12),
            },
            Some("binary") => Kind::Binary {
                on: text("value_on").map(str::to_owned),
                off: text("value_off").map(str::to_owned),
            },
            // The value of the others is a text or a list.
            Some("composite" | "list" | "enum" | "text") => continue,
            group => {
                if let Some(features) = value.get("features") {
                    let switches = matches!(group, Some("switch" | "light"));
                    collect(features, switches, depth - 1, out);
                }
                continue;
            }
        };
        let access = value.get("access").and_then(Value::as_u64).unwrap_or(0);
        let is_setting = text("category") == Some("config");
        let (Some(property), Some(name)) = (text("property"), text("name")) else {
            continue;
        };
        if out.len() >= MAX_EXPOSES || access & 1 == 0 || is_setting || !is_property(property) {
            continue;
        }
        out.push(Expose {
            property: property.into(),
            name: clean(name, 64),
            label: some(text("label").unwrap_or(name), 64).unwrap_or_else(|| property.into()),
            writable: access & 2 != 0,
            switches,
            kind,
        });
    }
}

fn is_property(text: &str) -> bool {
    (1..=64).contains(&text.len()) && text.chars().all(|c| is_visible(c) && !c.is_whitespace())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn one(value: Value) -> Option<Member> {
        let list = Members::of(json!([value]).to_string().as_bytes()).unwrap();
        list.all.into_values().next()
    }

    fn named(name: &str) -> Member {
        one(json!({ "ieee_address": "0x00158d0001020304", "friendly_name": name })).unwrap()
    }

    #[test]
    fn a_wrong_entry_does_not_spoil_the_others() {
        let list = json!([
            5, null, [], {}, "x",
            { "ieee_address": 7, "friendly_name": "a" },
            { "ieee_address": "0x12", "friendly_name": "a" },
            { "ieee_address": "0x00124b0012345678", "type": "Coordinator", "friendly_name": "Coordinator" },
            { "ieee_address": "0x00158D0001020304", "friendly_name": "a", "definition": 5,
              "supported": "x", "power_source": [], "interview_state": 9 },
        ]);
        let members = Members::of(list.to_string().as_bytes()).unwrap();
        let names: Vec<_> = members.all.into_iter().collect();
        assert_eq!(names.len(), 1);
        assert_eq!(names[0].0, "0x00158d0001020304");
        assert!(names[0].1.exposes.is_empty() && names[0].1.supported);
        for text in ["", "{}", "[{}", "[] []", "[1,]"] {
            assert_eq!(Members::of(text.as_bytes()), None, "{text}");
        }
    }

    #[test]
    fn a_long_list_is_cut() {
        let one = |i: usize| json!({ "ieee_address": format!("0x{i:016x}"), "friendly_name": "a" });
        let list: Vec<Value> = (0..MAX_MEMBERS + 1).map(one).collect();
        let members = Members::of(json!(list).to_string().as_bytes()).unwrap();
        assert_eq!((members.all.len(), members.cut), (MAX_MEMBERS, true));
    }

    #[test]
    fn names_that_would_widen_or_miss_the_topic_are_refused() {
        for name in [
            "kapı/pano 1",
            "Kapı_Sensörü",
            "0x00158d0001020304",
            "7",
            "a$b",
        ] {
            assert_eq!(named(name).topic("z/b"), Ok(format!("z/b/{name}")));
        }
        for name in [
            "",
            "/a",
            "a/",
            "a/1",
            "a+",
            "#",
            "a\u{0}b",
            "a\nb",
            "bridge",
            "bridge/info",
            "kat/bridge/x",
        ] {
            assert_eq!(named(name).topic("z"), Err(BadName::Reserved), "{name:?}");
        }
        for name in ["ğ".repeat(120), "ğ".repeat(5000)] {
            assert_eq!(named(&name).topic("zigbee2mqtt"), Err(BadName::TooLong));
        }
        assert_eq!(named("a\u{202e}\nb").shown_name(), "ab");
        assert_eq!(named("\u{0}").shown_name(), "0x00158d0001020304");
    }

    #[test]
    fn old_releases_tell_the_interview_in_two_fields() {
        let of = |more: Value| {
            let mut all = json!({ "ieee_address": "0x00158d0001020304", "friendly_name": "a" });
            all.as_object_mut()
                .unwrap()
                .extend(more.as_object().unwrap().clone());
            one(all).unwrap().interview
        };
        assert_eq!(
            of(json!({ "interview_state": "PENDING", "interview_completed": true })),
            Interview::Open
        );
        assert_eq!(
            of(json!({ "interview_state": "FAILED" })),
            Interview::Failed
        );
        assert_eq!(
            of(json!({ "interviewing": true, "interview_completed": false })),
            Interview::Open
        );
        assert_eq!(
            of(json!({ "interviewing": false, "interview_completed": false })),
            Interview::Failed
        );
        assert_eq!(
            of(json!({ "interviewing": false, "interview_completed": true })),
            Interview::Done
        );
        assert_eq!(of(json!({})), Interview::Done);
    }

    #[test]
    fn only_published_values_that_are_no_settings_are_taken() {
        let value = |more: Value| {
            let mut all = json!({ "type": "binary", "name": "n", "property": "n", "access": 1 });
            all.as_object_mut()
                .unwrap()
                .extend(more.as_object().unwrap().clone());
            all
        };
        let mut deep = json!([value(json!({ "property": "deep" }))]);
        for _ in 0..20 {
            deep = json!([{ "type": "climate", "features": deep }]);
        }
        let member = json!({
            "ieee_address": "0x00158d0001020304", "friendly_name": "a",
            "definition": { "exposes": [
                value(json!({ "access": 2, "property": "write_only" })),
                value(json!({ "category": "config", "property": "led" })),
                value(json!({ "property": "two words" })),
                value(json!({ "property": 5 })),
                value(json!({ "type": "enum" })),
                { "type": "composite", "property": "color", "features": [value(json!({}))] },
                { "type": "switch", "features": [value(json!({ "name": "state", "property": "state_l1", "access": 7 }))] },
                { "features": deep },
                7,
            ] },
        });
        let exposes = one(member).unwrap().exposes;
        let properties: Vec<_> = exposes.iter().map(|e| &*e.property).collect();
        assert_eq!(properties, ["state_l1"]);
        assert!(exposes[0].switches && exposes[0].writable);
    }
}
