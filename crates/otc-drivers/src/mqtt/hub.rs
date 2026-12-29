//! One connection per broker and account, shared by all devices behind it.
//!
//! MQTT pushes and a [`Driver`](otc_core::Driver) asks. The hub stands in between: it
//! subscribes to the topics of the devices somebody asked for and remembers their last
//! messages. It starts with the first question and ends when the questions stop.

use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use otc_core::{DriverError, DriverResult, Endpoint};
use rumqttc::{AsyncClient, PublishOptions, QoS, SubscribeFilter, SubscribeNotice};
use tokio::{
    sync::{Mutex as AsyncMutex, Notify, OwnedMutexGuard},
    time::{Instant, timeout_at},
};

use super::{
    permit::{self, Packet},
    settings::{Settings, random},
    task,
    trouble::{Fault, Trouble, Why},
};

/// Of larger messages only the fact is kept, as if they were empty. Our own contract
/// allows 8 KB, and so little is enough for every answer of Tasmota.
pub const MAX_PAYLOAD: usize = 8 * 1024;
const MAX_TOPIC: usize = 256;
const MAX_DEVICES: usize = 1000;
/// A slot that keeps several messages holds at most this many, and at most this much.
const MAX_LIST: usize = 48;
const MAX_LIST_BYTES: usize = 24 * 1024;
/// A subscription the broker refused is tried again after this time, not with every
/// question.
const DENIED_FOR: Duration = Duration::from_secs(60);
/// A refused account that nobody asks for any more is forgotten after a day.
const REFUSED_FOR: Duration = Duration::from_secs(24 * 3600);

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// Without questions for this long a device, and in the end the connection, is let go.
    pub idle: Duration,
    /// Pause before the second attempt to connect; it doubles up to the longest.
    pub first_pause: Duration,
    pub longest_pause: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            idle: Duration::from_secs(600),
            first_pause: Duration::from_secs(1),
            longest_pause: Duration::from_secs(60),
        }
    }
}

/// What to do with a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keep {
    No,
    /// Replaces what the slot held.
    Last(&'static str),
    /// Follows what the slot holds.
    Append(&'static str),
}

/// Decides by the last part of the topic and the content. Runs for every message.
pub type Sort = fn(&str, &[u8]) -> Keep;

/// One device as the broker sees it.
#[derive(Clone)]
pub struct Subject {
    /// Beginnings of its topics, each with the closing `/`. The first one names it.
    pub heads: Vec<String>,
    pub filters: Vec<String>,
    pub sort: Sort,
}

#[derive(Debug, Clone)]
pub struct Message {
    pub payload: Vec<u8>,
    pub at: Instant,
    /// Stored by the broker before we came; its age is unknown.
    pub retained: bool,
}

/// The last messages of one device.
#[derive(Default)]
pub struct Memory {
    slots: HashMap<&'static str, VecDeque<Message>>,
    /// Since when the broker sends us its messages.
    opened: Option<Instant>,
    /// Arrival of the last message that was not stored.
    live: Option<Instant>,
}

impl Memory {
    pub fn last(&self, slot: &str) -> Option<&Message> {
        self.slots.get(slot).and_then(VecDeque::back)
    }

    pub fn all(&self, slot: &str) -> impl Iterator<Item = &Message> {
        self.slots.get(slot).into_iter().flatten()
    }

    /// The last message of a slot, if it answers something asked at `asked`.
    pub fn since(&self, slot: &str, asked: Instant) -> Option<&Message> {
        self.last(slot).filter(|m| !m.retained && m.at >= asked)
    }

    /// How long we have been listening.
    pub fn listening(&self) -> Duration {
        self.opened.map_or(Duration::ZERO, |t| t.elapsed())
    }

    /// Whether the device itself has said something since we listen.
    pub fn alive(&self) -> bool {
        self.live.is_some()
    }

    /// How long the device has said nothing, as far as we can know.
    pub fn quiet(&self) -> Duration {
        self.live
            .map_or(self.listening(), |t| t.elapsed().min(self.listening()))
    }

    fn store(&mut self, keep: Keep, message: Message) {
        let slot = match keep {
            Keep::No => return,
            Keep::Last(slot) => {
                self.slots.remove(slot);
                slot
            }
            Keep::Append(slot) => slot,
        };
        if !message.retained {
            self.live = Some(message.at);
        }
        let list = self.slots.entry(slot).or_default();
        list.push_back(message);
        while list.len() > MAX_LIST
            || (list.len() > 1
                && list.iter().map(|m| m.payload.len()).sum::<usize>() > MAX_LIST_BYTES)
        {
            list.pop_front();
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Access {
    Pending,
    Asked,
    Open,
    Denied(Instant),
}

pub(super) struct Watch {
    pub subject: Subject,
    pub access: Access,
    memory: Memory,
    asked: Instant,
    /// Only one question at a time is on its way to a device.
    turn: Arc<AsyncMutex<()>>,
}

#[derive(Clone)]
pub(super) enum Link {
    Opening,
    Up(AsyncClient),
    Down(Why),
    /// Name or password is wrong. The same account is not tried again.
    Refused,
    Ended,
}

pub(super) struct State {
    pub link: Link,
    asked: Instant,
    pub watches: HashMap<String, Watch>,
    /// From the beginning of a topic to the name of the watch.
    heads: HashMap<String, String>,
    asks: u32,
}

pub struct Hub {
    pub(super) settings: Settings,
    pub(super) limits: Limits,
    state: Mutex<State>,
    /// Something arrived, or the connection changed.
    changed: Notify,
    /// The subscriptions have to be looked at.
    pub(super) wanted: Notify,
    /// Beginning of our request ids, to tell our answers from those to other programs.
    mark: String,
}

static HUBS: LazyLock<Mutex<HashMap<Settings, Arc<Hub>>>> = LazyLock::new(Mutex::default);

fn locked<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Hub {
    pub fn of(ep: &Endpoint) -> DriverResult<Arc<Self>> {
        Ok(Self::with(Settings::of(ep)?, Limits::default()))
    }

    pub fn with(settings: Settings, limits: Limits) -> Arc<Self> {
        let mut hubs = locked(&HUBS);
        if let Some(hub) = hubs.get(&settings) {
            let mut state = hub.state();
            if !matches!(state.link, Link::Ended) {
                state.asked = Instant::now();
                drop(state);
                return hub.clone();
            }
        }
        hubs.retain(|_, h| {
            let state = h.state();
            !matches!(state.link, Link::Refused) || state.asked.elapsed() < REFUSED_FOR
        });
        let hub = Arc::new(Self {
            settings: settings.clone(),
            limits,
            state: Mutex::new(State {
                link: Link::Opening,
                asked: Instant::now(),
                watches: HashMap::new(),
                heads: HashMap::new(),
                asks: 0,
            }),
            changed: Notify::new(),
            wanted: Notify::new(),
            mark: format!("{:08x}", random() as u32),
        });
        hubs.insert(settings, hub.clone());
        task::start(hub.clone());
        hub
    }

    /// Lets a refused account try once more, because a person asked for it.
    pub fn forget_refusal(settings: &Settings) {
        locked(&HUBS).retain(|s, hub| s != settings || !matches!(hub.state().link, Link::Refused));
    }

    pub(super) fn state(&self) -> MutexGuard<'_, State> {
        locked(&self.state)
    }

    pub(super) fn set_link(&self, link: Link) {
        self.state().link = link;
        self.changed.notify_waiters();
    }

    /// A new connection knows nothing: neither our subscriptions nor what we missed.
    pub(super) fn opened(&self, client: AsyncClient) {
        let mut state = self.state();
        for watch in state.watches.values_mut() {
            watch.memory = Memory::default();
            watch.access = Access::Pending;
        }
        state.link = Link::Up(client);
        drop(state);
        self.changed.notify_waiters();
        self.wanted.notify_one();
    }

    pub(super) fn granted(&self, name: &str, access: Access) {
        if let Some(watch) = self.state().watches.get_mut(name) {
            watch.access = access;
            if access == Access::Open {
                watch.memory.opened = Some(Instant::now());
            }
        }
        self.changed.notify_waiters();
    }

    pub(super) fn arrived(&self, topic: &[u8], payload: &[u8], retained: bool) {
        let Ok(topic) = std::str::from_utf8(topic) else {
            return;
        };
        if topic.len() > MAX_TOPIC {
            return;
        }
        let mut state = self.state();
        let State { heads, watches, .. } = &mut *state;
        // The longest beginning wins: a name may itself contain a "/".
        let found = topic.rmatch_indices('/').find_map(|(i, _)| {
            let (head, tail) = topic.split_at(i + 1);
            heads.get(head).map(|name| (name, tail))
        });
        let Some((watch, tail)) = found.and_then(|(n, tail)| Some((watches.get_mut(n)?, tail)))
        else {
            return;
        };
        let payload = match payload.len() {
            0..=MAX_PAYLOAD => payload,
            _ => b"",
        };
        let keep = (watch.subject.sort)(tail, payload);
        watch.memory.store(
            keep,
            Message {
                payload: payload.to_vec(),
                at: Instant::now(),
                retained,
            },
        );
        drop(state);
        if keep != Keep::No {
            self.changed.notify_waiters();
        }
    }

    /// Lets go of devices nobody asks for and returns their filters.
    pub(super) fn drop_idle(&self) -> Vec<String> {
        let mut state = self.state();
        let idle: Vec<String> = state
            .watches
            .iter()
            .filter(|(_, w)| w.asked.elapsed() >= self.limits.idle)
            .map(|(name, _)| name.clone())
            .collect();
        let mut filters = Vec::new();
        for name in idle {
            state.heads.retain(|_, n| *n != name);
            if let Some(watch) = state.watches.remove(&name)
                && watch.access == Access::Open
            {
                filters.extend(watch.subject.filters);
            }
        }
        filters
    }

    /// Ends the hub if nobody has asked for long. From then on a question starts a new one.
    pub(super) fn end_if_idle(&self) -> bool {
        let mut hubs = locked(&HUBS);
        let mut state = self.state();
        if state.asked.elapsed() < self.limits.idle {
            return false;
        }
        state.link = Link::Ended;
        hubs.remove(&self.settings);
        true
    }

    /// The task is gone, for whatever reason. A refusal stays on record.
    pub(super) fn abandoned(self: &Arc<Self>) {
        let mut hubs = locked(&HUBS);
        let mut state = self.state();
        if matches!(state.link, Link::Refused) {
            return;
        }
        state.link = Link::Ended;
        if hubs
            .get(&self.settings)
            .is_some_and(|h| Arc::ptr_eq(h, self))
        {
            hubs.remove(&self.settings);
        }
        drop(state);
        self.changed.notify_waiters();
    }

    fn trouble(&self, why: Why) -> Fault {
        Fault::Broker(Trouble {
            broker: self.settings.address(),
            why,
        })
    }

    /// Repeats `look` whenever something changed, until it finds something.
    async fn wait_for<T>(
        &self,
        until: Instant,
        mut look: impl FnMut(&mut State) -> Option<Result<T, Fault>>,
    ) -> Option<Result<T, Fault>> {
        loop {
            let woken = self.changed.notified();
            tokio::pin!(woken);
            // Counts from here on, so nothing is missed between looking and waiting.
            woken.as_mut().enable();
            let found = look(&mut self.state());
            if found.is_some() {
                return found;
            }
            if timeout_at(until, woken).await.is_err() {
                return look(&mut self.state());
            }
        }
    }

    async fn client(&self, until: Instant) -> Result<AsyncClient, Fault> {
        self.wait_for(until, |state| self.usable(state))
            .await
            .unwrap_or_else(|| Err(self.trouble(Why::Silent)))
    }

    /// `None` while the first attempt is still running.
    fn usable(&self, state: &State) -> Option<Result<AsyncClient, Fault>> {
        match &state.link {
            Link::Opening => None,
            Link::Up(client) => Some(Ok(client.clone())),
            Link::Down(why) => Some(Err(self.trouble(*why))),
            Link::Refused => Some(Err(self.trouble(Why::Refused))),
            Link::Ended => Some(Err(self.trouble(Why::Dropped))),
        }
    }

    /// Sends one packet over the shared connection.
    pub async fn send(&self, packet: Packet, until: Instant) -> Result<(), Fault> {
        permit::check(&packet)?;
        let client = self.client(until).await?;
        match timeout_at(until, send(&client, packet)).await {
            Ok(Ok(_)) => Ok(()),
            Ok(Err(_)) => Err(self.trouble(Why::Dropped)),
            Err(_) => Err(self.trouble(Why::Silent)),
        }
    }
}

/// The only place where something is handed to the client library.
pub(super) async fn send(
    client: &AsyncClient,
    packet: Packet,
) -> DriverResult<Option<SubscribeNotice>> {
    permit::check(&packet)?;
    let sent = match packet {
        Packet::Publish {
            topic,
            payload,
            qos,
            retain,
        } => {
            let qos = if qos == 0 {
                QoS::AtMostOnce
            } else {
                QoS::AtLeastOnce
            };
            let options = PublishOptions::new(qos).retain(retain);
            client.publish(topic, payload, options).await.map(|()| None)
        }
        Packet::AllPins(topic, _) => {
            let options = PublishOptions::new(QoS::AtMostOnce).retain(false);
            client.publish(topic, "255", options).await.map(|()| None)
        }
        Packet::Subscribe(filters) => {
            let filters = filters
                .into_iter()
                .map(|f| SubscribeFilter::new(f, QoS::AtLeastOnce));
            client.subscribe_many_tracked(filters).await.map(Some)
        }
        Packet::Unsubscribe(filters) => client.unsubscribe_many(filters).await.map(|()| None),
    };
    sent.map_err(|_| DriverError::Unreachable("the MQTT connection was closed".into()))
}

/// One device, seen through the shared connection for the length of one question.
pub struct Line {
    hub: Arc<Hub>,
    name: String,
    patience: Duration,
    until: Instant,
}

impl Line {
    /// Subscribes to the topics of the device unless that has been done before.
    pub async fn open(ep: &Endpoint, subject: Subject) -> Result<Self, Fault> {
        Self::on(Hub::of(ep)?, subject, ep.timeout).await
    }

    pub(super) async fn on(
        hub: Arc<Hub>,
        subject: Subject,
        patience: Duration,
    ) -> Result<Self, Fault> {
        let Some(name) = subject.heads.first().cloned() else {
            return Err(DriverError::Precondition("the device has no topics".into()).into());
        };
        // Found out only while subscribing, a wrong filter would end the connection of all.
        permit::check(&Packet::Subscribe(subject.filters.clone()))?;
        let line = Self {
            hub,
            name,
            patience,
            until: Instant::now() + patience,
        };
        line.register(subject)?;
        line.hub.client(line.until).await?;
        let opened = line
            .hub
            .wait_for(line.until, |state| {
                if let Some(Err(e)) = line.hub.usable(state) {
                    return Some(Err(e));
                }
                match state.watches.get(&line.name)?.access {
                    Access::Open => Some(Ok(())),
                    Access::Denied(_) => Some(Err(DriverError::Protected(format!(
                        "the MQTT broker does not let this account read {}",
                        line.name
                    ))
                    .into())),
                    Access::Pending | Access::Asked => None,
                }
            })
            .await;
        opened.unwrap_or_else(|| Err(line.hub.trouble(Why::Silent)))?;
        Ok(line)
    }

    fn register(&self, subject: Subject) -> DriverResult<()> {
        let mut state = self.hub.state();
        let state = &mut *state;
        let now = Instant::now();
        state.asked = now;
        if let Some(watch) = state.watches.get_mut(&self.name) {
            watch.asked = now;
            if !matches!(watch.access, Access::Denied(at) if at.elapsed() >= DENIED_FOR) {
                return Ok(());
            }
            watch.access = Access::Pending;
        } else {
            if state.watches.len() >= MAX_DEVICES {
                return Err(DriverError::Precondition(format!(
                    "more than {MAX_DEVICES} devices behind one MQTT broker"
                )));
            }
            for head in &subject.heads {
                state.heads.insert(head.clone(), self.name.clone());
            }
            state.watches.insert(
                self.name.clone(),
                Watch {
                    subject,
                    access: Access::Pending,
                    memory: Memory::default(),
                    asked: now,
                    turn: Arc::default(),
                },
            );
        }
        self.hub.wanted.notify_one();
        Ok(())
    }

    /// Waits until `look` finds what it needs in the messages; `None` when time is over.
    pub async fn wait<T>(
        &self,
        mut look: impl FnMut(&Memory) -> Option<T>,
    ) -> Result<Option<T>, Fault> {
        self.hub
            .wait_for(self.until, |state| {
                if let Some(Err(e)) = self.hub.usable(state) {
                    return Some(Err(e));
                }
                look(&state.watches.get(&self.name)?.memory).map(Ok)
            })
            .await
            .transpose()
    }

    /// Like [`wait`](Self::wait), for messages the broker has stored: they come at once
    /// or not at all, so an absent one is waited for only just after subscribing.
    pub async fn stored<T>(
        &self,
        mut look: impl FnMut(&Memory) -> Option<T>,
    ) -> Result<Option<T>, Fault> {
        let patience = self.patience;
        let found = self.wait(|m| match look(m) {
            None if m.listening() < patience => None,
            found => Some(found),
        });
        Ok(found.await?.flatten())
    }

    /// Waits for the questions of others to the same device; `None` when time is over.
    pub async fn turn(&self) -> Option<OwnedMutexGuard<()>> {
        let turn = self
            .hub
            .state()
            .watches
            .get(&self.name)
            .map(|w| w.turn.clone())
            .unwrap_or_default();
        timeout_at(self.until, turn.lock_owned()).await.ok()
    }

    pub async fn send(&self, packet: Packet) -> Result<(), Fault> {
        self.hub.send(packet, self.until).await
    }

    /// A new request id that starts with [`mark`](Self::mark).
    pub fn next_id(&self) -> String {
        let mut state = self.hub.state();
        state.asks = state.asks.wrapping_add(1);
        format!("{}{:x}", self.hub.mark, state.asks)
    }

    pub fn mark(&self) -> &str {
        &self.hub.mark
    }
}

#[cfg(test)]
mod tests {
    use otc_sim::mqtt::{MqttBroker, NodePace, NodeState, Rules, Seen, VirtualNode};

    use super::*;

    const PATIENCE: Duration = Duration::from_millis(500);

    fn quick() -> Limits {
        Limits {
            idle: Duration::from_millis(400),
            first_pause: Duration::from_millis(50),
            longest_pause: Duration::from_millis(200),
        }
    }

    fn settings(broker: &MqttBroker) -> Settings {
        let ep = Endpoint::new("127.0.0.1").with_port(broker.addr.port());
        Settings::of(&ep).unwrap()
    }

    fn subject(name: &str) -> Subject {
        Subject {
            heads: vec![format!("otc/v1/{name}/")],
            filters: vec![format!("otc/v1/{name}/status")],
            sort: |_, _| Keep::Last("status"),
        }
    }

    fn ours(broker: &MqttBroker) -> Vec<Seen> {
        let mut seen = broker.seen();
        seen.retain(|s| s.client().starts_with("otc") && s.client().len() == 19);
        seen
    }

    async fn soon(mut done: impl FnMut() -> bool) -> bool {
        for _ in 0..100 {
            if done() {
                return true;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        false
    }

    #[tokio::test]
    async fn the_connection_ends_with_the_questions_and_starts_again() {
        let broker = MqttBroker::start(([127, 0, 0, 1], 0), Rules::default())
            .await
            .unwrap();
        let ask = async |name| {
            let hub = Hub::with(settings(&broker), quick());
            Line::on(hub, subject(name), PATIENCE).await.map(drop)
        };
        for _ in 0..8 {
            assert_eq!(ask("a").await, Ok(()));
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        assert_eq!(broker.clients().len(), 1);
        assert!(soon(|| broker.clients().is_empty()).await);
        assert!(!locked(&HUBS).contains_key(&settings(&broker)));

        assert_eq!(ask("a").await, Ok(()));
        let connects = |s: &Seen| matches!(s, Seen::Connect { .. });
        assert_eq!(ours(&broker).into_iter().filter(connects).count(), 2);
    }

    #[tokio::test]
    async fn a_device_nobody_asks_for_is_let_go_while_others_stay() {
        let broker = MqttBroker::start(([127, 0, 0, 1], 0), Rules::default())
            .await
            .unwrap();
        let hub = Hub::with(settings(&broker), quick());
        let ask = |name| Line::on(hub.clone(), subject(name), PATIENCE);
        assert!(ask("gone").await.is_ok());
        let released = |s: &Seen| matches!(s, Seen::Unsubscribe { filter, .. } if filter == "otc/v1/gone/status");
        let mut done = false;
        for _ in 0..20 {
            assert!(ask("kept").await.is_ok());
            tokio::time::sleep(Duration::from_millis(50)).await;
            done |= ours(&broker).iter().any(released);
        }
        assert!(done);
        let names: Vec<String> = hub.state().watches.keys().cloned().collect();
        assert_eq!(names, ["otc/v1/kept/"]);
    }

    #[tokio::test]
    async fn a_forbidden_filter_does_not_reach_the_connection() {
        let broker = MqttBroker::start(([127, 0, 0, 1], 0), Rules::default())
            .await
            .unwrap();
        let hub = Hub::with(settings(&broker), Limits::default());
        assert!(Line::on(hub.clone(), subject("a"), PATIENCE).await.is_ok());
        let wrong = Subject {
            filters: vec!["#".into()],
            ..subject("b")
        };
        let answer = Line::on(hub.clone(), wrong, PATIENCE).await.map(drop);
        let blocked = matches!(&answer, Err(Fault::Device(DriverError::Blocked(_))));
        assert!(blocked, "{answer:?}");
        assert_eq!(hub.state().watches.len(), 1);
        assert!(Line::on(hub, subject("a"), PATIENCE).await.is_ok());
        let connects = |s: &Seen| matches!(s, Seen::Connect { .. });
        assert_eq!(ours(&broker).into_iter().filter(connects).count(), 1);
    }

    #[tokio::test]
    async fn after_a_break_it_connects_and_subscribes_again() {
        let broker = MqttBroker::start(([127, 0, 0, 1], 0), Rules::default())
            .await
            .unwrap();
        let _node = VirtualNode::start(
            broker.addr,
            "a",
            None,
            NodeState::filling(),
            NodePace::default(),
        );
        let limits = Limits {
            idle: Duration::from_secs(60),
            ..quick()
        };
        let hub = Hub::with(settings(&broker), limits);
        let status = async || {
            let line = Line::on(hub.clone(), subject("a"), PATIENCE).await?;
            line.stored(|m| m.last("status").map(|_| ())).await
        };
        assert!(soon(|| broker.retained("otc/v1/a/status").is_some()).await);
        assert_eq!(status().await, Ok(Some(())));
        broker.set_behavior(otc_sim::Behavior::Refusing);
        broker.cut_connections();
        assert!(soon(|| matches!(hub.state().link, Link::Down(_))).await);
        assert!(matches!(status().await, Err(Fault::Broker(_))));
        broker.set_behavior(otc_sim::Behavior::Normal);
        assert!(soon(|| matches!(hub.state().link, Link::Up(_))).await);
        assert_eq!(status().await, Ok(Some(())));
    }

    #[test]
    fn a_hub_does_not_outlive_its_runtime() {
        let runtime = || {
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap()
        };
        let first = runtime();
        let broker = first
            .block_on(MqttBroker::start(([127, 0, 0, 1], 0), Rules::default()))
            .unwrap();
        let settings = settings(&broker);
        let hub = first.block_on(async { Hub::with(settings.clone(), quick()) });
        drop(first);
        assert!(matches!(hub.state().link, Link::Ended));
        assert!(!locked(&HUBS).contains_key(&settings));
    }

    #[tokio::test(start_paused = true)]
    async fn memory_is_limited_and_knows_its_age() {
        let mut memory = Memory::default();
        let message = |retained| Message {
            payload: vec![0; 1000],
            at: Instant::now(),
            retained,
        };
        memory.opened = Some(Instant::now());
        memory.store(Keep::Last("status"), message(true));
        tokio::time::advance(Duration::from_secs(200)).await;
        assert!(!memory.alive());
        assert_eq!(memory.quiet(), Duration::from_secs(200));
        for _ in 0..100 {
            memory.store(Keep::Append("pins"), message(false));
        }
        assert_eq!(memory.all("pins").count(), MAX_LIST_BYTES / 1000);
        assert_eq!(memory.quiet(), Duration::ZERO);
        let asked = Instant::now() + Duration::from_secs(1);
        assert!(memory.since("pins", asked).is_none());
        memory.store(Keep::Last("pins"), message(false));
        assert_eq!(memory.all("pins").count(), 1);
    }
}
