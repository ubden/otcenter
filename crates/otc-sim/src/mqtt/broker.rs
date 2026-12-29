//! A small MQTT 3.1.1 broker: will, retained messages, QoS 0 and 1, wildcards,
//! accounts and closed topics. It keeps no sessions and repeats nothing.

use std::{
    collections::{BTreeMap, VecDeque},
    io,
    net::SocketAddr,
    sync::{Arc, Mutex},
    time::Duration,
};

use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    sync::{mpsc, watch},
    task::{JoinHandle, JoinSet},
};

use super::packet::{Connect, Packet, Publish, decode, encode, matches};
use crate::Behavior;

/// A broker in the demo plant runs for days, so only the latest requests are kept.
const MAX_SEEN: usize = 10_000;

/// Who may do what. Without any account everybody is let in.
#[derive(Debug, Clone, Default)]
pub struct Rules {
    /// User name and password. In our own contract every board has its own.
    pub accounts: Vec<(String, String)>,
    /// Users that may write nothing; as with Mosquitto their messages are confirmed and
    /// thrown away.
    pub read_only: Vec<String>,
    /// Subscriptions that are refused.
    pub closed: Vec<String>,
}

/// Something a client asked of the broker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Seen {
    Connect {
        client: String,
        user: Option<String>,
        has_will: bool,
        accepted: bool,
    },
    Publish {
        client: String,
        topic: String,
        payload: Vec<u8>,
        qos: u8,
        retain: bool,
    },
    Subscribe {
        client: String,
        filter: String,
    },
    Unsubscribe {
        client: String,
        filter: String,
    },
}

impl Seen {
    pub fn client(&self) -> &str {
        match self {
            Self::Connect { client, .. }
            | Self::Publish { client, .. }
            | Self::Subscribe { client, .. }
            | Self::Unsubscribe { client, .. } => client,
        }
    }
}

struct Session {
    number: u64,
    client: String,
    filters: Vec<(String, u8)>,
    out: mpsc::UnboundedSender<Packet>,
}

#[derive(Default)]
struct State {
    behavior: Behavior,
    rules: Rules,
    retained: BTreeMap<String, Vec<u8>>,
    sessions: Vec<Session>,
    opened: u64,
    seen: VecDeque<Seen>,
}

impl State {
    fn note(&mut self, seen: Seen) {
        if self.seen.len() == MAX_SEEN {
            self.seen.pop_front();
        }
        self.seen.push_back(seen);
    }

    fn deliver(&mut self, message: &Publish) {
        if message.retain {
            if message.payload.is_empty() {
                self.retained.remove(&message.topic);
            } else {
                self.retained
                    .insert(message.topic.clone(), message.payload.clone());
            }
        }
        for session in &self.sessions {
            let granted = session
                .filters
                .iter()
                .filter(|(f, _)| matches(f, &message.topic))
                .map(|(_, qos)| *qos)
                .max();
            if let Some(qos) = granted {
                let _ = session.out.send(Packet::Publish(Publish {
                    qos: qos.min(message.qos),
                    // Only what was stored before the subscription is marked as retained.
                    retain: false,
                    ..message.clone()
                }));
            }
        }
    }
}

struct Shared {
    state: Mutex<State>,
    /// Counts up to end every open connection.
    cut: watch::Sender<u32>,
}

/// A running broker. Dropping it closes the port and all connections.
pub struct MqttBroker {
    pub addr: SocketAddr,
    shared: Arc<Shared>,
    task: JoinHandle<()>,
}

impl Drop for MqttBroker {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl MqttBroker {
    /// `127.0.0.1:0` picks a free port.
    pub async fn start(addr: impl Into<SocketAddr>, rules: Rules) -> io::Result<Self> {
        let listener = TcpListener::bind(addr.into()).await?;
        let addr = listener.local_addr()?;
        let shared = Arc::new(Shared {
            state: Mutex::new(State {
                rules,
                ..State::default()
            }),
            cut: watch::Sender::new(0),
        });
        let served = shared.clone();
        let task = tokio::spawn(async move {
            let mut connections = JoinSet::new();
            loop {
                tokio::select! {
                    accepted = listener.accept() => match accepted {
                        Ok((stream, _)) => { connections.spawn(serve(served.clone(), stream)); }
                        Err(_) => tokio::task::yield_now().await,
                    },
                    Some(_) = connections.join_next() => {}
                }
            }
        });
        Ok(Self { addr, shared, task })
    }

    pub fn set_behavior(&self, b: Behavior) {
        self.shared.state.lock().unwrap().behavior = b;
    }

    /// Ends every connection at once, as a restart of the broker does.
    pub fn cut_connections(&self) {
        self.shared.cut.send_modify(|n| *n += 1);
    }

    /// Hands out a message as if some client had sent it.
    pub fn publish(&self, topic: &str, payload: impl Into<Vec<u8>>, retain: bool) {
        self.shared.state.lock().unwrap().deliver(&Publish {
            topic: topic.into(),
            payload: payload.into(),
            qos: 0,
            retain,
            id: 0,
        });
    }

    pub fn retained(&self, topic: &str) -> Option<Vec<u8>> {
        self.shared
            .state
            .lock()
            .unwrap()
            .retained
            .get(topic)
            .cloned()
    }

    /// What clients have asked for so far, in order: the last 10,000 requests.
    pub fn seen(&self) -> Vec<Seen> {
        self.shared
            .state
            .lock()
            .unwrap()
            .seen
            .iter()
            .cloned()
            .collect()
    }

    /// Names of the clients that are connected now.
    pub fn clients(&self) -> Vec<String> {
        let state = self.shared.state.lock().unwrap();
        state.sessions.iter().map(|s| s.client.clone()).collect()
    }
}

/// Reads packets from a stream that may deliver them in any portions.
struct Inlet<R> {
    stream: R,
    buf: Vec<u8>,
}

impl<R: AsyncReadExt + Unpin> Inlet<R> {
    async fn next(&mut self) -> Option<Packet> {
        let mut chunk = [0u8; 4096];
        loop {
            match decode(&mut self.buf) {
                Ok(Some(p)) => return Some(p),
                Ok(None) => {}
                Err(_) => return None,
            }
            match self.stream.read(&mut chunk).await {
                Ok(0) | Err(_) => return None,
                Ok(n) => self.buf.extend_from_slice(&chunk[..n]),
            }
        }
    }
}

async fn serve(shared: Arc<Shared>, stream: TcpStream) {
    let behavior = || shared.state.lock().unwrap().behavior;
    if behavior() == Behavior::Refusing {
        return;
    }
    let _ = stream.set_nodelay(true);
    let mut cut = shared.cut.subscribe();
    let (read, mut write) = stream.into_split();
    let mut inlet = Inlet {
        stream: read,
        buf: Vec::new(),
    };
    let Some(Packet::Connect(hello)) = inlet.next().await else {
        return;
    };
    let code = admit(&shared, &hello);
    if behavior() == Behavior::Silent {
        // Holds the connection open without a word until the client gives up.
        while inlet.next().await.is_some() {}
        return;
    }
    let greeting = encode(&Packet::ConnAck(code));
    if behavior() == Behavior::Truncated {
        let _ = write.write_all(&greeting[..2]).await;
        return;
    }
    if write.write_all(&greeting).await.is_err() || code != 0 {
        return;
    }

    let (out, mut outbox) = mpsc::unbounded_channel();
    let number = {
        let mut state = shared.state.lock().unwrap();
        state.opened += 1;
        let number = state.opened;
        // A second client with the same name takes the place of the first.
        state.sessions.retain(|s| s.client != hello.client);
        state.sessions.push(Session {
            number,
            client: hello.client.clone(),
            filters: Vec::new(),
            out: out.clone(),
        });
        number
    };
    drop(out);

    let patience = match hello.keep_alive {
        0 => Duration::from_secs(u32::MAX.into()),
        s => Duration::from_millis(u64::from(s) * 1500),
    };
    let listen = async {
        loop {
            match tokio::time::timeout(patience, inlet.next()).await {
                Ok(Some(Packet::Disconnect)) => return true,
                Ok(Some(packet)) => {
                    if behavior() != Behavior::Silent {
                        handle(&shared, number, &hello, packet);
                    }
                }
                _ => return false,
            }
        }
    };
    let speak = async {
        let mut next_id = 0u16;
        while let Some(mut packet) = outbox.recv().await {
            if let Packet::Publish(p) = &mut packet
                && p.qos > 0
            {
                next_id = next_id.checked_add(1).unwrap_or(1);
                p.id = next_id;
            }
            if behavior() == Behavior::Silent {
                continue;
            }
            let bytes = encode(&packet);
            if behavior() == Behavior::Truncated {
                let _ = write.write_all(&bytes[..bytes.len() / 2]).await;
                return;
            }
            if write.write_all(&bytes).await.is_err() {
                return;
            }
        }
    };
    let polite = tokio::select! {
        polite = listen => polite,
        () = speak => false,
        _ = cut.changed() => false,
    };

    let mut state = shared.state.lock().unwrap();
    state.sessions.retain(|s| s.number != number);
    if let Some(will) = hello.will.filter(|_| !polite) {
        state.deliver(&Publish {
            topic: will.topic,
            payload: will.payload,
            qos: will.qos,
            retain: will.retain,
            id: 0,
        });
    }
}

/// The return code of CONNACK.
fn admit(shared: &Shared, hello: &Connect) -> u8 {
    let mut state = shared.state.lock().unwrap();
    let accounts = &state.rules.accounts;
    let known = accounts.iter().any(|(user, password)| {
        hello.user.as_deref() == Some(user)
            && hello.password.as_deref() == Some(password.as_bytes())
    });
    let code = if known || accounts.is_empty() { 0 } else { 5 };
    state.note(Seen::Connect {
        client: hello.client.clone(),
        user: hello.user.clone(),
        has_will: hello.will.is_some(),
        accepted: code == 0,
    });
    code
}

fn handle(shared: &Shared, number: u64, hello: &Connect, packet: Packet) {
    let mut state = shared.state.lock().unwrap();
    let state = &mut *state;
    let Some(at) = state.sessions.iter().position(|s| s.number == number) else {
        return;
    };
    let out = state.sessions[at].out.clone();
    let client = hello.client.clone();
    match packet {
        Packet::Publish(p) => {
            state.note(Seen::Publish {
                client,
                topic: p.topic.clone(),
                payload: p.payload.clone(),
                qos: p.qos,
                retain: p.retain,
            });
            if p.qos == 1 {
                let _ = out.send(Packet::PubAck(p.id));
            }
            let read_only = &state.rules.read_only;
            if !hello.user.as_ref().is_some_and(|u| read_only.contains(u)) {
                state.deliver(&p);
            }
        }
        Packet::Subscribe(id, filters) => {
            let mut codes = Vec::new();
            let mut stored = Vec::new();
            for (filter, qos) in filters {
                state.note(Seen::Subscribe {
                    client: client.clone(),
                    filter: filter.clone(),
                });
                if state.rules.closed.contains(&filter) {
                    codes.push(0x80);
                    continue;
                }
                let qos = qos.min(1);
                codes.push(qos);
                for (topic, payload) in &state.retained {
                    if matches(&filter, topic) {
                        stored.push(Packet::Publish(Publish {
                            topic: topic.clone(),
                            payload: payload.clone(),
                            qos,
                            retain: true,
                            id: 0,
                        }));
                    }
                }
                let session = &mut state.sessions[at];
                session.filters.retain(|(f, _)| *f != filter);
                session.filters.push((filter, qos));
            }
            let _ = out.send(Packet::SubAck(id, codes));
            for p in stored {
                let _ = out.send(p);
            }
        }
        Packet::Unsubscribe(id, filters) => {
            for filter in filters {
                state.sessions[at].filters.retain(|(f, _)| *f != filter);
                state.note(Seen::Unsubscribe {
                    client: client.clone(),
                    filter,
                });
            }
            let _ = out.send(Packet::UnsubAck(id));
        }
        Packet::PingReq => {
            let _ = out.send(Packet::PingResp);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_seen_does_not_grow_without_end() {
        let mut state = State::default();
        for i in 0..MAX_SEEN + 5 {
            state.note(Seen::Subscribe {
                client: i.to_string(),
                filter: String::new(),
            });
        }
        assert_eq!(state.seen.len(), MAX_SEEN);
        assert_eq!(state.seen[0].client(), "5");
    }
}
