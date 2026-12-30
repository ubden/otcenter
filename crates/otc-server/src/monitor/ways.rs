//! What stands between OTCenter and many devices, such as an MQTT broker or an installation of
//! Zigbee2MQTT behind it: one alarm when it fails and not one for each device.

use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    sync::Arc,
};

use otc_core::{Contact, Credentials, Driver, DriverError, Endpoint, HealthReport, Route};
use otc_store::{
    Connection, Device, StoreError, StoreResult, devices, now_ms, set_setting, setting,
};
use serde::{Deserialize, Serialize};

/// Kept in the database: a way may come back while OTCenter is not running.
const STORED: &str = "lost_ways";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Way {
    /// A broker stands here with its kind of connection: `10.0.0.9:8883 (TLS)`.
    address: String,
    /// What is down at the address or behind it, although the address itself answers.
    #[serde(default)]
    part: Option<String>,
}

impl Way {
    fn name(&self) -> String {
        match &self.part {
            Some(part) => {
                // No brackets inside of brackets, and nothing said twice.
                let kind = match part.starts_with("TLS") {
                    true => "",
                    false => ", TLS",
                };
                format!("{part} ({})", self.address.replace(" (TLS)", kind))
            }
            None => self.address.clone(),
        }
    }

    fn is_on(&self, route: &Route) -> bool {
        let here = |p: &String| route.steps.contains(p) || route.behind.as_ref() == Some(p);
        route.address == self.address && self.part.as_ref().is_none_or(here)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Lost {
    way: Way,
    since: i64,
    /// Everybody whose next check has to show whether it works again.
    devices: BTreeSet<String>,
    /// Somebody has got through and nobody has failed since.
    #[serde(default)]
    proven: bool,
}

/// What a check of a device says about the way to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Seen {
    /// The address does not answer, or the named part at it is down.
    Down(Option<String>),
    /// We are connected. Whether what is behind the address works is not known yet.
    Unsure,
    Open,
    /// Nobody answered at the address. The device has an alarm of its own for that.
    Silent,
    /// Nobody was asked.
    Nothing,
}

impl Seen {
    /// Where a broker passes the question on, silence is that of the device behind it.
    pub fn by(health: &Result<HealthReport, DriverError>, is_relayed: bool) -> Self {
        use DriverError::{Auth, Precondition, Protected, Unsupported};
        match health {
            Ok(h) if h.contact == Contact::WayLost => Self::Down(h.lost.clone()),
            Ok(h) if h.unsure => Self::Unsure,
            Err(Protected(_) | Auth) => Self::Unsure,
            Err(Precondition(_) | Unsupported(_)) => Self::Nothing,
            Err(e) if e.is_transient() && !is_relayed => Self::Silent,
            _ => Self::Open,
        }
    }

    /// Whether it proves that a way which the device takes works.
    fn proves(&self, way: &Way, route: &Route) -> bool {
        // From the outside to the inside: what is reached proves everything before it.
        let place = |part: Option<&String>| match part {
            None => 0,
            Some(p) => 1 + route.steps.iter().take_while(|s| *s != p).count(),
        };
        let here = place(way.part.as_ref());
        match self {
            Self::Open => true,
            Self::Unsure => here <= route.steps.len(),
            Self::Down(part) => here < place(part.as_ref()),
            Self::Silent | Self::Nothing => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum News {
    Lost(String),
    Back(String, i64),
    /// Nobody needs it any more, so nobody will learn whether it works.
    Unused(String, i64),
}

/// The names of the ways that are lost now, as the events call them.
pub fn lost(c: &Connection) -> StoreResult<Vec<String>> {
    Ok(stored(c)?.iter().map(|l| l.way.name()).collect())
}

/// A list that cannot be read is begun anew. Otherwise no check of any device could be stored.
fn stored(c: &Connection) -> StoreResult<Vec<Lost>> {
    match setting(c, STORED) {
        Err(StoreError::Json(e)) => {
            tracing::warn!("the list of lost ways cannot be read: {e}");
            // Said once, and not after every check of every device.
            set_setting(c, STORED, &Vec::<Lost>::new())?;
            Ok(vec![])
        }
        list => Ok(list?.unwrap_or_default()),
    }
}

/// After a check of `device`.
pub fn see(c: &Connection, device: &str, seen: Seen) -> StoreResult<Vec<News>> {
    turn(c, Some((device, seen)))
}

/// After a device was removed or is reached in another way.
pub fn settle(c: &Connection) -> StoreResult<Vec<News>> {
    turn(c, None)
}

fn turn(c: &Connection, seen: Option<(&str, Seen)>) -> StoreResult<Vec<News>> {
    let mut lost = stored(c)?;
    if lost.is_empty() && !matches!(seen, Some((_, Seen::Down(_)))) {
        return Ok(vec![]);
    }
    let before = lost.clone();
    // Many devices share few drivers, and finding one means asking all of them for their names.
    let mut drivers = HashMap::new();
    let mut routes = BTreeMap::new();
    for d in devices(c)? {
        let id = d.driver.clone().unwrap_or_default();
        let driver = drivers
            .entry(id)
            .or_insert_with_key(|id| otc_drivers::by_id(id));
        if let Some(route) = driver.as_ref().and_then(|driver| route(&d, driver)) {
            routes.insert(d.id, route);
        }
    }
    let news = change(&mut lost, &routes, seen, now_ms());
    if lost != before {
        set_setting(c, STORED, &lost)?;
    }
    Ok(news)
}

/// How a monitored device is reached.
fn route(d: &Device, driver: &Arc<dyn Driver>) -> Option<Route> {
    if d.host.is_empty() {
        return None;
    }
    let mut ep = Endpoint::new(&d.host);
    ep.port = d.port;
    ep.options = d.options.clone();
    // As in `App::endpoint`, without the password, which names nothing.
    ep.credentials = d.secret_id.is_some().then(|| Credentials {
        username: d.username.clone(),
        password: String::new(),
    });
    Some(driver.route(&ep))
}

fn change(
    lost: &mut Vec<Lost>,
    routes: &BTreeMap<String, Route>,
    seen: Option<(&str, Seen)>,
    now: i64,
) -> Vec<News> {
    let mut news = vec![];
    lost.retain_mut(|l| {
        let needs = |id: &String| routes.get(id).is_some_and(|r| l.way.is_on(r));
        l.devices.retain(needs);
        // Who was not asked cannot tell, and somebody else may.
        let mut mute = None;
        if let Some((id, seen)) = &seen
            && l.devices.contains(*id)
        {
            let works = seen.proves(&l.way, &routes[*id]);
            if works || *seen == Seen::Nothing {
                l.devices.remove(*id);
                l.proven |= works;
                mute = Some(*id);
            }
        }
        if !l.devices.is_empty() {
            return true;
        }
        if !l.proven {
            let others = routes.keys().filter(|id| Some(id.as_str()) != mute);
            l.devices = others.filter(|id| needs(id)).cloned().collect();
            if !l.devices.is_empty() {
                return true;
            }
        }
        let (name, time) = (l.way.name(), now - l.since);
        news.push(match l.proven {
            true => News::Back(name, time),
            false => News::Unused(name, time),
        });
        false
    });
    if let Some((id, Seen::Down(part))) = seen
        && let Some(route) = routes.get(id)
    {
        let address = route.address.clone();
        let way = Way { address, part };
        match lost.iter_mut().find(|l| l.way == way) {
            Some(l) => {
                l.devices.insert(id.into());
                l.proven = false;
            }
            None => {
                news.push(News::Lost(way.name()));
                lost.push(Lost {
                    way,
                    since: now,
                    devices: [id.to_string()].into(),
                    proven: false,
                });
            }
        }
    }
    news
}

#[cfg(test)]
mod tests {
    use super::*;

    const BROKER: &str = "10.0.0.9:1883";
    const ACCOUNT: &str = "MQTT otc";

    fn to(address: &str, behind: Option<&str>) -> Route {
        Route {
            address: address.into(),
            steps: vec!["TLS".into(), ACCOUNT.into()],
            behind: behind.map(Into::into),
        }
    }

    /// Devices a, b and c behind one installation, and d at the broker itself.
    fn plant() -> BTreeMap<String, Route> {
        let zigbee = |id: &str| (id.to_string(), to(BROKER, Some("zigbee2mqtt")));
        let mut all: BTreeMap<_, _> = ["a", "b", "c"].map(zigbee).into();
        all.insert("d".into(), to(BROKER, None));
        all
    }

    fn part(name: &str) -> Seen {
        Seen::Down(Some(name.into()))
    }

    fn at_broker(part: &str) -> String {
        format!("{part} ({BROKER})")
    }

    #[test]
    fn a_lost_way_is_told_once_for_all_its_devices() {
        let (mut lost, all) = (vec![], plant());
        let mut see = |id: &str, seen| change(&mut lost, &all, Some((id, seen)), 1000);
        assert_eq!(see("a", Seen::Down(None)), [News::Lost(BROKER.into())]);
        assert_eq!(see("a", Seen::Down(None)), []);
        assert_eq!(see("b", Seen::Down(None)), []);
        assert_eq!(see("c", Seen::Open), []);
        assert_eq!(see("a", Seen::Open), []);
        assert_eq!(see("b", Seen::Open), [News::Back(BROKER.into(), 0)]);
        assert!(lost.is_empty());
    }

    #[test]
    fn a_way_is_back_only_when_somebody_got_through() {
        let (mut lost, all) = (vec![], plant());
        let mut see = |id: &str, seen, now| change(&mut lost, &all, Some((id, seen)), now);
        let behind = || at_broker("zigbee2mqtt");
        let broker = || BROKER.to_string();
        // The computer of both goes down: first the installation, then the broker.
        assert_eq!(see("a", part("zigbee2mqtt"), 1000), [News::Lost(behind())]);
        assert_eq!(see("a", Seen::Down(None), 2000), [News::Lost(broker())]);
        // The broker comes back alone, then nobody knows, then the installation speaks.
        assert_eq!(see("a", Seen::Unsure, 5000), [News::Back(broker(), 3000)]);
        assert_eq!(see("a", Seen::Unsure, 6000), []);
        assert_eq!(see("a", Seen::Open, 7000), [News::Back(behind(), 6000)]);
        assert!(lost.is_empty());
    }

    /// The trouble of one account must not hide that the broker fails for everybody.
    #[test]
    fn a_refused_account_is_not_the_broker() {
        let (mut lost, mut all) = (vec![], plant());
        all.get_mut("c").unwrap().steps[1] = "MQTT eski".into();
        let mut see = |id: &str, seen, now| change(&mut lost, &all, Some((id, seen)), now);
        let refused = || at_broker("MQTT eski");
        let broker = || BROKER.to_string();
        assert_eq!(see("c", part("MQTT eski"), 1000), [News::Lost(refused())]);
        assert_eq!(see("d", Seen::Open, 1000), []);
        assert_eq!(see("d", Seen::Down(None), 2000), [News::Lost(broker())]);
        assert_eq!(see("c", Seen::Down(None), 2000), []);
        assert_eq!(see("d", Seen::Open, 3000), []);
        // Whoever is refused was heard.
        let back = [News::Back(broker(), 1000)];
        assert_eq!(see("c", part("MQTT eski"), 3000), back);
        // A wrong certificate says nothing about the account.
        assert_eq!(see("c", part("TLS"), 4000), [News::Lost(at_broker("TLS"))]);
        let both = [
            News::Back(refused(), 4000),
            News::Back(at_broker("TLS"), 1000),
        ];
        assert_eq!(see("c", Seen::Unsure, 5000), both);
    }

    /// One device asks for an encrypted connection where the broker has a plain one.
    #[test]
    fn a_wrong_switch_does_not_hide_that_the_broker_fails() {
        let at = |id: &str, tls: &str| -> (String, Route) {
            let ep = Endpoint::new("10.0.0.9").with_option("device", id);
            let mut ep = ep.with_option("tls", tls);
            ep.port = Some(1883);
            (
                id.into(),
                otc_drivers::by_id("otc-node").unwrap().route(&ep),
            )
        };
        let mut lost = vec![];
        let mut all: BTreeMap<_, _> = [at("a", "on"), at("b", "off"), at("c", "off")].into();
        let mut see = |all: &BTreeMap<_, _>, id: &str, seen, now| {
            change(&mut lost, all, Some((id, seen)), now)
        };
        let (broker, wrong) = (|| BROKER.to_string(), || format!("{BROKER} (TLS)"));
        assert_eq!(
            see(&all, "a", Seen::Down(None), 1000),
            [News::Lost(wrong())]
        );
        assert_eq!(see(&all, "b", Seen::Open, 1000), []);
        assert_eq!(
            see(&all, "b", Seen::Down(None), 2000),
            [News::Lost(broker())]
        );
        // Whoever has set it wrong corrects it.
        all.extend([at("a", "off")]);
        let end = [News::Unused(wrong(), 2000)];
        assert_eq!(see(&all, "c", Seen::Down(None), 3000), end);
        see(&all, "b", Seen::Open, 4000);
        assert_eq!(
            see(&all, "c", Seen::Open, 4000),
            [News::Back(broker(), 2000)]
        );
    }

    #[test]
    fn a_way_has_a_name_that_people_can_read() {
        let name = |address: &str, part: Option<&str>| {
            let (address, part) = (address.into(), part.map(Into::into));
            Way { address, part }.name()
        };
        let sealed = "10.0.0.9:8883 (TLS)";
        assert_eq!(name(sealed, None), sealed);
        assert_eq!(name(sealed, Some(ACCOUNT)), "MQTT otc (10.0.0.9:8883, TLS)");
        assert_eq!(
            name(sealed, Some("TLS 0a1b2c3d")),
            "TLS 0a1b2c3d (10.0.0.9:8883)"
        );
        assert_eq!(name(BROKER, Some(ACCOUNT)), "MQTT otc (10.0.0.9:1883)");
    }

    #[test]
    fn a_device_that_leaves_ends_no_outage_of_others() {
        let mut lost = vec![];
        let mut all = plant();
        let broker = || BROKER.to_string();
        change(&mut lost, &all, Some(("a", Seen::Down(None))), 1000);
        // Nobody has looked at the others since.
        all.remove("a");
        assert_eq!(change(&mut lost, &all, None, 2000), []);
        assert_eq!(lost[0].devices.len(), 3);
        let down = Some(("b", Seen::Down(None)));
        assert_eq!(change(&mut lost, &all, down, 3000), []);
        let mut last = vec![];
        for id in ["b", "c", "d"] {
            last = change(&mut lost, &all, Some((id, Seen::Open)), 4000);
        }
        assert_eq!(last, [News::Back(broker(), 3000)]);

        // The only ones that need it move to another broker, or cannot be asked.
        let mut one: BTreeMap<_, _> = [("a".to_string(), to(BROKER, None))].into();
        for leaves in [None, Some(("a", Seen::Nothing))] {
            change(&mut lost, &one, Some(("a", Seen::Down(None))), 5000);
            if leaves.is_none() {
                one.insert("a".into(), to("10.0.0.7:1883", None));
            }
            let news = change(&mut lost, &one, leaves, 6000);
            assert_eq!(news, [News::Unused(broker(), 1000)]);
            one.insert("a".into(), to(BROKER, None));
        }
        assert!(lost.is_empty());
    }

    /// The device now belongs to an installation that works; the old one is still down.
    #[test]
    fn another_way_at_the_same_address_proves_nothing_about_the_old_one() {
        let mut lost = vec![];
        let mut all: BTreeMap<_, _> = [("a".to_string(), to(BROKER, Some("eski")))].into();
        change(&mut lost, &all, Some(("a", part("eski"))), 1000);
        all.insert("a".into(), to(BROKER, Some("yeni")));
        let news = change(&mut lost, &all, Some(("a", Seen::Open)), 2000);
        assert_eq!(news, [News::Unused(at_broker("eski"), 1000)]);
    }

    /// A check of the port itself is left when the last board is removed. It fails as before.
    #[test]
    fn silence_is_no_proof_that_the_address_works() {
        let mut lost = vec![];
        let port = Route {
            address: BROKER.into(),
            ..Route::default()
        };
        let mut all: BTreeMap<_, _> =
            [("a".into(), to(BROKER, None)), ("port".into(), port)].into();
        change(&mut lost, &all, Some(("a", Seen::Down(None))), 1000);
        all.remove("a");
        assert_eq!(change(&mut lost, &all, None, 2000), []);
        let refused = Err(DriverError::Unreachable("refused".into()));
        let silent = Seen::by(&refused, false);
        assert_eq!(change(&mut lost, &all, Some(("port", silent)), 3000), []);
        let news = change(&mut lost, &all, Some(("port", Seen::Open)), 4000);
        assert_eq!(news, [News::Back(BROKER.into(), 3000)]);
        // A board that is silent is behind a broker that works.
        assert_eq!(Seen::by(&refused, true), Seen::Open);
    }

    /// The last sensor is removed, and the installation is still down.
    #[test]
    fn an_installation_that_is_down_does_not_prove_itself() {
        let device = |id: &str, driver: &str| -> Device {
            serde_json::from_value(serde_json::json!({
                "id": id, "area_id": "a", "model_id": "m", "name": id, "asset_tag": "", "note": "",
                "driver": driver, "host": "10.0.0.9", "port": null, "options": { "device": "0x01" },
                "username": "", "has_password": false, "poll_seconds": 60, "program": null,
                "created_at": 0, "updated_at": 0
            }))
            .unwrap()
        };
        let route = |id: &str, driver: &str| {
            let found = route(&device(id, driver), &otc_drivers::by_id(driver).unwrap());
            (id.to_string(), found.unwrap())
        };
        let mut all: BTreeMap<_, _> = [
            route("sensor", "zigbee-device"),
            route("bridge", "zigbee2mqtt"),
        ]
        .into();
        let mut lost = vec![];
        let news = change(&mut lost, &all, Some(("sensor", part("zigbee2mqtt"))), 1000);
        assert_eq!(news, [News::Lost(at_broker("zigbee2mqtt"))]);
        // The driver names on the way what it reports as lost, or this would end and come again.
        let again = change(&mut lost, &all, Some(("sensor", part("zigbee2mqtt"))), 1500);
        assert_eq!(again, []);
        all.remove("sensor");
        let down = Seen::by(&Err(DriverError::Unreachable("offline".into())), true);
        let mut news = change(&mut lost, &all, None, 2000);
        news.extend(change(&mut lost, &all, Some(("bridge", down)), 3000));
        assert_eq!(news, [News::Unused(at_broker("zigbee2mqtt"), 1000)]);
    }

    #[test]
    fn a_list_that_nobody_can_read_stops_no_check() {
        let db = otc_store::Db::in_memory().unwrap();
        db.run_blocking(|c| {
            set_setting(c, STORED, &["10.0.0.9:1883"])?;
            assert_eq!(see(c, "d", Seen::Open)?, []);
            assert_eq!(super::lost(c)?, Vec::<String>::new());
            assert_eq!(setting::<Vec<Lost>>(c, STORED)?, Some(vec![]));
            Ok(())
        })
        .unwrap();
    }

    /// It worked for a moment, and fails again before the others were asked.
    #[test]
    fn who_fails_again_takes_the_proof_back() {
        let (mut lost, mut all) = (vec![], plant());
        for (id, seen) in [
            ("a", Seen::Down(None)),
            ("b", Seen::Down(None)),
            ("a", Seen::Open),
            ("a", Seen::Down(None)),
        ] {
            change(&mut lost, &all, Some((id, seen)), 1000);
        }
        all.clear();
        let news = change(&mut lost, &all, None, 2000);
        assert_eq!(news, [News::Unused(BROKER.into(), 1000)]);
    }
}
