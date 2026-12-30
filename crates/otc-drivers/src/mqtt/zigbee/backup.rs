//! One backup of an installation: the only request that is ever sent to Zigbee2MQTT.
//!
//! The request makes Zigbee2MQTT write its device list to the disk and read its stick, and
//! the answer shows the network key to everybody who may read the topic. So a person turns
//! it on first, it is sent once over a connection of its own, and never repeated.

use std::{
    borrow::Cow,
    collections::HashSet,
    sync::{LazyLock, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use base64::{Engine, engine::general_purpose::STANDARD};
use otc_core::{
    Artifact, ArtifactClass, Capture, DriverError, DriverResult, Endpoint, Function, OptionSpec,
    Progress, Text,
};
use rumqttc::{AsyncClient, Event, EventLoop, Packet as Incoming, SubscribeReasonCode};
use serde::Deserialize;
use tokio::{
    task::spawn_blocking,
    time::{Instant, timeout_at},
};

use super::{
    super::{
        hub::send,
        permit::{BACKUP_ANSWER, List, Packet, backup_request},
        settings::{Purpose, Settings, random},
        text::clean,
        trouble::{Fault, Trouble, Why},
    },
    Installation, archive, installation, text,
    wire::{Info, reach},
};

const OPTION: &str = "backup";
const ZIP: &str = "zigbee2mqtt.zip";
const TEXT: &str = "zigbee2mqtt.txt";

pub fn spec() -> OptionSpec {
    OptionSpec {
        key: OPTION.into(),
        label: Text::new("Yedek almaya izin ver", "Allow backups"),
        default: "off".into(),
        help: Text::new(
            "Zigbee2MQTT yedeği MQTT üzerinden gönderir. O anda bridge/response/backup konusunu okuyabilen herkes ağ anahtarını ve parolaları görür; TLS kapalıysa ağı dinleyen de görür. Açmadan önce sunucudaki okuma yetkilerini denetleyin.",
            "Zigbee2MQTT sends the backup over MQTT. Everybody who can read the topic bridge/response/backup at that moment sees the network key and the passwords, and without TLS so does anybody listening on the network. Check who may read at the broker before you turn this on.",
        ),
        ..Default::default()
    }
    .switch()
    .permits(Function::ProgramRead)
}

pub async fn capture(
    ep: &Endpoint,
    patience: Duration,
    progress: &Progress,
) -> DriverResult<Capture> {
    const STEPS: u32 = 3;
    if ep.options.get(OPTION).is_none_or(|v| v.trim() != "on") {
        return Err(DriverError::Precondition(
            "option backup is off; turn it on after reading its explanation".into(),
        ));
    }
    progress.step(0, STEPS, "Zigbee2MQTT");
    let place = Installation::open(ep).await?;
    let seen = place.look(|b, _| (b.online, b.info.clone().zip(text::pages(b))));
    let (online, seen) = seen.await?;
    if online == Some(false) {
        return Err(place.offline().into());
    }
    let (info, pages) = seen.ok_or_else(|| place.unknown())?;

    let settings = Settings::of(ep)?.used_for(Purpose::ZigbeeBackup);
    let _turn = Turn::take(format!("{}/{}", settings.address(), place.base))?;
    let mut link = Link::open(&place, &settings, ep.timeout).await?;
    progress.step(1, STEPS, ZIP);
    let zip = link.ask(patience).await?;
    drop(link);

    progress.step(2, STEPS, ZIP);
    let stick = info.coordinator.ieee.clone();
    let checked = spawn_blocking(move || {
        let has_coordinator = archive::check(&zip, stick.as_deref())?;
        Ok((zip, has_coordinator))
    });
    let checked: Result<_, String> = checked.await.map_err(failed)?;
    let (zip, has_coordinator) =
        checked.map_err(|why| DriverError::Protocol(format!("the backup is not usable: {why}")))?;
    let restorable = has_coordinator && info.coordinator.is_restorable();
    let artifacts = vec![
        Artifact::new(ZIP, ArtifactClass::SecurityMetadata, zip),
        Artifact::new(
            TEXT,
            ArtifactClass::Configuration,
            text::whole(&pages).into_bytes(),
        ),
    ];
    progress.step(STEPS, STEPS, "Zigbee2MQTT");
    Ok(Capture {
        identity: installation::identity(&info),
        included: artifacts.iter().map(|a| a.class).collect(),
        artifacts,
        missing: missing(&info, restorable, settings.is_encrypted()),
        restorable,
    })
}

fn missing(info: &Info, restorable: bool, encrypted: bool) -> Vec<Text> {
    let mut all = Vec::new();
    if restorable {
        all.push(Text::new(
            "Belgeye göre cihazlar aynı türden bir çubuğa eşleştirme yapılmadan geri gelir; bu, gerçek çubukla denenmedi.",
            "According to the documentation the devices come back on a stick of the same kind without pairing; this was not tried with a real stick.",
        ));
    } else {
        let kind = match &*info.coordinator.kind {
            "" => "?",
            kind => kind,
        };
        all.push(Text::new(
            format!("Zigbee çubuğunun ({kind}) ağ yedeği alınamadı. Çubuk bozulursa cihazların yeniden eşleştirilmesi gerekebilir."),
            format!("The network of the Zigbee stick ({kind}) could not be saved. If the stick breaks, the devices may have to be paired again."),
        ));
    }
    all.push(Text::new(
        "Çubuğun yazılımı, data klasörünün dışındaki sertifikalar, ZIGBEE2MQTT_CONFIG_ ile başlayan ortam değişkenleri ve Home Assistant eklentisinin kendi ayarları.",
        "The firmware of the stick, certificates outside the data folder, environment variables that begin with ZIGBEE2MQTT_CONFIG_ and the settings of the Home Assistant add-on.",
    ));
    if !encrypted {
        all.push(Text::new(
            "Dikkat: MQTT bağlantısı şifreli değil. Yedek, ağ anahtarı ve parolalarla birlikte ağdan açık geçti.",
            "Caution: the MQTT connection is not encrypted. The backup crossed the network in the open, with the network key and the passwords.",
        ));
    }
    all
}

/// One backup at a time for each installation: Zigbee2MQTT has no lock of its own.
struct Turn(String);

static BUSY: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Mutex::default);

fn busy() -> MutexGuard<'static, HashSet<String>> {
    BUSY.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Turn {
    fn take(name: String) -> DriverResult<Self> {
        if !busy().insert(name.clone()) {
            return Err(DriverError::Precondition(
                "a backup of this installation is already running".into(),
            ));
        }
        Ok(Self(name))
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        busy().remove(&self.0);
    }
}

/// The connection for one backup. The shared one would break at such a long message, and
/// with it every device behind the broker.
struct Link {
    client: AsyncClient,
    events: EventLoop,
    base: String,
    broker: String,
}

impl Link {
    /// Listens for the answer and makes sure that Zigbee2MQTT is there to give one.
    async fn open(
        place: &Installation,
        settings: &Settings,
        patience: Duration,
    ) -> Result<Self, Fault> {
        let until = Instant::now() + patience;
        let broker = settings.name();
        let trouble = |why| {
            let broker = settings.name();
            Fault::Broker(Trouble { broker, why })
        };
        let (client, events) = settings.client().map_err(|e| trouble(Why::of_tls(&e)))?;
        let mut link = Self {
            client,
            events,
            base: place.base.clone(),
            broker,
        };
        let filters = vec![link.topic("bridge/state"), link.topic(BACKUP_ANSWER)];
        link.send(Packet::Subscribe(filters)).await?;
        let (mut granted, mut online) = (false, None);
        while !granted || online.is_none() {
            let packet = match timeout_at(until, link.next()).await {
                Ok(packet) => packet.map_err(Fault::Broker)?,
                Err(_) if granted => return Err(place.unknown()),
                Err(_) => return Err(trouble(Why::Silent)),
            };
            match packet {
                Incoming::SubAck(ack) => {
                    let open =
                        |c: &SubscribeReasonCode| matches!(c, SubscribeReasonCode::Success(_));
                    if !ack.return_codes.iter().all(open) {
                        return Err(DriverError::Protected(format!(
                            "the MQTT broker does not let this account read {}",
                            link.topic(BACKUP_ANSWER)
                        ))
                        .into());
                    }
                    granted = true;
                }
                Incoming::Publish(p) if *p.topic == *link.topic("bridge/state").as_bytes() => {
                    online = reach(&p.payload);
                }
                _ => {}
            }
        }
        match online {
            Some(true) => Ok(link),
            _ => Err(place.offline()),
        }
    }

    fn topic(&self, tail: &str) -> String {
        format!("{}/{tail}", self.base)
    }

    async fn send(&self, packet: Packet) -> DriverResult<()> {
        let list = List::ZigbeeBackup(&self.base);
        send(&self.client, list, packet).await.map(|_| ())
    }

    async fn next(&mut self) -> Result<Incoming, Trouble> {
        loop {
            match self.events.poll().await {
                Ok(Event::Incoming(packet)) => return Ok(packet),
                Ok(_) => {}
                Err(e) => {
                    return Err(Trouble {
                        broker: self.broker.clone(),
                        why: Why::of(&e).unwrap_or(Why::Refused),
                    });
                }
            }
        }
    }

    /// Asks once. Whatever goes wrong from here on must not look like trouble that passes,
    /// because then the plan for backups would ask again within the hour.
    async fn ask(&mut self, patience: Duration) -> DriverResult<Vec<u8>> {
        let failed_with = |text: String| Err(DriverError::Precondition(text));
        let id = format!("{:016x}", random());
        self.send(backup_request(&self.base, &id)).await?;
        let until = Instant::now() + patience;
        let (state, answer) = (self.topic("bridge/state"), self.topic(BACKUP_ANSWER));
        // A flood of messages must not hold up the time.
        while Instant::now() < until {
            let packet = match timeout_at(until, self.next()).await {
                Err(_) => break,
                Ok(Ok(packet)) => packet,
                Ok(Err(trouble)) => {
                    return failed_with(match trouble.why {
                        Why::Oversized(_) => "the backup is larger than 32 MB".into(),
                        _ => format!(
                            "the connection ended before the backup came. {}",
                            trouble.text().en
                        ),
                    });
                }
            };
            let Incoming::Publish(message) = packet else {
                continue;
            };
            // Stored messages belong to another time.
            if message.retain {
                continue;
            }
            if *message.topic == *state.as_bytes() && reach(&message.payload) == Some(false) {
                return failed_with(
                    "Zigbee2MQTT lost its connection while it sent the backup. The answer may be larger than the MQTT broker allows (max_packet_size)".into(),
                );
            }
            if *message.topic == *answer.as_bytes() {
                let id = id.clone();
                let read = spawn_blocking(move || understand(&message.payload, &id));
                if let Some(zip) = read.await.map_err(failed)? {
                    return zip;
                }
            }
        }
        failed_with(format!(
            "Zigbee2MQTT gave no answer within {} seconds. It may not be running any more, or this account may not be allowed to write to {}/bridge/request/backup",
            patience.as_secs(),
            self.base
        ))
    }
}

/// A thread of ours broke down.
fn failed(_: tokio::task::JoinError) -> DriverError {
    DriverError::Protocol("the backup could not be read".into())
}

#[derive(Deserialize)]
struct Answer<'a> {
    #[serde(borrow)]
    status: Cow<'a, str>,
    #[serde(borrow)]
    transaction: Cow<'a, str>,
    #[serde(borrow, default)]
    error: Cow<'a, str>,
    #[serde(borrow, default)]
    data: Data<'a>,
}

#[derive(Default, Deserialize)]
struct Data<'a> {
    /// Base64.
    #[serde(borrow, default)]
    zip: Cow<'a, str>,
}

/// `None` for an answer to somebody else and for one that says nothing.
fn understand(payload: &[u8], id: &str) -> Option<DriverResult<Vec<u8>>> {
    let answer: Answer = serde_json::from_slice(payload).ok()?;
    if answer.transaction != id {
        return None;
    }
    match &*answer.status {
        "ok" if !answer.data.zip.is_empty() => {
            let zip = STANDARD.decode(answer.data.zip.as_bytes());
            Some(zip.map_err(|_| DriverError::Protocol("the backup arrived damaged".into())))
        }
        "error" => Some(Err(DriverError::Protocol(format!(
            "Zigbee2MQTT could not make a backup: {}",
            clean(&answer.error, 200)
        )))),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_our_own_answer_counts() {
        let of = |text: &str| understand(text.as_bytes(), "7f3a9c");
        let ok = r#"{"data":{"zip":"UEs="},"status":"ok","transaction":"7f3a9c"}"#;
        assert_eq!(of(ok), Some(Ok(b"PK".to_vec())));
        for other in [
            &ok.replace("7f3a9c", "7f3a9d"),
            &ok.replace(r#","transaction":"7f3a9c""#, ""),
            &ok.replace("ok", "maybe"),
            &ok.replace("UEs=", ""),
            &ok.replace(r#"{"zip":"UEs="}"#, "[]"),
            &ok[..ok.len() - 1],
            "",
            "[]",
        ] {
            assert_eq!(of(other), None, "{other}");
        }
        let cut = of(&ok.replace("UEs=", "UEs"));
        assert!(matches!(cut, Some(Err(DriverError::Protocol(_)))));
        let refused =
            r#"{"data":{},"status":"error","error":"no\u001b[2J space","transaction":"7f3a9c"}"#;
        let Some(Err(e)) = of(refused) else {
            panic!("the refusal was not understood");
        };
        assert!(e.to_string().ends_with("no[2J space"), "{e}");
    }

    #[test]
    fn a_second_backup_waits_for_the_first_to_end() {
        let first = Turn::take("broker/z".into()).unwrap();
        assert!(Turn::take("broker/z".into()).is_err());
        assert!(Turn::take("broker/other".into()).is_ok());
        drop(first);
        assert!(Turn::take("broker/z".into()).is_ok());
    }
}
