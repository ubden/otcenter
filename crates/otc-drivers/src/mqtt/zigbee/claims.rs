//! Installations that a search meets, and the devices behind them.

use std::collections::{BTreeMap, HashMap, HashSet};

use otc_core::Endpoint;

use super::{
    super::{
        permit::{ZIGBEE_STATES, is_base_topic},
        search::{Claim, Kind},
    },
    member::{Member, Members},
    wire::{Info, ieee, reach},
};

/// Installations that one search asks about.
const MAX_BASES: usize = 8;

#[derive(Default)]
pub struct Claims {
    bases: BTreeMap<String, Base>,
    /// There was more than a search keeps.
    pub cut: bool,
}

#[derive(Default)]
struct Base {
    info: Option<Info>,
    members: Option<Members>,
}

/// Where installations are looked for. One with several levels in its base topic is only
/// found if a person gives that topic.
pub fn places(ep: &Endpoint) -> Vec<String> {
    let given = ep.options.get("base_topic").map_or("", |v| v.trim());
    let mut all = vec![ZIGBEE_STATES.to_owned()];
    if given.contains('/') && is_base_topic(given) {
        all.push(format!("{given}/bridge/state"));
    }
    all
}

impl Claims {
    /// Returns the topics to ask for next. Other programs may write to `bridge/state` too,
    /// so an installation counts only when it has described itself.
    pub fn hear(&mut self, topic: &str, payload: &[u8]) -> Vec<String> {
        let Some((base, what)) = topic.rsplit_once("/bridge/") else {
            return Vec::new();
        };
        match (what, self.bases.get_mut(base)) {
            ("state", None) if reach(payload).is_some() && is_base_topic(base) => {
                if self.bases.len() >= MAX_BASES {
                    self.cut = true;
                    return Vec::new();
                }
                self.bases.insert(base.to_owned(), Base::default());
                return ["info", "devices"]
                    .map(|what| format!("{base}/bridge/{what}"))
                    .to_vec();
            }
            ("info", Some(known)) => known.info = Info::of(payload).or(known.info.take()),
            ("devices", Some(known)) => {
                if let Some(members) = Members::of(payload) {
                    self.cut |= members.cut;
                    known.members = Some(members);
                }
            }
            _ => {}
        }
        Vec::new()
    }

    /// Every installation is followed by its devices. The addresses are those of all sticks
    /// and devices, by which other announcements of the same devices are recognised.
    ///
    /// A device can stand behind two base topics: behind the old one after a change, or
    /// behind that of a stranger who copied the list. Nothing here shows which one is right,
    /// so both are named with their topic and a person chooses.
    pub fn all(mut self) -> (Vec<Claim>, HashSet<String>) {
        self.bases.retain(|_, found| found.info.is_some());
        let mut homes: HashMap<String, usize> = HashMap::new();
        let members = self.bases.values().flat_map(|found| &found.members);
        for ieee in members.flat_map(|m| m.all.keys()) {
            *homes.entry(ieee.clone()).or_default() += 1;
        }
        let mut claims = Vec::new();
        let mut addresses: HashSet<String> = homes.keys().cloned().collect();
        for (base, found) in self.bases {
            if let Some(info) = found.info {
                addresses.extend(info.coordinator.ieee.clone());
                claims.push(installation(&base, info));
            }
            for (ieee, member) in found.members.into_iter().flat_map(|m| m.all) {
                let mut claim = device(&base, &member);
                if homes.get(&ieee).is_some_and(|n| *n > 1) {
                    claim.name = format!("{} ({base})", claim.name);
                }
                claims.push(claim);
            }
        }
        (claims, addresses)
    }
}

/// The IEEE address at the end of an id such as `zigbee2mqtt_0x00158d0001020304`.
pub fn address_in(id: &str) -> Option<String> {
    ieee(id.get(id.len().checked_sub("0x".len() + 16)?..)?)
}

fn installation(base: &str, info: Info) -> Claim {
    Claim {
        name: base.into(),
        model: info.coordinator.kind,
        version: info.version,
        driver: Some("zigbee2mqtt".into()),
        options: BTreeMap::from([("base_topic".into(), base.into())]),
        id: base.into(),
        ..Claim::new(Kind::Zigbee2mqtt, "")
    }
}

fn device(base: &str, member: &Member) -> Claim {
    let readable = member.topic(base).is_ok();
    let options = [("base_topic", base), ("device", &member.ieee)];
    Claim {
        name: member.shown_name(),
        maker: member.maker.clone().unwrap_or_default(),
        model: member.model.clone().unwrap_or_default(),
        version: member.software.clone().unwrap_or_default(),
        driver: readable.then(|| "zigbee-device".into()),
        options: match readable {
            true => options.map(|(k, v)| (k.into(), v.into())).into(),
            false => BTreeMap::new(),
        },
        // Not cut to a length, so two installations never share an id.
        id: format!("{} {base}", member.ieee),
        ..Claim::new(Kind::ZigbeeDevice, "")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INFO: &[u8] = br#"{"version":"2.14.4","coordinator":{"type":"zStack3x0"}}"#;

    #[test]
    fn a_word_like_online_is_not_yet_an_installation() {
        let mut claims = Claims::default();
        assert!(claims.hear("z/bridge/state", b"on").is_empty());
        assert!(claims.hear("z/bridge/info", INFO).is_empty());
        assert_eq!(
            claims.hear("z/bridge/state", b"online"),
            ["z/bridge/info", "z/bridge/devices"]
        );
        // Asked for only once.
        assert!(claims.hear("z/bridge/state", b"offline").is_empty());
        claims.hear("other/bridge/state", b"online");
        claims.hear("other/bridge/info", br#"{"version":5}"#);
        claims.hear("z/bridge/info", INFO);
        claims.hear("z/bridge/info", b"");
        let (all, addresses) = claims.all();
        assert_eq!(all.len(), 1);
        assert_eq!((&*all[0].name, &*all[0].model), ("z", "zStack3x0"));
        assert!(addresses.is_empty());
    }

    /// Somebody who may write copies the list to a topic that comes first in the alphabet.
    #[test]
    fn a_copied_list_does_not_take_the_devices_away() {
        const DEVICES: &[u8] = br#"[{"ieee_address":"0x00158d0001020304","friendly_name":"su"}]"#;
        let long = |end: &str| "a".repeat(90) + end;
        let mut claims = Claims::default();
        for base in ["zigbee2mqtt", &long("1"), &long("2")] {
            claims.hear(&format!("{base}/bridge/state"), b"online");
            claims.hear(&format!("{base}/bridge/info"), INFO);
            claims.hear(&format!("{base}/bridge/devices"), DEVICES);
        }
        let (all, addresses) = claims.all();
        assert_eq!((all.len(), addresses.len()), (6, 1));
        let ids: HashSet<&str> = all.iter().map(|c| &*c.id).collect();
        assert_eq!(ids.len(), 6);
        for claim in all.iter().filter(|c| c.kind == Kind::ZigbeeDevice) {
            assert_eq!(claim.name, format!("su ({})", claim.options["base_topic"]));
        }
    }

    #[test]
    fn a_crowd_of_installations_is_cut() {
        let mut claims = Claims::default();
        for i in 0..MAX_BASES {
            let topic = format!("z{i}/bridge/state");
            assert_eq!(claims.hear(&topic, b"online").len(), 2);
        }
        assert!(claims.hear("z/bridge/state", b"online").is_empty());
        assert!(claims.cut);
    }

    #[test]
    fn addresses_are_found_at_the_end_of_an_id() {
        let known = Some("0x00158d0001020304".to_owned());
        assert_eq!(address_in("zigbee2mqtt_0x00158d0001020304"), known);
        assert_eq!(address_in("0x00158D0001020304"), known);
        assert_eq!(address_in("0x00158d0001020304_x"), None);
        assert_eq!(address_in("şşşşşşşşşşşşş"), None);
        assert_eq!(address_in(""), None);
    }

    #[test]
    fn only_a_usable_topic_is_listened_to() {
        let of = |base: &str| places(&Endpoint::new("x").with_option("base_topic", base));
        assert_eq!(of("ev/zigbee"), [ZIGBEE_STATES, "ev/zigbee/bridge/state"]);
        for base in ["", "zigbee2mqtt", "#", "a/#", "a//b", "/a"] {
            assert_eq!(of(base), [ZIGBEE_STATES], "{base}");
        }
    }
}
