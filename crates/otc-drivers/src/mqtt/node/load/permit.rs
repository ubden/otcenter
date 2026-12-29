//! The allow-list of the loader: three commands to the one board it was opened for. It
//! shares nothing with the list of the monitoring drivers but the shape of a packet.

use base64::{Engine, prelude::BASE64_STANDARD};
use otc_core::{DriverError, DriverResult, MaintenancePermit};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use super::{
    super::super::{hub::MAX_PAYLOAD, permit::Packet},
    job::{Job, Order, is_sha256, is_signature},
};

/// What the loader listens to, below `otc/v1/<name>/`.
pub const ANSWERS: [&str; 2] = ["status", "reply/+"];

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Load {
    v: u8,
    id: String,
    job: String,
    sig: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Restart {
    v: u8,
    id: String,
    load: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Confirm {
    v: u8,
    id: String,
    elf: String,
}

/// The three commands, before they are checked.
pub enum Command<'a> {
    Load(&'a Order),
    /// With the id of the load that is ready.
    Restart(&'a str),
    /// With the program that is to stay.
    Confirm(&'a str),
}

impl Command<'_> {
    pub fn packet(&self, board: &str, id: &str) -> Packet {
        let (v, id) = (1, id.to_owned());
        let (what, payload) = match self {
            Self::Load(order) => {
                let (job, sig) = order.parts();
                let (job, sig) = (job.into(), sig.into());
                ("load", serde_json::to_vec(&Load { v, id, job, sig }))
            }
            Self::Restart(load) => {
                let load = (*load).into();
                ("restart", serde_json::to_vec(&Restart { v, id, load }))
            }
            Self::Confirm(elf) => {
                let elf = (*elf).into();
                ("confirm", serde_json::to_vec(&Confirm { v, id, elf }))
            }
        };
        Packet::Publish {
            topic: format!("otc/v1/{board}/cmd/{what}"),
            // Text fields only, so writing cannot fail; an empty content would be blocked.
            payload: payload.unwrap_or_default(),
            qos: 1,
            retain: false,
        }
    }
}

/// A command that has passed the list. It has no place for a retained flag.
#[derive(Debug)]
pub struct Allowed {
    pub topic: String,
    pub payload: Vec<u8>,
}

/// The one board and the one permit of a loader.
#[derive(Clone)]
pub struct Rights {
    pub board: String,
    job_id: String,
    device_id: String,
}

impl Rights {
    pub fn new(board: &str, permit: &MaintenancePermit) -> Self {
        Self {
            board: board.into(),
            job_id: permit.job_id().into(),
            device_id: permit.device_id().into(),
        }
    }

    /// The only way to an [`Allowed`].
    pub fn allow(&self, permit: &MaintenancePermit, packet: Packet) -> DriverResult<Allowed> {
        if (permit.job_id(), permit.device_id()) != (&*self.job_id, &*self.device_id) {
            return Err(DriverError::Blocked(
                "with the permit of another load".into(),
            ));
        }
        check(&self.board, &packet)?;
        match packet {
            Packet::Publish { topic, payload, .. } => Ok(Allowed { topic, payload }),
            _ => Err(DriverError::Blocked("that is no command".into())),
        }
    }
}

/// Everything but the three commands to `board` and its answers is `Blocked`.
pub fn check(board: &str, packet: &Packet) -> DriverResult<()> {
    let head = format!("otc/v1/{board}/");
    let (allowed, topic) = match packet {
        Packet::Publish {
            topic,
            payload,
            qos,
            retain,
        } => {
            let known = topic
                .strip_prefix(&head)
                .is_some_and(|what| is_command(board, what, payload));
            (known && *qos == 1 && !retain, topic.as_str())
        }
        Packet::Subscribe(filters) => {
            let wrong = filters.iter().find(|f| {
                f.strip_prefix(&head)
                    .is_none_or(|what| !ANSWERS.contains(&what))
            });
            (wrong.is_none(), wrong.map_or("", String::as_str))
        }
        Packet::AllPins(topic, _) => (false, topic.as_str()),
        Packet::Unsubscribe(_) => (false, "unsubscribe"),
    };
    if allowed {
        return Ok(());
    }
    let topic: String = topic.chars().take(100).collect();
    Err(DriverError::Blocked(format!("MQTT load {topic:?}")))
}

fn is_command(board: &str, what: &str, payload: &[u8]) -> bool {
    match what {
        "cmd/load" => read::<Load>(payload).is_some_and(|c| {
            let job = serde_json::from_str::<Job>(&c.job);
            let sig = BASE64_STANDARD.decode(&c.sig);
            c.v == 1
                && is_id(&c.id)
                && job.is_ok_and(|j| j.device == board && j.check().is_ok())
                && sig.is_ok_and(|s| is_signature(&s))
        }),
        "cmd/restart" => {
            read::<Restart>(payload).is_some_and(|c| c.v == 1 && is_id(&c.id) && is_id(&c.load))
        }
        "cmd/confirm" => {
            read::<Confirm>(payload).is_some_and(|c| c.v == 1 && is_id(&c.id) && is_sha256(&c.elf))
        }
        _ => false,
    }
}

fn read<T: DeserializeOwned>(payload: &[u8]) -> Option<T> {
    let fits = payload.len() <= MAX_PAYLOAD;
    fits.then(|| serde_json::from_slice(payload).ok())?
}

fn is_id(id: &str) -> bool {
    (1..=32).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_hexdigit())
}
