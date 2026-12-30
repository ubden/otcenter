//! ESP boards that run our own library and speak `docs/protokol/otc-dugumu.md`.

mod health;
pub mod load;
mod wire;

use std::time::Duration;

use async_trait::async_trait;
use otc_core::*;
use serde_json::json;
use tokio::time::Instant;

use super::{
    capability,
    hub::{Line, Memory, Sort, Subject},
    permit::{NODE_ANSWERS, Packet, is_node_name},
    settings::{self, Encryption, PORT, Settings, option_specs},
    text::cleaned,
    trouble::{Fault, gone},
};
use wire::{Reply, Report, Status, parse};

/// ESP boards with our own library.
pub struct NodeDriver;

/// A board that says nothing for this long is gone; it reports every minute.
const SILENCE: Duration = Duration::from_secs(180);
/// How long a board sends changes after one request, and when the next one is due.
/// Readers come every one or two seconds, so nobody notices the change-over.
const LIVE_S: u32 = 20;
const RENEW: Duration = Duration::from_secs(8);
const EVERY_MS: u32 = 1000;

fn device(ep: &Endpoint) -> DriverResult<&str> {
    let name = ep.options.get("device").map_or("", |v| v.trim());
    if is_node_name(name) {
        Ok(name)
    } else {
        Err(DriverError::Precondition(
            "option device: the name of a board has 1 to 32 lower case letters, digits or '-'"
                .into(),
        ))
    }
}

/// What the program of a board has to know to report as this device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Station {
    /// The name of the board in the contract.
    pub board: String,
    /// The broker as this computer reaches it.
    pub broker: String,
    pub port: u16,
    pub encryption: Encryption,
}

/// Reads the options of a device. Needs no account and connects to nothing.
pub fn station(ep: &Endpoint) -> DriverResult<Station> {
    let settings = Settings::of(ep)?;
    let (broker, port) = settings.place();
    Ok(Station {
        board: device(ep)?.into(),
        broker: broker.into(),
        port,
        encryption: settings.encryption(),
    })
}

struct Board {
    line: Line,
    name: String,
}

impl Board {
    async fn open(ep: &Endpoint) -> Result<Self, Fault> {
        let name = device(ep)?;
        let head = format!("otc/v1/{name}/");
        let subject = Subject {
            filters: NODE_ANSWERS.iter().map(|a| format!("{head}{a}")).collect(),
            heads: vec![head],
            sort: Sort::Slots(wire::sort),
        };
        Ok(Self {
            line: Line::open(ep, subject).await?,
            name: name.into(),
        })
    }

    /// The status of a board that is there.
    async fn status(&self) -> Result<Status, Fault> {
        let name = &self.name;
        let status = self
            .line
            .stored(|m| m.last("status").map(|s| parse::<Status>(&s.payload)))
            .await?;
        match status {
            Some(Some(s)) if s.online => Ok(s),
            Some(Some(_)) => Err(gone(format!(
                "the board {name} has lost its connection to the MQTT broker"
            ))),
            Some(None) => Err(DriverError::Protocol(format!(
                "what the board {name} writes does not follow version 1 of the contract"
            ))
            .into()),
            // Some brokers confirm a subscription and keep back what the account may not read.
            None => Err(gone(format!(
                "no board named {name} has reported to this MQTT broker, or this account may not read its topics"
            ))),
        }
    }

    async fn health(&self) -> Result<HealthReport, Fault> {
        let status = self.status().await?;
        let told = self
            .line
            .stored(|m| {
                let h = m.last("health")?;
                Some(health::Told {
                    health: parse(&h.payload)?,
                    age: h.at.elapsed(),
                    is_stored: h.retained,
                })
            })
            .await?;
        let heard = self.line.wait(|m| Some((m.alive(), m.quiet()))).await?;
        let (alive, quiet) = heard.unwrap_or_default();
        if quiet >= SILENCE {
            return Err(gone(format!(
                "the board {} has said nothing for three minutes",
                self.name
            )));
        }
        // Pins may still come while the health values have stopped.
        let told = told.filter(|t| t.age < SILENCE);
        Ok(health::judge(&status, told, alive))
    }

    /// The pins as they are now. Asks the board to report changes for a while and
    /// follows them; when nobody reads any more, the request runs out by itself.
    async fn pins(&self) -> Result<Vec<IoPoint>, Fault> {
        self.status().await?;
        let _turn = self.line.turn().await.ok_or_else(|| self.no_answer())?;
        let mark = self.line.mark();
        let running = self
            .line
            .wait(|m| {
                // A board that started again knows nothing of an earlier request.
                let start = m.last("status").map(|s| s.at);
                let ours = m.all("replies").any(|r| {
                    r.at.elapsed() < RENEW
                        && Some(r.at) >= start
                        && parse::<Reply>(&r.payload)
                            .is_some_and(|r| r.id.starts_with(mark) && r.state == "accepted")
                });
                Some(if ours { picture(m, None) } else { None })
            })
            .await?;
        if let Some(points) = running.flatten() {
            return Ok(points);
        }
        self.ask().await
    }

    async fn ask(&self) -> Result<Vec<IoPoint>, Fault> {
        let id = self.line.next_id();
        let topic = format!("otc/v1/{}/cmd/pins", self.name);
        let ask = json!({ "v": 1, "id": id, "every_ms": EVERY_MS, "for_s": LIVE_S });
        let asked = Instant::now();
        let packet = Packet::Publish {
            topic,
            payload: ask.to_string().into_bytes(),
            qos: 1,
            retain: false,
        };
        self.line.send(packet).await?;
        let answer = self
            .line
            .wait(|m| {
                let reply = m
                    .all("replies")
                    .filter_map(|r| parse::<Reply>(&r.payload))
                    .find(|r| r.id == id)?;
                if reply.state != "accepted" {
                    let why = health::refusal(reply.why.as_deref());
                    return Some(Err(DriverError::Precondition(why)));
                }
                picture(m, Some(asked)).map(Ok)
            })
            .await?;
        if let Some(points) = answer {
            return Ok(points?);
        }
        let broken = |m: &Memory| {
            let last = m.last("pins").filter(|p| p.at >= asked)?;
            parse::<Report>(&last.payload).is_none().then_some(())
        };
        Err(match self.line.wait(broken).await? {
            Some(()) => DriverError::Protocol(format!(
                "the pin report of the board {} does not follow version 1 of the contract",
                self.name
            )),
            None => self.no_answer(),
        }
        .into())
    }

    fn no_answer(&self) -> DriverError {
        DriverError::Precondition(format!(
            "the board {0} did not answer the request for its pins; it may be busy, or this account may not write to otc/v1/{0}/cmd/pins",
            self.name
        ))
    }
}

/// The SHA-256 that names the running program.
fn program(elf: Option<String>) -> Option<String> {
    let elf = elf?.to_ascii_lowercase();
    let real = elf.len() == 64
        && elf.bytes().all(|b| b.is_ascii_hexdigit())
        // A build without the hash leaves the field empty or full of zeros.
        && elf.bytes().any(|b| b != b'0');
    real.then_some(elf)
}

/// A status message as the search meets it.
pub fn status(payload: &[u8]) -> Option<Status> {
    parse(payload)
}

/// The pins from the reports in memory, if the full one came after `since`.
fn picture(m: &Memory, since: Option<Instant>) -> Option<Vec<IoPoint>> {
    let mut reports = m.all("pins").filter(|r| !r.retained).peekable();
    if since.is_some_and(|t| reports.peek().is_none_or(|r| r.at < t)) {
        return None;
    }
    wire::picture(reports.map(|r| parse::<Report>(&r.payload)))
}

/// Only those points that were asked for; all of them without ranges.
pub fn select(points: Vec<IoPoint>, ranges: &[IoRange]) -> DriverResult<Vec<IoPoint>> {
    if ranges.is_empty() {
        return Ok(points);
    }
    IoRange::check(ranges)?;
    let mut wanted = Vec::with_capacity(ranges.len());
    for range in ranges {
        let (stem, number) = place(range.start.trim()).ok_or_else(|| range.invalid())?;
        let last = number.saturating_add(u32::from(range.count) - 1);
        wanted.push((stem.to_ascii_uppercase(), number..=last));
    }
    let mut points = points;
    points.retain(|p| {
        place(&p.address).is_some_and(|(stem, number)| {
            wanted
                .iter()
                .any(|(s, r)| s.eq_ignore_ascii_case(stem) && r.contains(&number))
        })
    });
    Ok(points)
}

/// `mcp1.3` is pin 3 of `mcp1.`: the last digits count, the rest is a name.
fn place(address: &str) -> Option<(&str, u32)> {
    let stem = address.trim_end_matches(|c: char| c.is_ascii_digit());
    Some((stem, address[stem.len()..].parse().ok()?))
}

#[async_trait]
impl Driver for NodeDriver {
    fn info(&self) -> DriverInfo {
        DriverInfo {
            id: "otc-node".into(),
            name: "ESP + OTCenter (MQTT)".into(),
            transport: Transport::Mqtt,
            default_port: PORT,
            options: option_specs([OptionSpec {
                key: "device".into(),
                label: Text::new("Kartın adı", "Name of the board"),
                default: String::new(),
                help: Text::new(
                    "Karta verilen ad, örneğin dolum-1.",
                    "The name given to the board, for example dolum-1.",
                ),
                ..Default::default()
            }]),
            needs_credentials: true,
            capabilities: vec![
                capability(
                    Function::Identify,
                    "Yonga, MAC adresi, proje ve program sürümü",
                    "Chip, MAC address, project and program version",
                ),
                capability(
                    Function::Health,
                    "Yeniden başlama nedeni, bellek, Wi-Fi sinyali ve programın durumu; kart dakikada bir bildirir",
                    "Reason of the last start, memory, Wi-Fi signal and state of the program; the board reports once a minute",
                ),
                capability(
                    Function::Fingerprint,
                    "Çalışan programın SHA-256 değeri; her yeni derlemede değişir",
                    "SHA-256 of the running program; it changes with every new build",
                ),
                capability(
                    Function::Io,
                    "Kartın kendi bildirdiği pinler; bakan biri oldukça her saniye yenilenir",
                    "The pins as the board reports them, renewed every second while somebody looks",
                ),
                // Not this driver but the loader sends it, after a person has agreed.
                capability(
                    Function::ProgramWrite,
                    "OTCenter kütüphanesiyle derlenen program geçmişten ağ üzerinden yüklenir. ESP32 yeni programı onaylayamazsa eskisine döner, ESP8266 dönemez. Kart önceden kabloyla hazırlanmalıdır.",
                    "A program built with the OTCenter library is loaded from the history over the network. An ESP32 goes back to the old one if it cannot confirm the new one, an ESP8266 cannot. The board has to be prepared by cable before.",
                ),
            ],
        }
    }

    async fn try_again(&self, ep: &Endpoint) {
        // Settings that cannot be read were never used to sign in.
        let _ = super::forget_refusal(ep);
    }

    async fn identify(&self, ep: &Endpoint) -> DriverResult<Identity> {
        let s = Board::open(ep).await?.status().await?;
        let mut id = Identity {
            model: cleaned(&s.chip, 40),
            serial: cleaned(&s.mac, 24),
            firmware: cleaned(&s.version, 40),
            name: cleaned(&s.project, 60),
            ..Default::default()
        };
        for (key, value) in [("ip", &s.ip), ("library", &s.lib), ("slot", &s.slot)] {
            id.extra
                .extend(cleaned(value, 45).map(|v| (key.to_owned(), v)));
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

    async fn fingerprint(&self, ep: &Endpoint) -> DriverResult<Fingerprint> {
        let s = Board::open(ep).await?.status().await?;
        let value = program(s.elf).ok_or_else(|| {
            DriverError::Unsupported("the board does not report the SHA-256 of its program".into())
        })?;
        Ok(Fingerprint {
            method: "elf-sha256".into(),
            value,
            confidence: Confidence::Exact,
            parts: Default::default(),
        })
    }

    async fn read_io(&self, ep: &Endpoint, ranges: &[IoRange]) -> DriverResult<IoReport> {
        select(Vec::new(), ranges)?;
        let points = Board::open(ep).await?.pins().await?;
        Ok(IoReport {
            source: IoSource::Firmware,
            points: select(points, ranges)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_cannot_leave_its_place() {
        let named = |name: &str| Endpoint::new("b").with_option("device", name);
        assert_eq!(device(&named(" dolum-1 ")), Ok("dolum-1"));
        for wrong in ["", "+", "#", "a/b", "Dolum", "a b", "ş", &"a".repeat(33)] {
            assert!(device(&named(wrong)).is_err(), "{wrong}");
        }
    }

    #[test]
    fn ranges_pick_pins_by_name_and_number() {
        let all = || {
            ["GPIO4", "GPIO5", "GPIO14", "mcp1.3"]
                .map(|a| IoPoint::digital(a, Direction::Input, true))
                .to_vec()
        };
        let picked = |start: &str, count| {
            let points = select(all(), &[IoRange::new(start, count)])?;
            Ok(points.into_iter().map(|p| p.address).collect::<Vec<_>>())
        };
        assert_eq!(picked("gpio4", 2), Ok(vec!["GPIO4".into(), "GPIO5".into()]));
        assert_eq!(picked("mcp1.0", 8), Ok(vec!["mcp1.3".into()]));
        assert_eq!(picked("GPIO30", 1), Ok(vec![]));
        assert!(matches!(
            picked("GPIO", 1),
            Err::<Vec<String>, _>(DriverError::Precondition(_))
        ));
        assert_eq!(select(all(), &[]).unwrap().len(), 4);
    }
}
