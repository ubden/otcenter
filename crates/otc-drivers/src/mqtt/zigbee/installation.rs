//! Zigbee2MQTT itself: the program between the Zigbee stick and the MQTT broker.

use std::{collections::BTreeMap, time::Duration};

use async_trait::async_trait;
use otc_core::*;

use super::{
    super::{
        capability, forget_refusal,
        settings::{self, PORT, option_specs},
        text::{finding, metric},
        trouble::Fault,
    },
    Installation, backup, base_topic_spec,
    bridge::{Bridge, Voice},
    health::{duration, kept, no_installation, not_live, some_of},
    member::{Interview, Member},
    readings::Readings,
    text,
    wire::Info,
};

/// 2.x closes the network after 254 seconds by itself.
const LONG_PAIRING: Duration = Duration::from_secs(5 * 60);
const LONG_INTERVIEW: Duration = Duration::from_secs(3600);

/// An installation of Zigbee2MQTT.
pub struct Zigbee2MqttDriver {
    /// How long a backup may take. The files are read from the disk and the stick.
    pub patience: Duration,
}

impl Default for Zigbee2MqttDriver {
    fn default() -> Self {
        Self {
            patience: Duration::from_secs(120),
        }
    }
}

/// What belongs to one device has a code of its own and so an end of its own.
const UNREACHABLE: &str = "zigbee.unreachable.";
const INTERVIEW: &str = "zigbee.interview.";

struct Watched {
    ieee: String,
    name: String,
    topic: String,
}

struct Stuck {
    ieee: String,
    name: String,
    /// Failed, or open for longer than any interview takes.
    is_trouble: bool,
}

/// What the installation says about itself and its devices.
struct Overview {
    online: Option<bool>,
    voice: Voice,
    /// It has told its settings, among them which devices it follows.
    has_info: bool,
    restart: bool,
    pairing: bool,
    pairing_for: Option<Duration>,
    queue_grows: bool,
    uptime: Option<f64>,
    memory_mb: Option<f64>,
    members: Option<usize>,
    cut: bool,
    /// Devices whose interview is not finished.
    stuck: Vec<Stuck>,
    unsupported: Vec<String>,
    /// The devices whose reachability Zigbee2MQTT follows.
    watched: Vec<Watched>,
}

impl Overview {
    fn of(bridge: &Bridge, base: &str, listening: Duration) -> Self {
        let info = bridge.info.as_ref();
        let pulse = bridge.pulse();
        let members = || bridge.members.iter().flat_map(|m| m.all.values());
        let stuck = |m: &Member| Stuck {
            ieee: m.ieee.clone(),
            name: m.shown_name(),
            is_trouble: m.interview == Interview::Failed
                || bridge
                    .interviewed_for(&m.ieee)
                    .is_some_and(|t| t > LONG_INTERVIEW),
        };
        let watches = |m: &&Member| !m.disabled && info.is_some_and(|i| i.watches(&m.ieee));
        Self {
            online: bridge.online,
            voice: bridge.voice(listening),
            has_info: info.is_some(),
            restart: info.is_some_and(|i| i.restart),
            pairing: info.is_some_and(|i| i.pairing),
            pairing_for: bridge.pairing_for(),
            queue_grows: bridge.is_queue_growing(),
            uptime: pulse.and_then(|p| p.uptime),
            memory_mb: pulse.and_then(|p| p.memory_mb),
            members: bridge.members.as_ref().map(|m| m.all.len()),
            cut: bridge.members.as_ref().is_some_and(|m| m.cut),
            stuck: members()
                .filter(|m| m.interview != Interview::Done)
                .map(stuck)
                .collect(),
            unsupported: members()
                .filter(|m| !m.supported)
                .map(Member::shown_name)
                .collect(),
            watched: members()
                .filter(watches)
                .filter_map(|m| {
                    Some(Watched {
                        ieee: m.ieee.clone(),
                        name: m.shown_name(),
                        topic: m.topic(base).ok()?,
                    })
                })
                .collect(),
        }
    }
}

/// Which of the watched devices Zigbee2MQTT cannot reach.
#[derive(Default)]
struct RollCall<'a> {
    lost: Vec<&'a Watched>,
    /// Devices about which nothing was said.
    unknown: Vec<&'a Watched>,
    /// Devices whose topic this account may not read.
    hidden: usize,
}

async fn roll_call<'a>(
    place: &Installation,
    watched: &'a [Watched],
) -> Result<RollCall<'a>, Fault> {
    let begin = |w: &Watched| place.topic(format!("{}/availability", w.topic));
    let lines: Vec<_> = watched.iter().map(begin).collect::<Result<_, _>>()?;
    let mut call = RollCall::default();
    for (device, line) in watched.iter().zip(lines) {
        match line.ready().await {
            Ok(()) => {}
            Err(Fault::Device(DriverError::Protected(_))) => {
                call.hidden += 1;
                call.unknown.push(device);
                continue;
            }
            Err(e) => return Err(e),
        }
        let reach = line.stored(|m| m.picture::<Readings>()?.reach);
        match reach.await? {
            Some(true) => {}
            Some(false) => call.lost.push(device),
            None => call.unknown.push(device),
        }
    }
    Ok(call)
}

async fn health(ep: &Endpoint) -> Result<HealthReport, Fault> {
    let place = Installation::open(ep).await?;
    let seen = place
        .look(|b, listening| Overview::of(b, &place.base, listening))
        .await?;
    match seen.online {
        Some(true) => {}
        Some(false) => return Err(place.offline()),
        None => return Ok(kept(vec![no_installation()], Vec::new()).unsure()),
    }
    let call = roll_call(&place, &seen.watched).await?;
    Ok(judge(&seen, &call))
}

fn judge(seen: &Overview, call: &RollCall) -> HealthReport {
    use Severity::{Info, Warning};
    let mut found = Vec::new();
    match seen.voice {
        Voice::Live => {}
        Voice::NotYet => found.push(not_live()),
        Voice::Overdue(time) => {
            let time = duration(time);
            found.push(finding(
                Warning,
                "zigbee.silent",
                format!("Zigbee2MQTT çevrimiçi yazmış ama {} boyunca canlı ileti gelmedi. MQTT sunucusunda eski bir kayıt kalmış olabilir; Zigbee2MQTT'nin çalıştığını denetleyin.", time.tr),
                format!("Zigbee2MQTT has written that it is online, but nothing live came for {}. The broker may hold an old message; check that Zigbee2MQTT is running.", time.en),
            ));
        }
    }
    for Watched { ieee, name, .. } in &call.lost {
        found.push(finding(
            Warning,
            &format!("{UNREACHABLE}{ieee}"),
            format!("Zigbee2MQTT şu cihaza ulaşamıyor: {name}."),
            format!("Zigbee2MQTT cannot reach this device: {name}."),
        ));
    }
    if call.hidden > 0 {
        let count = call.hidden;
        found.push(finding(
            Info,
            "zigbee.hidden",
            format!("Bu hesap {count} cihazın erişilebilirlik (availability) konusunu okuyamıyor."),
            format!("This account may not read the availability topic of {count} devices."),
        ));
    }
    for Stuck {
        ieee,
        name,
        is_trouble,
    } in &seen.stuck
    {
        let code = format!("{INTERVIEW}{ieee}");
        found.push(match is_trouble {
            true => finding(
                Warning,
                &code,
                format!("Tanıma tamamlanmadı: {name}. Zigbee2MQTT arayüzünde yeniden tanıtın."),
                format!("The interview is not finished: {name}. Repeat it in the interface of Zigbee2MQTT."),
            ),
            // Told also before it takes too long, because our clock starts anew with every
            // connection, and an interview that hangs is not over by that.
            false => finding(
                Info,
                &code,
                format!("Zigbee2MQTT cihazı tanıyor: {name}."),
                format!("Zigbee2MQTT is interviewing the device: {name}."),
            ),
        });
    }
    if seen.pairing {
        let long = seen.pairing_for.filter(|t| *t > LONG_PAIRING).map(duration);
        found.push(match long {
            Some(time) => finding(
                Warning,
                "zigbee.pairing",
                format!("Ağ {} boyunca yeni cihazlara açık. Gerekmiyorsa Zigbee2MQTT arayüzünde kapatın.", time.tr),
                format!("The network has been open for new devices for {}. Close it in the interface of Zigbee2MQTT unless that is needed.", time.en),
            ),
            None => finding(
                Info,
                "zigbee.pairing",
                "Ağ şu anda yeni cihazlara açık.",
                "The network is open for new devices at the moment.",
            ),
        });
    }
    if seen.restart {
        found.push(finding(
            Info,
            "zigbee.restart",
            "Ayar değişti; Zigbee2MQTT yeniden başlatılınca geçerli olur.",
            "A setting was changed; it applies after a restart of Zigbee2MQTT.",
        ));
    }
    if !seen.unsupported.is_empty() {
        let names = some_of(&seen.unsupported);
        found.push(finding(
            Info,
            "zigbee.unsupported",
            format!("Zigbee2MQTT'nin tam desteklemediği cihazlar: {}.", names.tr),
            format!(
                "Devices that Zigbee2MQTT does not fully support: {}.",
                names.en
            ),
        ));
    }
    if seen.queue_grows {
        found.push(finding(
            Info,
            "zigbee.queue",
            "Zigbee2MQTT'de gönderilmeyi bekleyen ileti sayısı sürekli artıyor.",
            "The number of messages that wait in Zigbee2MQTT keeps growing.",
        ));
    }
    if seen.members.is_none() || seen.cut {
        let (tr, en) = match seen.cut {
            true => (
                "Cihaz listesi çok uzun; yalnızca baştaki cihazlara bakılıyor.",
                "The list of devices is very long; only the first ones are looked at.",
            ),
            false => (
                "Cihaz listesi gelmedi. Bu, cihaz olmadığı anlamına gelmez.",
                "The list of devices did not arrive. That does not mean that there are none.",
            ),
        };
        found.push(finding(Info, "zigbee.list", tr, en));
    }
    let metrics = metrics(seen, call);
    let mut open: Vec<_> = call
        .unknown
        .iter()
        .map(|w| format!("{UNREACHABLE}{}", w.ieee))
        .collect();
    if seen.members.is_none() || seen.cut {
        open.extend([UNREACHABLE, INTERVIEW].map(String::from));
    }
    if !seen.has_info {
        open.extend([UNREACHABLE, "zigbee.pairing"].map(String::from));
    }
    match seen.voice {
        Voice::Live => HealthReport::of_computer(found, metrics).unjudged(open),
        _ => kept(found, metrics).unsure(),
    }
}

fn metrics(seen: &Overview, call: &RollCall) -> Vec<Metric> {
    let watches = !seen.watched.is_empty() && call.hidden == 0;
    let all = [
        seen.members
            .map(|n| metric("devices", ("Cihaz sayısı", "Devices"), n as f64, "")),
        watches.then(|| {
            let label = ("Ulaşılamayan cihaz", "Unreachable devices");
            metric("devices_offline", label, call.lost.len() as f64, "")
        }),
        seen.uptime
            .map(|s| metric("uptime", ("Çalışma süresi", "Uptime"), s, "s")),
        seen.memory_mb.map(|mb| {
            let label = ("Kullanılan bellek", "Memory in use");
            metric("memory_used", label, mb, "MB")
        }),
    ];
    all.into_iter().flatten().collect()
}

pub fn identity(info: &Info) -> Identity {
    let stick = &info.coordinator;
    let extra = [
        ("coordinator", Some(stick.kind.clone())),
        ("coordinator_firmware", stick.revision.clone()),
        ("channel", info.channel.map(|c| c.to_string())),
        ("pan_id", info.pan.map(|p| p.to_string())),
    ];
    let extra = extra.into_iter().filter_map(|(key, value)| {
        let value = value.filter(|v| !v.is_empty())?;
        Some((key.to_owned(), value))
    });
    Identity {
        model: Some("Zigbee2MQTT".into()),
        firmware: Some(info.version.clone()),
        serial: stick.ieee.clone(),
        extra: extra.collect(),
        ..Identity::default()
    }
}

async fn fingerprint(ep: &Endpoint) -> Result<Fingerprint, Fault> {
    let place = Installation::open(ep).await?;
    let pages = place.look(|b, _| text::pages(b)).await?;
    let pages = pages.ok_or_else(|| place.unknown())?;
    let parts = pages.iter().map(|(name, page)| {
        let hash = sha256_hex(page.as_bytes());
        ((*name).to_owned(), hash)
    });
    let parts: BTreeMap<String, String> = parts.collect();
    let all: Vec<&str> = parts.values().map(String::as_str).collect();
    Ok(Fingerprint {
        method: "Zigbee2MQTT version, settings and device list without passwords".into(),
        value: sha256_hex(all.join("\n").as_bytes()),
        confidence: Confidence::Hint,
        parts,
    })
}

#[async_trait]
impl Driver for Zigbee2MqttDriver {
    fn info(&self) -> DriverInfo {
        DriverInfo {
            id: "zigbee2mqtt".into(),
            name: "Zigbee2MQTT".into(),
            transport: Transport::Mqtt,
            default_port: PORT,
            options: option_specs([base_topic_spec(), backup::spec()]),
            needs_credentials: true,
            capabilities: vec![
                capability(
                    Function::Identify,
                    "Sürüm, Zigbee çubuğunun türü, yazılımı ve adresi",
                    "Version, and kind, firmware and address of the Zigbee stick",
                ),
                capability(
                    Function::Health,
                    "Çalışıp çalışmadığı, eşleştirmeye açık kalması, yarım kalan tanımalar ve bekleyen yeniden başlatma. Ulaşılamayan cihazlar yalnızca Zigbee2MQTT'de erişilebilirlik (availability) açıksa görünür.",
                    "Whether it runs, a network left open for pairing, unfinished interviews and a pending restart. Unreachable devices only show if availability is turned on in Zigbee2MQTT.",
                ),
                capability(
                    Function::Fingerprint,
                    "Sürüm, ayarlar ve cihaz listesi. Değişen parola ya da anahtar görünmez.",
                    "Version, settings and device list. A changed password or key does not show.",
                ),
                capability(
                    Function::ProgramRead,
                    "data klasörünün ZIP yedeği; önce ayarlardan açılır. Zigbee2MQTT'nin durdurulması gerekmez. Yedekte ağ anahtarı ve parolalar vardır. Çubuğun ağı yalnızca bazı çubuklarda yedeklenir; eksikse sonuçta yazar.",
                    "ZIP copy of the data folder; has to be turned on in the settings first. Zigbee2MQTT need not be stopped. The copy holds the network key and passwords. Only some sticks can save their network; the result says so if it is missing.",
                ),
            ],
        }
    }

    async fn try_again(&self, ep: &Endpoint) {
        // Settings that cannot be read were never used to sign in.
        let _ = forget_refusal(ep);
    }

    async fn identify(&self, ep: &Endpoint) -> DriverResult<Identity> {
        let place = Installation::open(ep).await?;
        let found = place.look(|b, _| b.info.as_ref().map(identity)).await?;
        Ok(found.ok_or_else(|| place.unknown())?)
    }

    /// It is what stands behind the broker itself: that it is down does not show that the way
    /// to it works, and it has an alarm of its own.
    fn route(&self, ep: &Endpoint) -> Route {
        settings::route(ep)
    }

    async fn health(&self, ep: &Endpoint) -> DriverResult<HealthReport> {
        match health(ep).await {
            Err(Fault::Broker(trouble)) => Ok(trouble.report(ep)),
            other => Ok(other?),
        }
    }

    async fn fingerprint(&self, ep: &Endpoint) -> DriverResult<Fingerprint> {
        Ok(fingerprint(ep).await?)
    }

    async fn capture(&self, ep: &Endpoint, progress: &Progress) -> DriverResult<Capture> {
        backup::capture(ep, self.patience, progress).await
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};
    use tokio::time::{Instant, advance};

    use super::{super::super::hub::Picture, *};

    const MINUTE: Duration = Duration::from_secs(60);

    fn say(bridge: &mut Bridge, topic: &str, content: Value) {
        let text = content.to_string();
        assert!(bridge.take(topic, text.as_bytes(), Instant::now(), false));
    }

    fn told(bridge: &Bridge) -> (Contact, Vec<(String, Severity)>) {
        let seen = Overview::of(bridge, "z", Duration::ZERO);
        let report = judge(&seen, &RollCall::default());
        let found = report.diagnostics.into_iter();
        (
            report.contact,
            found.map(|d| (d.code, d.severity)).collect(),
        )
    }

    /// Findings that need more time than a test with a broker has.
    #[tokio::test(start_paused = true)]
    async fn what_lasts_too_long_becomes_a_warning() {
        let one = |code: &str, severity| (code.to_owned(), severity);
        let mut bridge = Bridge::default();
        say(&mut bridge, "state", json!({ "state": "online" }));
        let info = json!({ "version": "2.14.4", "coordinator": {}, "permit_join": true });
        say(&mut bridge, "info", info);
        let new = json!([{ "ieee_address": "0x00158d0001020304", "friendly_name": "a",
            "interview_state": "IN_PROGRESS" }]);
        say(&mut bridge, "devices", new);
        let pairing = |severity| one("zigbee.pairing", severity);
        let interview = |severity| one("zigbee.interview.0x00158d0001020304", severity);
        let new = vec![interview(Severity::Info), pairing(Severity::Info)];
        assert_eq!(told(&bridge), (Contact::Device, new));
        advance(6 * MINUTE).await;
        let long = vec![interview(Severity::Info), pairing(Severity::Warning)];
        assert_eq!(told(&bridge), (Contact::Device, long));

        // It hangs, and `online` stays at the broker.
        advance(56 * MINUTE).await;
        let (contact, found) = told(&bridge);
        assert_eq!(contact, Contact::Kept);
        assert_eq!(found[0], one("zigbee.silent", Severity::Warning));
        assert_eq!(found[1], interview(Severity::Warning));

        // It speaks again, and more and more messages wait.
        for queued in 0..5 {
            let report =
                json!({ "process": { "uptime_sec": queued }, "mqtt": { "queued": queued } });
            say(&mut bridge, "health", report);
        }
        let (contact, found) = told(&bridge);
        assert_eq!(contact, Contact::Device);
        assert_eq!(found.last(), Some(&one("zigbee.queue", Severity::Info)));
    }

    /// What nobody has heard about ends no warning.
    #[tokio::test(start_paused = true)]
    async fn silence_about_a_device_is_not_its_return() {
        let mut bridge = Bridge::default();
        say(&mut bridge, "state", json!({ "state": "online" }));
        let info = json!({ "version": "2.14.4", "coordinator": {},
            "config": { "availability": { "enabled": true } } });
        say(&mut bridge, "info", info);
        let open = |bridge: &Bridge, code: &str, is_known: bool| {
            let seen = Overview::of(bridge, "z", Duration::ZERO);
            let unknown = seen.watched.iter().filter(|_| !is_known).collect();
            let call = RollCall {
                unknown,
                ..RollCall::default()
            };
            judge(&seen, &call).leaves_open(code)
        };
        // Without the list nobody knows anything about any device.
        assert!(open(&bridge, "zigbee.unreachable.0x00158d0001020304", true));
        assert!(open(&bridge, "zigbee.interview.0x00158d0001020304", true));
        assert!(!open(&bridge, "zigbee.pairing", true));
        let one = json!([{ "ieee_address": "0x00158d0001020304", "friendly_name": "a" }]);
        say(&mut bridge, "devices", one);
        assert!(open(
            &bridge,
            "zigbee.unreachable.0x00158d0001020304",
            false
        ));
        assert!(!open(
            &bridge,
            "zigbee.unreachable.0x00158d0001020304",
            true
        ));
        assert!(!open(&bridge, "zigbee.interview.0x00158d0001020304", false));
        // A device that a very long list left out.
        bridge.members.as_mut().unwrap().cut = true;
        assert!(open(&bridge, "zigbee.unreachable.0x00158d0001020305", true));
        assert!(open(&bridge, "zigbee.interview.0x00158d0001020305", true));

        // Without its settings nobody knows which devices it follows.
        let mut bridge = Bridge::default();
        say(&mut bridge, "state", json!({ "state": "online" }));
        say(&mut bridge, "devices", json!([]));
        assert!(open(&bridge, "zigbee.pairing", true));
        assert!(open(&bridge, "zigbee.unreachable.0x00158d0001020304", true));
        assert!(!open(&bridge, "zigbee.interview.0x00158d0001020304", true));
    }
}
