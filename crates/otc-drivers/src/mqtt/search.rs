//! Listens where devices announce themselves. What comes out are claims: anybody who may
//! write to the broker can announce anything.

use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    time::Duration,
};

use otc_core::{DriverError, DriverResult, Endpoint};
use rumqttc::{AsyncClient, Event, EventLoop, Packet as Incoming, SubscribeReasonCode};
use serde::Serialize;
use serde_json::{Map, Value};
use tokio::time::{Instant, timeout_at};
use ts_rs::TS;

use super::{
    hub::{Hub, MAX_PAYLOAD, send},
    node,
    permit::{ANNOUNCEMENTS, Packet, is_node_name},
    settings::Settings,
    tasmota::FULL_TOPIC,
    text::clean,
    trouble::{Fault, Trouble, Why},
};

const LONGEST: Duration = Duration::from_secs(30);
const MAX_CLAIMS: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, rename = "ClaimKind")]
pub enum Kind {
    /// A board with our own library.
    Node,
    Tasmota,
    ShellyGen1,
    /// Second generation and later.
    ShellyGen2,
    /// Announced for Home Assistant, for example by ESPHome or Zigbee2MQTT.
    HomeAssistant,
}

/// One device, as it describes itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Claim {
    pub kind: Kind,
    /// Stays the same from one search to the next.
    pub id: String,
    pub name: String,
    pub maker: String,
    pub model: String,
    pub version: String,
    /// Of the device itself, not of the broker. Often unknown.
    pub address: String,
    /// The driver that can read it through this broker, with the options it needs.
    pub driver: Option<String>,
    pub options: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Found {
    pub claims: Vec<Claim>,
    /// There was more than a search keeps.
    pub truncated: bool,
    /// Topics this account may not listen to.
    pub closed: Vec<String>,
}

/// Listens for `listen`, at most 30 seconds, and sends nothing but the subscription.
/// Call it when a person asks for it: it signs in even if the account was refused before.
pub async fn search(ep: &Endpoint, listen: Duration) -> DriverResult<Found> {
    let settings = Settings::of(ep)?;
    let trouble = |why| {
        DriverError::from(Fault::Broker(Trouble {
            broker: settings.address(),
            why,
        }))
    };
    let connected = Instant::now() + ep.timeout;
    match timeout_at(connected, settings.is_known_host()).await {
        Ok(true) => {}
        Ok(false) => return Err(trouble(Why::NoSuchHost)),
        Err(_) => return Err(trouble(Why::Silent)),
    }
    let (client, events) = settings.client().map_err(|e| trouble(Why::of_tls(&e)))?;
    let filters: Vec<String> = ANNOUNCEMENTS.map(String::from).to_vec();
    let mut ear = Ear {
        events,
        claims: HashMap::new(),
        found: Found::default(),
        filters: filters.clone(),
        ready: false,
    };
    let lost = |ending: Option<Why>| ending.map_or(DriverError::Auth, trouble);

    match timeout_at(connected, ear.until_connected()).await {
        Err(_) => return Err(trouble(Why::Silent)),
        Ok(Err(e)) => return Err(lost(e)),
        Ok(Ok(())) => Hub::forget_refusal(&settings),
    }
    send(&client, Packet::Subscribe(filters)).await?;
    let until = Instant::now() + listen.min(LONGEST);
    // A broker that breaks off in the middle spoils the search, so it is reported.
    if let Ok(e) = timeout_at(until, ear.listen()).await {
        return Err(lost(e));
    }
    goodbye(&client, &mut ear.events).await;
    ear.result()
        .ok_or_else(|| trouble(Why::Silent))
        .and_then(|found| {
            if found.closed.len() == ANNOUNCEMENTS.len() {
                return Err(DriverError::Protected(
                    "the MQTT broker does not let this account listen to announcements".into(),
                ));
            }
            Ok(found)
        })
}

async fn goodbye(client: &AsyncClient, events: &mut EventLoop) {
    if client.disconnect_now().await.is_ok() {
        let until = Instant::now() + Duration::from_millis(500);
        while let Ok(Ok(_)) = timeout_at(until, events.poll()).await {}
    }
}

struct Ear {
    events: EventLoop,
    claims: HashMap<(Kind, String), Claim>,
    found: Found,
    filters: Vec<String>,
    /// The broker has confirmed the subscription.
    ready: bool,
}

impl Ear {
    async fn until_connected(&mut self) -> Result<(), Option<Why>> {
        loop {
            match self.events.poll().await {
                Ok(Event::Incoming(Incoming::ConnAck(_))) => return Ok(()),
                Ok(_) => {}
                Err(e) => return Err(Why::of(&e)),
            }
        }
    }

    /// Returns only when the connection is lost.
    async fn listen(&mut self) -> Option<Why> {
        loop {
            match self.events.poll().await {
                Ok(Event::Incoming(Incoming::Publish(p))) => {
                    if let Ok(topic) = std::str::from_utf8(&p.topic)
                        && p.payload.len() <= MAX_PAYLOAD
                        && let Some(claim) = recognise(topic, &p.payload)
                    {
                        self.note(claim);
                    }
                }
                Ok(Event::Incoming(Incoming::SubAck(ack))) => {
                    self.ready = true;
                    let refused = self
                        .filters
                        .iter()
                        .zip(&ack.return_codes)
                        .filter(|(_, code)| !matches!(code, SubscribeReasonCode::Success(_)));
                    self.found.closed = refused.map(|(f, _)| f.clone()).collect();
                }
                Ok(_) => {}
                Err(e) => return Why::of(&e),
            }
        }
    }

    /// Several messages may speak of one device; each fills what the others left open.
    fn note(&mut self, new: Claim) {
        let key = (new.kind, new.id.clone());
        if !self.claims.contains_key(&key) && self.claims.len() >= MAX_CLAIMS {
            self.found.truncated = true;
            return;
        }
        let Some(old) = self.claims.get_mut(&key) else {
            self.claims.insert(key, new);
            return;
        };
        for (old, new) in [
            (&mut old.name, new.name),
            (&mut old.maker, new.maker),
            (&mut old.model, new.model),
            (&mut old.version, new.version),
            (&mut old.address, new.address),
        ] {
            if old.is_empty() {
                *old = new;
            }
        }
    }

    fn result(mut self) -> Option<Found> {
        self.found.claims = self.claims.into_values().collect();
        self.found
            .claims
            .sort_by(|a, b| (a.kind, &a.name, &a.id).cmp(&(b.kind, &b.name, &b.id)));
        self.ready.then_some(self.found)
    }
}

impl Claim {
    fn new(kind: Kind, id: &str) -> Self {
        Self {
            kind,
            id: clean(id, 80),
            name: String::new(),
            maker: String::new(),
            model: String::new(),
            version: String::new(),
            address: String::new(),
            driver: None,
            options: BTreeMap::new(),
        }
    }
}

/// Text of the first of several names a field may have.
fn text(o: &Map<String, Value>, names: &[&str]) -> String {
    let found = names.iter().find_map(|n| o.get(*n)?.as_str());
    clean(found.unwrap_or_default(), 60)
}

/// Only an address, never a link that somebody could be led to.
fn address(text: &str) -> String {
    let ip = text.parse::<std::net::IpAddr>().ok();
    ip.filter(|ip| !ip.is_unspecified())
        .map(|ip| ip.to_string())
        .unwrap_or_default()
}

fn recognise(topic: &str, payload: &[u8]) -> Option<Claim> {
    let levels: Vec<&str> = topic.split('/').collect();
    let object = || serde_json::from_slice::<Map<String, Value>>(payload).ok();
    match levels.as_slice() {
        ["otc", "v1", name, "status"] => own_board(name, payload),
        ["tasmota", "discovery", _, "config"] => tasmota_board(&object()?),
        ["shellies", "announce"] => {
            let o = object()?;
            let id = text(&o, &["id"]);
            Some(Claim {
                name: id.clone(),
                maker: "Shelly".into(),
                model: text(&o, &["model"]),
                version: text(&o, &["fw_ver"]),
                address: address(&text(&o, &["ip"])),
                ..Claim::new(Kind::ShellyGen1, Some(&id).filter(|i| !i.is_empty())?)
            })
        }
        ["shellies", id, "online"] => online(payload).then(|| Claim {
            name: clean(id, 60),
            maker: "Shelly".into(),
            ..Claim::new(Kind::ShellyGen1, id)
        }),
        [id, "online"] if online(payload) => shelly_model(id).map(|model| Claim {
            name: clean(id, 60),
            maker: "Shelly".into(),
            model: model.into(),
            ..Claim::new(Kind::ShellyGen2, id)
        }),
        ["homeassistant", .., "config"] => home_assistant(&object()?),
        _ => None,
    }
}

fn online(payload: &[u8]) -> bool {
    payload == b"true"
}

/// `shellypro4pm-f008d1d8b8b8` is a Shelly; anything else under `<name>/online` may be
/// whatever it likes.
fn shelly_model(id: &str) -> Option<&str> {
    let (model, mac) = id.split_once('-')?;
    let known = model.len() <= 40
        && model.starts_with("shelly")
        && model.bytes().all(|b| b.is_ascii_alphanumeric())
        && mac.len() == 12
        && mac.bytes().all(|b| b.is_ascii_hexdigit());
    known.then_some(model)
}

fn own_board(name: &str, payload: &[u8]) -> Option<Claim> {
    let status = node::status(payload).filter(|_| is_node_name(name))?;
    // The will has no details, but it still tells that there is such a board.
    let text = |t: &Option<String>| clean(t.as_deref().unwrap_or_default(), 60);
    Some(Claim {
        name: name.into(),
        model: text(&status.chip),
        version: text(&status.version),
        address: address(&text(&status.ip)),
        driver: Some("otc-node".into()),
        options: BTreeMap::from([("device".into(), name.into())]),
        ..Claim::new(Kind::Node, name)
    })
}

fn tasmota_board(o: &Map<String, Value>) -> Option<Claim> {
    let topic = o.get("t")?.as_str()?;
    let full = o.get("ft").and_then(Value::as_str).unwrap_or(FULL_TOPIC);
    let mut options = BTreeMap::from([("device".to_owned(), topic.to_owned())]);
    if full != FULL_TOPIC {
        options.insert("full_topic".into(), full.into());
    }
    // The driver knows the prefixes a board has from the factory, and only names it can
    // turn into topics.
    let usual = o
        .get("tp")
        .is_none_or(|tp| *tp == serde_json::json!(["cmnd", "stat", "tele"]));
    let readable = usual && super::tasmota::is_readable(&options);
    let mac = text(o, &["mac"]);
    Some(Claim {
        name: text(o, &["dn", "hn"]),
        maker: "Tasmota".into(),
        model: text(o, &["md"]),
        version: text(o, &["sw"]),
        address: address(&text(o, &["ip"])),
        driver: readable.then(|| "tasmota-mqtt".into()),
        options: if readable { options } else { BTreeMap::new() },
        ..Claim::new(Kind::Tasmota, if mac.is_empty() { topic } else { &mac })
    })
}

fn home_assistant(o: &Map<String, Value>) -> Option<Claim> {
    let device = ["device", "dev"].iter().find_map(|n| o.get(*n))?;
    let device = device.as_object()?;
    let ids = ["identifiers", "ids"].iter().find_map(|n| device.get(*n));
    let first = |v: &Value| match v {
        Value::Array(all) => {
            // The order may differ between the messages of one device.
            let all: BTreeSet<&str> = all.iter().filter_map(Value::as_str).collect();
            all.first().map(|s| s.to_string())
        }
        Value::String(one) => Some(one.clone()),
        _ => None,
    };
    let name = text(device, &["name"]);
    let id = ids
        .and_then(first)
        .or_else(|| connection(device))
        .unwrap_or_else(|| name.clone());
    if clean(&id, 80).is_empty() {
        return None;
    }
    let link = text(device, &["configuration_url", "cu"]);
    let host = link
        .split_once("://")
        .and_then(|(_, rest)| rest.split(['/', ':']).next())
        .unwrap_or_default();
    Some(Claim {
        name,
        maker: text(device, &["manufacturer", "mf"]),
        model: text(device, &["model", "mdl"]),
        version: text(device, &["sw_version", "sw"]),
        address: address(host),
        ..Claim::new(Kind::HomeAssistant, &id)
    })
}

/// `[["mac", "AA:BB:…"]]`
fn connection(device: &Map<String, Value>) -> Option<String> {
    let all = ["connections", "cns"].iter().find_map(|n| device.get(*n))?;
    Some(all.get(0)?.get(1)?.as_str()?.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn announcements_of_every_maker() {
        let claim = |topic: &str, payload: &str| recognise(topic, payload.as_bytes());
        let node = claim(
            "otc/v1/dolum-1/status",
            r#"{"v":1,"online":true,"chip":"esp32s3","version":"1.4.0","ip":"10.0.4.17"}"#,
        )
        .unwrap();
        assert_eq!(
            (node.kind, node.address.as_str()),
            (Kind::Node, "10.0.4.17")
        );
        assert_eq!(node.options["device"], "dolum-1");

        let gen1 = claim(
            "shellies/announce",
            r#"{"id":"shelly1-AABBCC","model":"SHSW-1","mac":"AABBCC","ip":"10.0.0.9","fw_ver":"v1.14"}"#,
        )
        .unwrap();
        assert_eq!((gen1.kind, gen1.driver), (Kind::ShellyGen1, None));
        assert_eq!(gen1.version, "v1.14");

        let gen2 = claim("shellypro4pm-f008d1d8b8b8/online", "true").unwrap();
        assert_eq!(
            (gen2.kind, gen2.model.as_str()),
            (Kind::ShellyGen2, "shellypro4pm")
        );
        assert_eq!(claim("shellypro4pm-f008d1d8b8b8/online", "false"), None);
        assert_eq!(claim("doorbell/online", "true"), None);

        let ha = claim(
            "homeassistant/sensor/depo/sicaklik/config",
            r#"{"dev":{"ids":["b","a"],"name":"Depo","mf":"Espressif","mdl":"esp32dev",
                "sw":"2026.12.3 (ESPHome)","cu":"http://10.0.4.40:80/x"}}"#,
        )
        .unwrap();
        assert_eq!((ha.id.as_str(), ha.name.as_str()), ("a", "Depo"));
        assert_eq!(
            (ha.maker.as_str(), ha.address.as_str()),
            ("Espressif", "10.0.4.40")
        );
    }

    #[test]
    fn a_strange_tasmota_is_shown_but_not_offered() {
        let of = |more: &str| {
            let text = format!(
                r#"{{"ip":"10.0.0.5","dn":"Pompa","mac":"5CCF7F112233","md":"Sonoff Basic","sw":"16.1.0"{more}}}"#
            );
            recognise("tasmota/discovery/5CCF7F112233/config", text.as_bytes())
        };
        let usual = of(r#","t":"pompa","ft":"%prefix%/%topic%/","tp":["cmnd","stat","tele"]"#);
        let usual = usual.unwrap();
        assert_eq!(usual.driver.as_deref(), Some("tasmota-mqtt"));
        assert_eq!(usual.options.len(), 1);
        for strange in [
            r#","t":"pompa","tp":["komut","stat","tele"]"#,
            r#","t":"+/#""#,
            r#","t":"tasmotas""#,
            r#","t":"pompa","ft":"%prefix%/%hostname%/""#,
            r#","t":"pompa","ft":"%prefix%-%topic%/""#,
        ] {
            let claim = of(strange).unwrap();
            assert!(
                claim.driver.is_none() && claim.options.is_empty(),
                "{strange}"
            );
        }
    }

    #[test]
    fn nonsense_is_no_device() {
        for (topic, payload) in [
            ("otc/v1/dolum-1/status", "{}"),
            ("otc/v1/DOLUM/status", r#"{"v":1,"online":true}"#),
            ("homeassistant/a/b/config", r#"{"dev":[]}"#),
            ("homeassistant/a/b/config", r#"{"dev":{}}"#),
            ("homeassistant/a/b/config", ""),
            ("tasmota/discovery/x/config", r#"{"t":5}"#),
            ("shellies/announce", r#"{"id":""}"#),
            ("something/else", "true"),
        ] {
            assert_eq!(recognise(topic, payload.as_bytes()), None, "{topic}");
        }
        assert_eq!(address("http://evil"), "");
        assert_eq!(address("0.0.0.0"), "");
    }
}
