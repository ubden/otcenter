//! Boards with Tasmota behind an MQTT broker. Whoever may write to the topic of such a
//! board may also switch its relays, so only the questions in
//! [`QUESTIONS`](super::permit::QUESTIONS) ever leave, and `GPIO 255` where it is one.

pub(crate) mod health;
pub(crate) mod wire;

use std::{collections::BTreeMap, time::Duration};

use async_trait::async_trait;
use otc_core::*;
use tokio::time::Instant;

use super::{
    capability,
    hub::{Line, Memory, Sort, Subject},
    node::select,
    permit::{self, OnlyLists, Packet, Release, TASMOTA_ANSWERS, is_level},
    settings::{self, PORT, option_specs},
    text::{cleaned, finding, metric},
    trouble::{Fault, gone},
};
use wire::{Device, Firmware, Network, Parameters, Running, UNREADABLE, part};

/// Boards with Tasmota.
pub struct TasmotaDriver;

pub const FULL_TOPIC: &str = "%prefix%/%topic%/";

/// Changing the function of a pin restarts the board, so the list may be this old.
const FUNCTIONS_AGE: Duration = Duration::from_secs(60);
/// Older releases answer `GPIORead` with "Unknown" and blink their LED about it.
const GPIO_READ: Release = (13, 3, 0);
/// Tasmota itself has room for 150 characters in a whole topic.
const MAX_PATH: usize = 150;

/// The topics of one board.
#[derive(Debug, PartialEq, Eq)]
struct Topics {
    /// FullTopic with the name filled in, closing `/` included.
    pattern: String,
    device: String,
}

impl Topics {
    fn of(ep: &Endpoint) -> DriverResult<Self> {
        let option = |key: &str| ep.options.get(key).map_or("", |v| v.trim());
        let wrong = |text: &str| Err(DriverError::Precondition(text.into()));
        let device = option("device");
        if device.is_empty() || !device.split('/').all(is_level) {
            return wrong("option device: the Topic of the board, without spaces, + # and %");
        }
        if device == permit::EVERYBODY {
            return wrong("option device: this is the group of all boards, not a single one");
        }
        let full = match option("full_topic") {
            "" => FULL_TOPIC,
            other => other,
        };
        let once = |token: &str| full.matches(token).count() == 1;
        let mut pattern = full.replace("%topic%", device);
        if !pattern.ends_with('/') {
            pattern.push('/');
        }
        let plain = pattern.replace("%prefix%", "cmnd");
        let valid = plain.len() <= MAX_PATH
            && once("%prefix%")
            && once("%topic%")
            && plain.trim_end_matches('/').split('/').all(is_level);
        if !valid {
            return wrong("option full_topic: %prefix% and %topic% have to appear once each");
        }
        let topics = Self {
            pattern,
            device: device.into(),
        };
        let filters = Packet::Subscribe(topics.subject().filters);
        if [filters, topics.question("Status", "0")]
            .iter()
            .any(|p| permit::check(p).is_err())
        {
            return wrong(
                "options device and full_topic: %prefix% has to stand alone between two /, and the topic has to be one of Tasmota",
            );
        }
        Ok(topics)
    }

    fn question(&self, command: &str, content: &str) -> Packet {
        Packet::Publish {
            topic: self.head("cmnd") + command,
            payload: content.into(),
            qos: 0,
            retain: false,
        }
    }

    /// Asks for the functions of the pins in the widest way that changes nothing.
    fn functions(&self, firmware: &Firmware) -> Packet {
        let hardware = firmware.hardware.as_deref().unwrap_or_default();
        match OnlyLists::of(firmware.release(), hardware) {
            Some(proof) => Packet::AllPins(self.head("cmnd") + "GPIO", proof),
            None => self.question("GPIO", ""),
        }
    }

    fn head(&self, prefix: &str) -> String {
        self.pattern.replace("%prefix%", prefix)
    }

    fn subject(&self) -> Subject {
        let (stat, tele) = (self.head("stat"), self.head("tele"));
        let filters = TASMOTA_ANSWERS.iter().map(|what| match *what {
            "LWT" | "STATE" => format!("{tele}{what}"),
            _ => format!("{stat}{what}"),
        });
        Subject {
            filters: filters.collect(),
            heads: vec![stat, tele],
            sort: Sort::Slots(wire::sort),
        }
    }
}

/// Whether these options name a board the driver can address.
pub fn is_readable(options: &BTreeMap<String, String>) -> bool {
    let mut ep = Endpoint::new("");
    ep.options = options.clone();
    Topics::of(&ep).is_ok()
}

struct Board {
    line: Line,
    topics: Topics,
}

impl Board {
    async fn open(ep: &Endpoint) -> Result<Self, Fault> {
        let topics = Topics::of(ep)?;
        Ok(Self {
            line: Line::open(ep, topics.subject()).await?,
            topics,
        })
    }

    /// Asks and waits until `look` has all it needs; `None` when the board is said to be
    /// connected but does not answer.
    async fn ask<T>(
        &self,
        questions: impl IntoIterator<Item = Packet>,
        look: impl Fn(&Memory, Instant) -> Option<T>,
    ) -> Result<Option<T>, Fault> {
        let Some(_turn) = self.line.turn().await else {
            return Ok(None);
        };
        let asked = Instant::now();
        for question in questions {
            self.line.send(question).await?;
        }
        let name = &self.topics.device;
        let answer = self
            .line
            .wait(|m| {
                let offline = m.last("lwt").is_some_and(|l| l.payload == b"Offline");
                if offline {
                    return Some(Err(gone(format!(
                        "the board {name} has lost its connection to the MQTT broker"
                    ))));
                }
                look(m, asked).map(Ok)
            })
            .await?;
        if let Some(found) = answer {
            return found.map(Some);
        }
        let traces = |m: &Memory| {
            let unreadable = m.since(UNREADABLE, asked).is_some();
            Some((unreadable, m.last("lwt").is_some() || m.alive()))
        };
        match self.line.wait(traces).await? {
            Some((true, _)) => Err(self.foreign().into()),
            Some((_, true)) => Ok(None),
            _ => Err(gone(format!(
                "no board with the topic {name} is known to this MQTT broker, or this account may not read its topics"
            ))),
        }
    }

    async fn firmware(&self) -> Result<Firmware, Fault> {
        let question = self.topics.question("Status", "2");
        let answer = self.ask([question], |m, asked| {
            Some(part(&m.since("firmware", asked)?.payload, "StatusFWR"))
        });
        let firmware = answer.await?.ok_or_else(|| self.unanswered())?;
        Ok(firmware.ok_or_else(|| self.foreign())?)
    }

    fn foreign(&self) -> DriverError {
        DriverError::Protocol(format!(
            "the answer of the board {} is not the one of Tasmota",
            self.topics.device
        ))
    }

    fn unanswered(&self) -> DriverError {
        DriverError::Precondition(format!(
            "the board {} is connected but does not answer; it may be busy, or this account may not write to {}",
            self.topics.device,
            self.topics.head("cmnd")
        ))
    }

    async fn health(&self) -> Result<HealthReport, Fault> {
        // The crash record is only sent when there is one, so it is asked for before
        // the answer that always comes.
        let questions = ["1", "12", "11"].map(|n| self.topics.question("Status", n));
        let answer = self
            .ask(questions, |m, asked| {
                let running = m.since("running", asked)?;
                let of = |slot| m.since(slot, asked);
                Some((
                    part(&running.payload, "StatusSTS"),
                    of("parameters").and_then(|p| part(&p.payload, "StatusPRM")),
                    of("crash").is_some(),
                ))
            })
            .await?;
        if let Some((running, parameters, crash)) = answer {
            let running = running.ok_or_else(|| self.foreign())?;
            return Ok(judge(&running, parameters.as_ref(), crash, true));
        }
        let state: Option<(Option<Running>, bool)> = self
            .line
            .wait(|m| {
                let state = m
                    .last("state")
                    .filter(|s| !s.retained && s.at.elapsed() < wire::STATE_AGE);
                let heard = m.alive() && m.quiet() < wire::STATE_AGE;
                Some((
                    state.and_then(|s| serde_json::from_slice(&s.payload).ok()),
                    heard,
                ))
            })
            .await?;
        let (running, heard) = state.unwrap_or_default();
        let report = judge(&running.unwrap_or_default(), None, false, false);
        Ok(HealthReport {
            contact: if heard {
                Contact::Device
            } else {
                Contact::Kept
            },
            ..report
        })
    }
}

fn judge(
    running: &Running,
    parameters: Option<&Parameters>,
    crash: bool,
    answered: bool,
) -> HealthReport {
    let silent = (!answered).then(|| {
        finding(
            Severity::Warning,
            "tasmota.no_answer",
            "Kart MQTT sunucusuna bağlı ama sorulara yanıt vermiyor. Bu hesabın, kartın cmnd konusuna yazma izni var mı, denetleyin.",
            "The board is connected to the MQTT broker but does not answer. Check whether this account may write to the cmnd topic of the board.",
        )
    });
    let mut report = health::judge(silent.into_iter().collect(), running, parameters, crash);
    report.metrics.extend(running.mqtt_count.map(|n| {
        let label = ("MQTT bağlantı sayısı", "MQTT connects");
        metric("mqtt_connects", label, f64::from(n), "")
    }));
    report
}

#[async_trait]
impl Driver for TasmotaDriver {
    fn info(&self) -> DriverInfo {
        DriverInfo {
            id: "tasmota-mqtt".into(),
            name: "Tasmota (MQTT)".into(),
            transport: Transport::Mqtt,
            default_port: PORT,
            options: option_specs([
                OptionSpec {
                    key: "device".into(),
                    label: Text::new("Kartın konusu (Topic)", "Topic of the board"),
                    default: String::new(),
                    help: Text::new(
                        "Tasmota'nın MQTT ayarındaki Topic değeri.",
                        "The Topic in the MQTT settings of Tasmota.",
                    ),
                    ..Default::default()
                },
                OptionSpec {
                    key: "full_topic".into(),
                    label: Text::new("Konu düzeni (Full Topic)", "Full Topic"),
                    default: FULL_TOPIC.into(),
                    help: Text::new(
                        "Yalnızca Tasmota'da değiştirildiyse gerekir.",
                        "Only needed if it was changed in Tasmota.",
                    ),
                    ..Default::default()
                },
            ]),
            needs_credentials: true,
            capabilities: vec![
                capability(
                    Function::Identify,
                    "Ad, yonga, MAC adresi ve Tasmota sürümü",
                    "Name, chip, MAC address and version of Tasmota",
                ),
                capability(
                    Function::Health,
                    "Yeniden başlama nedeni, çökme kaydı, bellek ve Wi-Fi sinyali",
                    "Reason of the last start, crash record, memory and Wi-Fi signal",
                ),
                capability(
                    Function::Io,
                    "Pinlerin işlevi ve seviyesi. Adında _i olan işlevlerde 0 açık demektir.",
                    "Function and level of the pins. Where the function ends in _i, 0 means on.",
                ),
            ],
        }
    }

    async fn try_again(&self, ep: &Endpoint) {
        // Settings that cannot be read were never used to sign in.
        let _ = super::forget_refusal(ep);
    }

    async fn identify(&self, ep: &Endpoint) -> DriverResult<Identity> {
        let board = Board::open(ep).await?;
        let answer = board
            .ask([board.topics.question("Status", "0")], |m, asked| {
                let of = |slot| m.since(slot, asked).map(|a| &a.payload);
                let (firmware, network, device) = (of("firmware")?, of("network")?, of("device")?);
                Some((|| {
                    let device: Device = part(device, "Status")?;
                    let firmware: Firmware = part(firmware, "StatusFWR")?;
                    let network: Network = part(network, "StatusNET")?;
                    Some((device, firmware, network))
                })())
            })
            .await?;
        let answer = answer.ok_or_else(|| board.unanswered())?;
        let (device, firmware, network) = answer.ok_or_else(|| board.foreign())?;
        let mut id = Identity {
            model: cleaned(&firmware.hardware, 40),
            serial: cleaned(&network.mac, 24),
            firmware: cleaned(&firmware.version, 60).map(|v| format!("Tasmota {v}")),
            name: cleaned(&device.device_name, 60),
            ..Default::default()
        };
        let module = device.module.map(|m| m.to_string());
        for (key, value) in [
            ("ip", &network.ip),
            ("hostname", &network.hostname),
            ("built", &firmware.build_date_time),
            ("core", &firmware.core),
            ("module", &module),
        ] {
            id.extra
                .extend(cleaned(value, 60).map(|v| (key.to_owned(), v)));
        }
        Ok(id)
    }

    fn route(&self, ep: &Endpoint) -> Route {
        settings::route(ep)
    }

    async fn health(&self, ep: &Endpoint) -> DriverResult<HealthReport> {
        let report = async { Board::open(ep).await?.health().await };
        match report.await {
            Err(Fault::Broker(trouble)) => Ok(trouble.report(ep)),
            other => Ok(other?),
        }
    }

    async fn read_io(&self, ep: &Endpoint, ranges: &[IoRange]) -> DriverResult<IoReport> {
        select(Vec::new(), ranges)?;
        let board = Board::open(ep).await?;
        let recent = |m: &Memory| {
            m.last("functions")
                .is_some_and(|f| !f.retained && f.at.elapsed() < FUNCTIONS_AGE)
        };
        let known = board.line.wait(|m| Some(recent(m))).await?;
        let mut questions = vec![board.topics.question("GPIORead", "")];
        if known != Some(true) {
            let firmware = board.firmware().await?;
            if firmware.release().is_none_or(|r| r < GPIO_READ) {
                return Err(DriverError::Unsupported(
                    "Tasmota tells the levels of its pins from version 13.3 on".into(),
                ));
            }
            questions.insert(0, board.topics.functions(&firmware));
        }
        let points = board
            .ask(questions, |m, asked| {
                let functions = m.last("functions").filter(|_| recent(m))?;
                let levels = m.since("levels", asked)?;
                Some(wire::points(&functions.payload, &levels.payload))
            })
            .await?
            .ok_or_else(|| board.unanswered())?
            .ok_or_else(|| board.foreign())?;
        Ok(IoReport {
            source: IoSource::Firmware,
            points: select(points, ranges)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn topics(device: &str, full: &str) -> DriverResult<Topics> {
        let ep = Endpoint::new("b").with_option("device", device);
        Topics::of(&ep.with_option("full_topic", full))
    }

    #[test]
    fn the_order_of_the_topic_can_be_changed() {
        assert_eq!(topics("pompa", "").unwrap().head("cmnd"), "cmnd/pompa/");
        let other = topics("pompa", "fabrika/%topic%/%prefix%").unwrap();
        assert_eq!(other.head("stat"), "fabrika/pompa/stat/");
        for filter in other.subject().filters {
            assert!(permit::check(&permit::Packet::Subscribe(vec![filter])).is_ok());
        }
    }

    #[test]
    fn a_topic_that_means_more_than_one_board_is_refused() {
        for (device, full) in [
            ("", ""),
            ("+", ""),
            ("#", ""),
            ("a b", ""),
            ("$SYS", ""),
            ("tasmotas", ""),
            ("a//b", ""),
            ("%topic%", ""),
            ("pompa", "%topic%/"),
            ("pompa", "%prefix%/x/"),
            ("pompa", "%prefix%/%topic%/%hostname%/"),
            ("pompa", "%prefix%/%topic%/+/"),
            ("pompa", "/%prefix%/%topic%/"),
            // Topics that would never pass the allow-list, found out before the broker is.
            ("pompa", "%prefix%-%topic%/"),
            ("pompa", "x%prefix%/%topic%/"),
            ("pompa", "otc/v1/%topic%/%prefix%/"),
            ("cmnd", ""),
            ("pompa\u{202e}", ""),
        ] {
            assert!(
                matches!(topics(device, full), Err(DriverError::Precondition(_))),
                "{device} {full}"
            );
        }
    }

    /// Releases and chips as in the sources: which of them would store 255 as a function.
    #[test]
    fn gpio_255_only_goes_where_it_changes_nothing() {
        let widest = |version: Option<&str>, hardware: Option<&str>| {
            let firmware = Firmware {
                version: version.map(Into::into),
                hardware: hardware.map(Into::into),
                ..Default::default()
            };
            let packet = topics("pompa", "").unwrap().functions(&firmware);
            assert!(permit::check(&packet).is_ok());
            matches!(packet, Packet::AllPins(..))
        };
        let esp32 = Some("ESP32-D0WD-V3 v3.0");
        for (version, hardware, wide) in [
            (Some("16.1.0(release-tasmota32)"), esp32, true),
            (Some("14.6.0(tasmota32)"), esp32, true),
            (Some("14.5.0.2(tasmota32)"), esp32, false),
            (Some("14.5.0(release-tasmota32)"), esp32, false),
            (
                Some("14.4.0(release-tasmota32)"),
                Some("ESP32-C3 v0.3"),
                false,
            ),
            (Some("13.4.0(tasmota32)"), esp32, false),
            (Some("14.5.0(release-tasmota)"), Some("ESP8266EX"), true),
            (Some("14.5.0(release-tasmota)"), Some("ESP8285N08"), true),
            (Some("14.5.0"), None, false),
            (Some("new"), esp32, false),
            (None, None, false),
        ] {
            assert_eq!(widest(version, hardware), wide, "{version:?} {hardware:?}");
        }
    }

    #[test]
    fn an_impossible_signal_is_left_out() {
        for (signal, shown) in [(-58, true), (0, false), (31, false), (-128, false)] {
            let running = Running {
                wifi: Some(wire::Wifi {
                    signal: Some(signal),
                }),
                ..Default::default()
            };
            let report = judge(&running, None, false, true);
            assert_eq!(!report.metrics.is_empty(), shown, "{signal}");
            assert!(report.diagnostics.is_empty(), "{signal}");
        }
    }

    #[test]
    fn an_old_crash_is_a_note_and_a_new_one_a_warning() {
        let codes = |up, reason: &str, crash| {
            let running = Running {
                uptime_sec: Some(up),
                ..Default::default()
            };
            let parameters = Parameters {
                restart_reason: Some(reason.into()),
            };
            let report = judge(&running, Some(&parameters), crash, true);
            report
                .diagnostics
                .into_iter()
                .map(|d| d.code)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            codes(30, "Exception", true),
            ["tasmota.reset", "tasmota.crash"]
        );
        // After a crash an ESP32 only says that the software restarted it.
        assert_eq!(
            codes(30, "Software reset CPU", true),
            ["tasmota.reset", "tasmota.crash"]
        );
        assert_eq!(codes(9999, "Exception", true), ["tasmota.crash"]);
        assert!(codes(30, "Power On", false).is_empty());
    }
}
