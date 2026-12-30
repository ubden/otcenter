//! A virtual installation of Zigbee2MQTT with its devices, written from
//! `docs/protokol/zigbee2mqtt.md` and not from the driver.
//!
//! Like the real one it obeys whoever may write below its base topic: `<name>/set` switches
//! a relay, and `bridge/request/…` opens the network or removes a device. Tests look at
//! `obeyed` to prove that nobody asked for it.

mod backup;
mod devices;
mod state;

use std::{
    collections::BTreeMap,
    io,
    net::SocketAddr,
    sync::{Arc, Mutex, MutexGuard},
    time::Duration,
};

use serde_json::Value;
use tokio::{task::JoinHandle, time::Instant};

pub use backup::ZigbeeBackup;
pub use devices::ZigbeeMember;
use state::Written;
pub use state::{ZIGBEE_SECRETS, ZigbeeState};

use super::station::Station;

const TICK: Duration = Duration::from_millis(20);
const MOVE: Duration = Duration::from_secs(1);

/// A running installation. Dropping it pulls the plug: the broker sends the will.
pub struct VirtualZigbee {
    shared: Arc<Mutex<Shared>>,
    task: JoinHandle<()>,
}

struct Shared {
    state: ZigbeeState,
    /// Goes up with every change, so that only news are written.
    changes: u64,
}

impl Drop for VirtualZigbee {
    fn drop(&mut self) {
        self.task.abort();
    }
}

fn locked(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    shared.lock().unwrap()
}

impl VirtualZigbee {
    pub fn start(
        broker: SocketAddr,
        base: &str,
        login: Option<(String, String)>,
        state: ZigbeeState,
    ) -> Self {
        let shared = Arc::new(Mutex::new(Shared { state, changes: 0 }));
        let bridge = Bridge {
            shared: shared.clone(),
            base: base.into(),
        };
        let task = tokio::spawn(async move {
            loop {
                let will = (
                    bridge.topic("bridge/state"),
                    locked(&bridge.shared).state.reach(false),
                );
                let client = format!("mqttjs_{}", bridge.base);
                let filter = bridge.topic("#");
                if let Ok(station) =
                    Station::connect(broker, &client, login.clone(), will, filter).await
                {
                    let _ = bridge.work(station).await;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        });
        Self { shared, task }
    }

    pub fn set(&self, change: impl FnOnce(&mut ZigbeeState)) {
        let mut shared = locked(&self.shared);
        change(&mut shared.state);
        shared.changes += 1;
    }

    pub fn get<T>(&self, look: impl FnOnce(&ZigbeeState) -> T) -> T {
        look(&locked(&self.shared).state)
    }
}

struct Bridge {
    shared: Arc<Mutex<Shared>>,
    base: String,
}

impl Bridge {
    fn topic(&self, tail: &str) -> String {
        format!("{}/{tail}", self.base)
    }

    async fn write(&self, station: &mut Station, w: &Written) -> io::Result<()> {
        let retain = w.retain && locked(&self.shared).state.retains;
        station
            .publish(self.topic(&w.topic), w.payload.clone(), w.qos, retain)
            .await
    }

    async fn work(&self, mut station: Station) -> io::Result<()> {
        // What stands at the broker, by topic.
        let mut told: BTreeMap<String, Written> = BTreeMap::new();
        let mut done = None;
        let started = Instant::now();
        let (mut reported, mut moved, mut turn) = (started, started, 0);
        // It goes on with everything else while it packs the archive.
        let mut packing: Option<(Instant, Vec<u8>)> = None;
        loop {
            let news = {
                let shared = locked(&self.shared);
                (done != Some(shared.changes)).then(|| {
                    done = Some(shared.changes);
                    shared.state.topics(&self.base)
                })
            };
            if let Some(news) = news {
                self.tell(&mut station, &mut told, news).await?;
            }
            if let Some(report) = self.report(started, &mut reported) {
                station
                    .publish(self.topic("bridge/health"), report, 1, true)
                    .await?;
            }
            if moved.elapsed() >= MOVE {
                (moved, turn) = (Instant::now(), turn + 1);
                let mut shared = locked(&self.shared);
                if shared.state.moving {
                    shared.state.step(turn);
                    shared.changes += 1;
                }
            }
            if let Some((_, answer)) = packing.take_if(|(at, _)| at.elapsed() > Duration::ZERO) {
                station
                    .publish(self.topic("bridge/response/backup"), answer, 0, false)
                    .await?;
            }
            if let Some(command) = station.command(TICK).await? {
                let archive = self.obey(&command.topic, &command.payload);
                packing = archive.or(packing);
            }
        }
    }

    async fn tell(
        &self,
        station: &mut Station,
        told: &mut BTreeMap<String, Written>,
        news: Vec<Written>,
    ) -> io::Result<()> {
        let is_gone = |t: &String| news.iter().all(|w| w.topic != **t);
        let gone: Vec<String> = told.keys().filter(|t| is_gone(t)).cloned().collect();
        for old in gone.iter().filter_map(|topic| told.remove(topic)) {
            // The availability stays behind when a device is removed, not when it is renamed.
            let stays = old.watches.is_some() && news.iter().all(|w| w.watches != old.watches);
            if !stays {
                station
                    .publish(self.topic(&old.topic), Vec::new(), old.qos, true)
                    .await?;
            }
        }
        for written in news {
            if told.get(&written.topic) != Some(&written) {
                self.write(station, &written).await?;
                told.insert(written.topic.clone(), written);
            }
        }
        Ok(())
    }

    /// The regular report, the first one after a full interval.
    fn report(&self, started: Instant, reported: &mut Instant) -> Option<Vec<u8>> {
        let mut shared = locked(&self.shared);
        let every = shared.state.health_every?;
        if reported.elapsed() < every {
            return None;
        }
        *reported = Instant::now();
        let mut state = shared.state.clone();
        state.uptime += started.elapsed().as_secs();
        if state.resets_counters() {
            let devices = &mut shared.state.devices;
            devices.iter_mut().for_each(|d| d.messages = 0);
        }
        Some(state.health().to_string().into_bytes())
    }

    /// Returns the answer to a request for a backup, and when it goes out.
    fn obey(&self, topic: &str, payload: &[u8]) -> Option<(Instant, Vec<u8>)> {
        let tail = topic.strip_prefix(&self.base)?.strip_prefix('/')?;
        // It hears its own messages as well.
        let levels: Vec<&str> = tail.split('/').collect();
        let is_command = tail.starts_with("bridge/request/")
            || levels.iter().skip(1).any(|l| matches!(*l, "set" | "get"));
        if !is_command {
            return None;
        }
        let text = String::from_utf8_lossy(payload).into_owned();
        {
            let mut shared = locked(&self.shared);
            shared.state.obeyed.push((tail.into(), text));
        }
        if let Some(name) = tail.strip_suffix("/set")
            && let Ok(Value::Object(values)) = serde_json::from_slice(payload)
        {
            let mut shared = locked(&self.shared);
            if shared.state.devices.iter().any(|d| d.name == name) {
                shared.state.hear(name, Value::Object(values));
                shared.changes += 1;
            }
        }
        // The case of the word does not matter to it.
        if tail.to_lowercase() != "bridge/request/backup" {
            return None;
        }
        let state = &mut locked(&self.shared).state;
        let (zip, answer) = state.answer(payload)?;
        state.sent = zip;
        Some((Instant::now() + state.backup_takes, answer))
    }
}
