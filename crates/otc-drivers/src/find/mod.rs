//! Looks for devices in a range of addresses that a person has given.
//!
//! Three ways, from the gentlest on: devices that announce themselves are asked all at once;
//! every address gets one ping; and those that are there get the first question of the
//! protocol that was chosen, or of those that their maker uses. Nobody signs in, and no device
//! is asked two things at the same time.

mod announce;
mod makers;
pub mod mdns;
mod neighbours;
mod range;
mod snmp;

use std::{
    collections::{BTreeMap, HashMap, HashSet},
    net::{Ipv4Addr, SocketAddr},
    sync::{Arc, Mutex},
    time::Duration,
};

use otc_core::{Driver, DriverError, Endpoint, Greeting, Identity, Transport};
use serde::Serialize;
use tokio::{
    net::TcpStream,
    sync::{Mutex as AsyncMutex, Semaphore, mpsc},
    task::JoinSet,
    time::{sleep, timeout},
};
use ts_rs::TS;

pub use announce::Target;
pub use makers::maker_of;
pub use range::{MOST, Network, Range, RangeError};

use crate::{by_id, enip, mqtt::TLS_PORT, ping};

/// How the device is meant to be reached, when a person knows it already.
#[derive(Debug, Clone, Default)]
pub struct Way {
    pub driver: String,
    pub port: Option<u16>,
    pub options: BTreeMap<String, String>,
}

pub struct Search {
    pub range: Range,
    /// Without it every protocol is tried that the maker of the device uses.
    pub way: Option<Way>,
    /// Our own network connections.
    pub own: Vec<Network>,
    pub pace: Pace,
}

#[derive(Debug, Clone, Copy)]
pub struct Pace {
    /// Addresses at the same time.
    pub hosts: usize,
    pub ping: Duration,
    /// To open a connection.
    pub knock: Duration,
    /// For one answer.
    pub answer: Duration,
}

impl Default for Pace {
    fn default() -> Self {
        Self {
            hosts: 32,
            ping: Duration::from_millis(700),
            knock: Duration::from_millis(500),
            answer: Duration::from_millis(1500),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    /// A device, or more about one that was reported before.
    Device(FoundDevice),
    Progress {
        done: u32,
        total: u32,
    },
}

/// What is known about one address. Everything here is a claim of the device.
#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct FoundDevice {
    pub address: String,
    pub mac: Option<String>,
    /// Of the network card, which is a hint and no proof.
    pub maker: Option<String>,
    /// The maker in the library: the one that the device names, or else the one of its card.
    pub vendor: Option<String>,
    pub ways: Vec<FoundWay>,
    /// What else is open: 5900 a screen, 21 files, 80 a page, 1883 a broker.
    pub ports: Vec<u16>,
    pub is_this_computer: bool,
}

/// A driver that got an answer.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct FoundWay {
    pub driver: String,
    /// `None` is the usual one.
    pub port: Option<u16>,
    pub options: BTreeMap<String, String>,
    pub identity: Identity,
    pub asks_password: bool,
}

/// A port and the drivers that may be behind it, for the makers that use it. The last list is
/// empty where the port says more than the maker of a network card.
struct Door {
    port: u16,
    drivers: &'static [&'static str],
    makers: &'static [&'static str],
}

const COMPUTERS: &[&str] = &["raspberry-pi", "kunbus", "onlogic", "seeed", "sfera-labs"];
const PANELS: &[&str] = &[
    "siemens",
    "rockwell",
    "mitsubishi",
    "omron",
    "schneider",
    "delta",
    "abb",
    "fatek",
    "ls",
    "weintek",
];

const fn door(
    port: u16,
    drivers: &'static [&'static str],
    makers: &'static [&'static str],
) -> Door {
    Door {
        port,
        drivers,
        makers,
    }
}

/// In this order. A network card of an unknown maker gets all of them.
const DOORS: [Door; 14] = [
    door(102, &["s7"], &["siemens"]),
    door(443, &["siemens-web"], &["siemens"]),
    door(
        44818,
        &["cip"],
        &["rockwell", "omron", "schneider", "delta"],
    ),
    door(
        502,
        &["modbus"],
        &["schneider", "delta", "abb", "ls", "fatek", "weintek"],
    ),
    door(2004, &["xgt"], &["ls"]),
    door(500, &["fatek"], &["fatek"]),
    door(8000, &["weintek"], &["weintek"]),
    door(
        80,
        &["shelly", "tasmota"],
        &["shelly", "espressif", "sonoff", "athom"],
    ),
    door(6053, &["esphome"], &["espressif"]),
    door(22, &["raspberry"], COMPUTERS),
    door(1880, &["node-red"], COMPUTERS),
    door(1883, &[], COMPUTERS),
    door(21, &[], PANELS),
    door(5900, &[], PANELS),
];
const FINS: (&str, &[&str]) = ("fins", &["omron"]);
/// These have devices that describe themselves over SNMP.
const DESCRIBED: &[&str] = &["siemens", "rockwell", "schneider", "omron"];

/// The driver for the files of a maker, and which of its panels is meant.
fn files_of(vendor: Option<&str>) -> Option<(&'static str, Option<&'static str>)> {
    Some(match vendor {
        Some("omron") => ("omron-ftp", None),
        Some("schneider") => ("schneider-ftp", None),
        Some("mitsubishi") => ("hmi-ftp", Some("got2000")),
        Some("weintek") => ("hmi-ftp", Some("weintek")),
        Some("delta") => ("hmi-ftp", Some("dop100")),
        Some(_) => return None,
        None => ("hmi-ftp", None),
    })
}

/// What tells one panel or computer from another when only a ping reaches it.
const SIGHTS: [u16; 3] = [5900, 21, 80];
/// Between two connections to the same device: many have room for a single one.
const BREATH: Duration = Duration::from_millis(120);

struct Board {
    search: Search,
    out: mpsc::Sender<Step>,
    found: Mutex<BTreeMap<Ipv4Addr, FoundDevice>>,
    /// One at a time for each device.
    turns: Mutex<HashMap<Ipv4Addr, Arc<AsyncMutex<()>>>>,
    asked: Mutex<HashSet<(Ipv4Addr, String)>>,
    /// Open on every address of this computer, so they belong to a program of its own.
    ours: HashSet<u16>,
}

impl Search {
    /// Runs until everything was looked at, and stops when the future is dropped.
    pub async fn run(self, out: mpsc::Sender<Step>) {
        let at: Vec<_> = self
            .own
            .iter()
            .filter(|n| !n.address.is_loopback() && self.range.touches(n))
            .flat_map(|n| {
                let to = |ip: Ipv4Addr, port| Target {
                    from: n.address,
                    to: SocketAddr::from((ip, port)),
                };
                [
                    Call::Cip(to(n.broadcast(), enip::PORT)),
                    Call::Names(to(mdns::GROUP, mdns::PORT)),
                ]
            })
            .collect();
        self.run_at(at, out).await;
    }

    /// Like [`Search::run`], with other places for the questions to everybody.
    pub async fn run_at(self, calls: Vec<Call>, out: mpsc::Sender<Step>) {
        let ours = match self.range.iter().any(|ip| ip.is_loopback()) {
            true => open_everywhere(self.pace.knock).await,
            false => HashSet::new(),
        };
        let board = Arc::new(Board {
            ours,
            search: self,
            out,
            found: Mutex::default(),
            turns: Mutex::default(),
            asked: Mutex::default(),
        });
        let mut tasks = JoinSet::new();
        for call in calls {
            if board
                .search
                .way
                .as_ref()
                .is_none_or(|w| call.helps(&w.driver))
            {
                let board = board.clone();
                tasks.spawn(async move {
                    board.call(call).await;
                    false
                });
            }
        }
        let seats = Arc::new(Semaphore::new(board.search.pace.hosts));
        for ip in board.search.range.iter() {
            let (board, seats) = (board.clone(), seats.clone());
            tasks.spawn(async move {
                let _seat = seats.acquire().await;
                board.look(ip).await;
                true
            });
        }
        let (mut done, total) = (0, board.search.range.len());
        while let Some(task) = tasks.join_next().await {
            if task.unwrap_or(true) {
                done += 1;
                let step = Step::Progress { done, total };
                if board.out.send(step).await.is_err() {
                    // Nobody listens any more.
                    return;
                }
            }
        }
    }
}

/// Asks an address of this computer that no device of a demo plant ever gets.
async fn open_everywhere(patience: Duration) -> HashSet<u16> {
    const NOBODY: Ipv4Addr = Ipv4Addr::new(127, 255, 255, 254);
    let mut knocks = JoinSet::new();
    for port in DOORS.iter().map(|d| d.port) {
        knocks.spawn(async move {
            let open = timeout(patience, TcpStream::connect((NOBODY, port))).await;
            matches!(open, Ok(Ok(_))).then_some(port)
        });
    }
    knocks.join_all().await.into_iter().flatten().collect()
}

/// A question to everybody in one network.
#[derive(Debug, Clone, Copy)]
pub enum Call {
    Cip(Target),
    Names(Target),
}

/// Drivers of controllers that can answer the EtherNet/IP question as well. It names the model,
/// which their own protocol does not always do.
const SPEAKS_CIP: [&str; 9] = [
    "cip",
    "delta-dvp",
    "fins",
    "omron-ftp",
    "schneider-ftp",
    "schneider-m221",
    "schneider-m2x1",
    "umas",
    "xgt",
];

impl Call {
    fn helps(&self, driver: &str) -> bool {
        match self {
            Self::Cip(_) => SPEAKS_CIP.contains(&driver),
            Self::Names(_) => ["shelly", "esphome"].contains(&driver),
        }
    }
}

impl Board {
    async fn note(&self, ip: Ipv4Addr, change: impl FnOnce(&mut FoundDevice)) {
        let new = {
            let mut found = self.found.lock().unwrap();
            let is_new = !found.contains_key(&ip);
            let d = found.entry(ip).or_insert_with(|| FoundDevice {
                address: ip.to_string(),
                is_this_computer: self.search.own.iter().any(|n| n.address == ip),
                ..FoundDevice::default()
            });
            let before = d.clone();
            change(d);
            if d.mac.is_none()
                && let Some(n) = self
                    .is_near(ip)
                    .then(|| neighbours::neighbour(ip))
                    .flatten()
            {
                let maker = makers::maker_of(n.mac);
                d.mac = Some(makers::shown(n.mac));
                d.maker = maker.map(|m| m.name.into());
                let vendor = maker.and_then(|m| m.vendor).map(Into::into);
                d.vendor = d.vendor.take().or(vendor);
            }
            (is_new || *d != before).then(|| d.clone())
        };
        if let Some(d) = new {
            let _ = self.out.send(Step::Device(d)).await;
        }
    }

    fn is_near(&self, ip: Ipv4Addr) -> bool {
        !ip.is_loopback() && self.search.own.iter().any(|n| n.contains(ip))
    }

    fn turn(&self, ip: Ipv4Addr) -> Arc<AsyncMutex<()>> {
        self.turns.lock().unwrap().entry(ip).or_default().clone()
    }

    async fn call(&self, call: Call) {
        match call {
            Call::Cip(at) => {
                for (ip, identity) in announce::cip(at).await.unwrap_or_default() {
                    if self.search.range.contains(ip) {
                        // What answers may be the network card of a rack. The controller in it
                        // is asked for next, and until then this is better than nothing.
                        let way = FoundWay::usual("cip", identity, false);
                        self.note(ip, |d| {
                            let knows_more = |w: &FoundWay| {
                                w.driver == "cip" && w.identity != Identity::default()
                            };
                            if !d.ways.iter().any(knows_more) {
                                d.learn(way);
                            }
                        })
                        .await;
                        self.greet(ip, "cip", None, &BTreeMap::new()).await;
                    }
                }
            }
            Call::Names(at) => {
                for (ip, a) in announce::names(at).await.unwrap_or_default() {
                    if self.search.range.contains(ip) {
                        self.announced(ip, a).await;
                    }
                }
            }
        }
    }

    async fn announced(&self, ip: Ipv4Addr, a: mdns::Announcement) {
        let is_shelly = a.name.to_lowercase().starts_with("shelly");
        match a.service.split('.').next() {
            Some("_esphomelib") => {
                let some = |key: &str| a.text.get(key).filter(|v| !v.is_empty()).cloned();
                let identity = Identity {
                    model: some("board"),
                    serial: some("mac"),
                    firmware: some("version").map(|v| format!("ESPHome {v}")),
                    name: some("friendly_name").or(Some(a.name)),
                    ..Identity::default()
                };
                let way = FoundWay {
                    port: a.port.filter(|p| *p != 6053),
                    ..FoundWay::usual("esphome", identity, a.text.contains_key("api_encryption"))
                };
                self.asked.lock().unwrap().insert((ip, "esphome".into()));
                self.note(ip, |d| d.learn(way)).await;
            }
            Some("_shelly") => {
                self.greet(ip, "shelly", None, &BTreeMap::new()).await;
            }
            Some("_http") if is_shelly => {
                self.greet(ip, "shelly", None, &BTreeMap::new()).await;
            }
            Some("_mqtt") => {
                let port = a.port.unwrap_or(1883);
                self.note(ip, |d| d.open(port)).await;
            }
            Some("_slzb-06") => {
                let identity = Identity {
                    vendor: Some("SMLIGHT".into()),
                    model: Some("SLZB-06".into()),
                    name: Some(a.name),
                    ..Identity::default()
                };
                let way = FoundWay::usual("ping", identity, false);
                self.note(ip, |d| d.learn(way)).await;
            }
            _ => {}
        }
    }

    async fn look(&self, ip: Ipv4Addr) {
        let near = self.is_near(ip);
        if self.search.own.iter().any(|n| n.is_for_all(ip)) {
            return;
        }
        // Every address of this computer itself answers a ping, whether something is there or not.
        let answers = !ip.is_loopback() && {
            let mut ep = Endpoint::new(ip.to_string());
            ep.timeout = self.search.pace.ping;
            ping::ping(&ep).await.is_ok()
        };
        // Some devices ignore a ping, but nobody can use a network without telling its card.
        let card = near.then(|| neighbours::neighbour(ip)).flatten();
        let is_there = answers || card.is_some_and(|n| n.is_there);
        // Linux remembers a card for a while and does not say whether it is still there.
        let may_be_there = cfg!(not(windows)) && card.is_some();
        if is_there {
            self.note(ip, |_| {}).await;
        } else if near && !may_be_there {
            return;
        }
        match self.search.way.clone() {
            Some(way) => self.chosen(ip, &way, is_there).await,
            None if is_there || may_be_there || ip.is_loopback() => self.everything(ip).await,
            // Behind a router only a ping tells who is there without knocking at every door.
            None => {}
        }
    }

    async fn chosen(&self, ip: Ipv4Addr, way: &Way, is_there: bool) {
        let Some(driver) = by_id(&way.driver) else {
            return;
        };
        let info = driver.info();
        match (info.transport, way.driver.as_str()) {
            (Transport::Icmp, _) if is_there => {
                self.sights(ip).await;
                let way = FoundWay::usual("ping", Identity::default(), false);
                self.note(ip, |d| d.learn(way)).await;
                self.describe(ip).await;
            }
            (Transport::Icmp, _) => {}
            (Transport::Mqtt, _) => {
                let is_secret = way.options.get("tls").is_some_and(|v| v != "off");
                let usual = if is_secret {
                    TLS_PORT
                } else {
                    info.default_port
                };
                let port = way.port.unwrap_or(usual);
                if self.knock(ip, port).await {
                    // Only a broker, which can carry this protocol like any other.
                    let found = FoundWay {
                        port: way.port,
                        options: way.options.clone(),
                        ..FoundWay::usual(&way.driver, Identity::default(), false)
                    };
                    self.note(ip, |d| {
                        d.open(port);
                        d.learn(found);
                    })
                    .await;
                }
            }
            (_, "tcp") => {
                let port = way.port.unwrap_or(info.default_port);
                if self.knock(ip, port).await {
                    let found = FoundWay {
                        port: way.port,
                        options: way.options.clone(),
                        ..FoundWay::usual("tcp", Identity::default(), false)
                    };
                    self.note(ip, |d| d.learn(found)).await;
                }
                if is_there {
                    self.sights(ip).await;
                }
            }
            (_, id) => {
                // The Web API tells no stranger which CPU it is, the older protocol does.
                if self.greet(ip, id, way.port, &way.options).await && id == "siemens-web" {
                    self.greet(ip, "s7", None, &BTreeMap::new()).await;
                }
            }
        }
    }

    async fn everything(&self, ip: Ipv4Addr) {
        let vendor = self
            .found
            .lock()
            .unwrap()
            .get(&ip)
            .and_then(|d| d.vendor.clone());
        let uses = |makers: &[&str]| vendor.as_deref().is_none_or(|v| makers.contains(&v));
        for door in DOORS.iter().filter(|d| uses(d.makers)) {
            if !self.knock(ip, door.port).await {
                continue;
            }
            self.note(ip, |d| d.open(door.port)).await;
            if door.port == 21
                && let Some((driver, panel)) = files_of(vendor.as_deref())
            {
                let panel = panel.map(|p| ("panel".to_owned(), p.to_owned()));
                self.greet(ip, driver, None, &panel.into_iter().collect())
                    .await;
            }
            for driver in door.drivers {
                if self.greet(ip, driver, None, &BTreeMap::new()).await {
                    break;
                }
            }
        }
        if uses(FINS.1) && !ip.is_loopback() {
            self.greet(ip, FINS.0, None, &BTreeMap::new()).await;
        }
        self.describe(ip).await;
    }

    /// Asks a device that has not named its model for the text about itself.
    async fn describe(&self, ip: Ipv4Addr) {
        let is_open = {
            let found = self.found.lock().unwrap();
            let vendor = found.get(&ip).and_then(|d| d.vendor.as_deref());
            let mut ways = found.get(&ip).into_iter().flat_map(|d| &d.ways);
            vendor.is_none_or(|v| DESCRIBED.contains(&v))
                && !ways.any(|w| w.identity.model.is_some() || w.identity.order_code.is_some())
        };
        if !is_open || ip.is_loopback() {
            return;
        }
        let turn = self.turn(ip);
        let _turn = turn.lock().await;
        let mut ep = Endpoint::new(ip.to_string());
        ep.timeout = self.search.pace.answer;
        if let Ok(identity) = snmp::describe(&ep).await {
            let way = FoundWay::usual("ping", identity, false);
            self.note(ip, |d| d.learn(way)).await;
        }
    }

    async fn sights(&self, ip: Ipv4Addr) {
        for port in SIGHTS {
            if self.knock(ip, port).await {
                self.note(ip, |d| d.open(port)).await;
            }
        }
    }

    async fn knock(&self, ip: Ipv4Addr, port: u16) -> bool {
        if ip.is_loopback() && self.ours.contains(&port) {
            return false;
        }
        let turn = self.turn(ip);
        let _turn = turn.lock().await;
        // Windows tries a closed port of its own several times before it says so.
        let patience = match ip.is_loopback() {
            true => self.search.pace.knock.min(Duration::from_millis(150)),
            false => self.search.pace.knock,
        };
        let open = timeout(patience, TcpStream::connect((ip, port))).await;
        let is_open = matches!(open, Ok(Ok(_)));
        drop(open);
        if is_open {
            sleep(BREATH).await;
        }
        is_open
    }

    /// The first question of a driver. Tells whether the device speaks its protocol.
    async fn greet(
        &self,
        ip: Ipv4Addr,
        id: &str,
        port: Option<u16>,
        options: &BTreeMap<String, String>,
    ) -> bool {
        let Some(driver) = by_id(id) else {
            return false;
        };
        if !self.asked.lock().unwrap().insert((ip, id.into())) {
            return true;
        }
        let turn = self.turn(ip);
        let _turn = turn.lock().await;
        let mut ep = Endpoint::new(ip.to_string());
        ep.port = port;
        ep.timeout = self.search.pace.answer;
        ep.options = options.clone();
        let Some(greeting) = speaks(&*driver, &ep).await else {
            return false;
        };
        let mut options = options.clone();
        options.extend(greeting.options);
        let way = FoundWay {
            port,
            options,
            ..FoundWay::usual(id, greeting.identity, greeting.asks_password)
        };
        self.note(ip, |d| d.learn(way)).await;
        true
    }
}

/// Nothing unless the answer was one of this protocol. A refusal is one as well.
async fn speaks(driver: &dyn Driver, ep: &Endpoint) -> Option<Greeting> {
    match driver.greet(ep).await {
        Ok(greeting) => Some(greeting),
        Err(DriverError::Unsupported(_)) => Some(Greeting::default()),
        Err(_) => None,
    }
}

impl FoundWay {
    fn usual(driver: &str, identity: Identity, asks_password: bool) -> Self {
        Self {
            driver: driver.into(),
            port: None,
            options: BTreeMap::new(),
            identity,
            asks_password,
        }
    }
}

impl FoundDevice {
    fn open(&mut self, port: u16) {
        if let Err(at) = self.ports.binary_search(&port) {
            self.ports.insert(at, port);
        }
    }

    /// Later answers go before earlier ones, except that an empty one says nothing new.
    fn learn(&mut self, way: FoundWay) {
        let named = way
            .identity
            .vendor
            .as_deref()
            .and_then(makers::vendor_named);
        if let Some(vendor) = named {
            self.vendor = Some(vendor.into());
        }
        match self.ways.iter_mut().find(|w| w.driver == way.driver) {
            None => self.ways.push(way),
            Some(known) if way.identity != Identity::default() => *known = way,
            Some(known) => known.asks_password |= way.asks_password,
        }
    }
}
