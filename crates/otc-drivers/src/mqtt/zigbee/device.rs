//! One device behind Zigbee2MQTT, chosen by its IEEE address.

use async_trait::async_trait;
use otc_core::*;

use super::{
    super::{
        capability, forget_refusal,
        settings::{self, PORT, option_specs},
        text::finding,
        trouble::{Fault, gone},
    },
    Installation, base_topic, base_topic_spec,
    bridge::Voice,
    health::{kept, no_installation},
    member::{BadName, Member},
    readings::Readings,
    verdict::{Behind, judge},
    wire::ieee,
};

/// Zigbee devices of any maker, chosen by the IEEE address.
pub struct ZigbeeDeviceDriver;

fn address(ep: &Endpoint) -> DriverResult<String> {
    let given = ep.options.get("device").map_or("", |v| v.trim());
    ieee(given).ok_or_else(|| {
        DriverError::Precondition(
            "option device: the IEEE address of the device, 0x and 16 hexadecimal digits".into(),
        )
    })
}

fn unlisted(ieee: &str) -> DriverError {
    DriverError::Precondition(format!("Zigbee2MQTT does not list the device {ieee}"))
}

async fn health(ep: &Endpoint) -> Result<HealthReport, Fault> {
    let ieee = address(ep)?;
    let place = Installation::open(ep).await?;
    let behind = place.look(|b, l| Behind::of(b, &ieee, l)).await?;
    match (behind.online, &behind.member) {
        // The same words for every device behind it, so they are shown as one alarm.
        (Some(false), _) => Ok(HealthReport::way_lost(finding(
            Severity::Info,
            "zigbee.bridge_offline",
            "Zigbee2MQTT çalışmıyor ya da MQTT sunucusuna bağlı değil. Yol kapalı, cihazın durumu bilinmiyor.",
            "Zigbee2MQTT is not running or not connected to the MQTT broker. The way is closed, so the state of the device is unknown.",
        ))
        .behind(&place.base)),
        (None, _) => Ok(kept(vec![no_installation()], Vec::new()).unsure()),
        _ if !behind.has_list => Ok(kept(vec![no_installation()], Vec::new()).unsure()),
        (_, None) => Ok(behind.mark(kept(
            vec![finding(
                Severity::Warning,
                "zigbee.unlisted",
                "Zigbee2MQTT bu cihazı artık listelemiyor. Ağdan çıkarılmış olabilir.",
                "Zigbee2MQTT no longer lists this device. It may have been removed from the network.",
            )],
            Vec::new(),
        ))),
        (_, Some(member)) => {
            let topic = match member.topic(&place.base) {
                Ok(topic) => topic,
                Err(why) => return Ok(behind.mark(kept(vec![bad_name(why)], Vec::new()))),
            };
            let values = place.topic(topic.clone())?;
            let reach = reach(&place, &behind, topic).await?;
            if reach == Some(false) {
                return Err(unreachable(member));
            }
            values.ready().await?;
            let filled = |r: &Readings| (!r.is_empty()).then_some(());
            values.stored(|m| m.picture().and_then(filled)).await?;
            let nothing = Readings::default();
            let report = values.wait(|m| {
                let readings = m.picture().unwrap_or(&nothing);
                Some(judge(&behind, member, readings, reach))
            });
            let report = report.await?;
            Ok(report.unwrap_or_else(|| judge(&behind, member, &nothing, reach)))
        }
    }
}

/// What Zigbee2MQTT says about reaching the device. An old message may lie at the broker
/// although nobody watches the device any more, so it counts only when it is watched.
async fn reach(
    place: &Installation,
    behind: &Behind,
    topic: String,
) -> Result<Option<bool>, Fault> {
    if !behind.watched {
        return Ok(None);
    }
    let line = place.topic(topic + "/availability")?;
    line.ready().await?;
    let said = |r: &Readings| Some((r.reach?, behind.voice(r)));
    let said = line.stored(|m| m.picture().and_then(said)).await?;
    Ok(said.and_then(|(reach, voice)| (voice == Voice::Live).then_some(reach)))
}

fn bad_name(why: BadName) -> Diagnostic {
    let (tr, en) = match why {
        BadName::Reserved => (
            "Cihazın adı bir MQTT konusu olarak kullanılamıyor ya da Zigbee2MQTT'nin kendi konularıyla karışıyor. Cihaza Zigbee2MQTT'de başka bir ad verin.",
            "The name of the device cannot be used as an MQTT topic, or it is mixed up with the topics of Zigbee2MQTT itself. Give the device another name in Zigbee2MQTT.",
        ),
        BadName::TooLong => (
            "Cihazın adı çok uzun. Zigbee2MQTT'de daha kısa bir ad verin.",
            "The name of the device is too long. Give it a shorter one in Zigbee2MQTT.",
        ),
    };
    finding(Severity::Info, "zigbee.name", tr, en)
}

fn unreachable(member: &Member) -> Fault {
    let name = member.shown_name();
    gone(format!("Zigbee2MQTT cannot reach the device {name}"))
}

async fn read_io(ep: &Endpoint, ranges: &[IoRange]) -> Result<IoReport, Fault> {
    if !ranges.is_empty() {
        IoRange::check(ranges)?;
    }
    let ieee = address(ep)?;
    let place = Installation::open(ep).await?;
    let behind = place.look(|b, l| Behind::of(b, &ieee, l)).await?;
    match behind.online {
        Some(true) if behind.has_list => {}
        Some(false) => return Err(place.offline()),
        _ => return Err(place.unknown()),
    }
    if behind.splits_values {
        return Err(DriverError::Unsupported(
            "Zigbee2MQTT writes every value to a topic of its own (advanced.output: attribute)"
                .into(),
        )
        .into());
    }
    let member = behind.member.as_ref().ok_or_else(|| unlisted(&ieee))?;
    let topic = member.topic(&place.base).map_err(|_| {
        DriverError::Precondition("the name of the device cannot be used as an MQTT topic".into())
    })?;
    let values = place.topic(topic.clone())?;
    if reach(&place, &behind, topic).await? == Some(false) {
        return Err(unreachable(member));
    }
    values.ready().await?;
    let nothing = Readings::default();
    let points = |r: &Readings| behind.points(member, r);
    let known = values.stored(|m| m.picture().filter(|r| !Readings::is_empty(r)).map(points));
    let points = known.await?.unwrap_or_else(|| points(&nothing));
    let points = points.ok_or_else(|| place.silent())?;
    Ok(IoReport {
        source: IoSource::Firmware,
        points: select(points, ranges)?,
    })
}

/// A range starts at the exact name of a point and takes those that follow it.
fn select(points: Vec<IoPoint>, ranges: &[IoRange]) -> DriverResult<Vec<IoPoint>> {
    if ranges.is_empty() {
        return Ok(points);
    }
    let mut chosen = Vec::new();
    for range in ranges {
        let start = points.iter().position(|p| p.address == range.start.trim());
        let start = start.ok_or_else(|| range.invalid())?;
        let some = points.get(start..start + usize::from(range.count));
        chosen.extend_from_slice(some.ok_or_else(|| range.invalid())?);
    }
    Ok(chosen)
}

#[async_trait]
impl Driver for ZigbeeDeviceDriver {
    fn info(&self) -> DriverInfo {
        DriverInfo {
            id: "zigbee-device".into(),
            name: "Zigbee (Zigbee2MQTT)".into(),
            transport: Transport::Mqtt,
            default_port: PORT,
            options: option_specs([
                OptionSpec {
                    key: "device".into(),
                    label: Text::new("Cihazın IEEE adresi", "IEEE address of the device"),
                    default: String::new(),
                    help: Text::new(
                        "Zigbee2MQTT'nin cihaz sayfasında yazar, örneğin 0x00158d0001020304. Cihazın adı değişse de aynı kalır.",
                        "Shown on the page of the device in Zigbee2MQTT, for example 0x00158d0001020304. It stays the same when the device gets another name.",
                    ),
                    ..Default::default()
                },
                base_topic_spec(),
            ]),
            needs_credentials: true,
            capabilities: vec![
                capability(
                    Function::Identify,
                    "Üretici, model, IEEE adresi ve Zigbee2MQTT'deki ad",
                    "Maker, model, IEEE address and the name in Zigbee2MQTT",
                ),
                capability(
                    Function::Health,
                    "Son duyulma, pil, bağlantı kalitesi ve ölçülen değerler. Cihaza ulaşılıp ulaşılamadığı yalnızca Zigbee2MQTT'de erişilebilirlik (availability) açıksa söylenir.",
                    "Last sign of life, battery, link quality and measured values. Whether the device can be reached is only told if availability is turned on in Zigbee2MQTT.",
                ),
                capability(
                    Function::Io,
                    "Zigbee2MQTT'nin bildirdiği son durum: sensörler giriş, anahtarlar çıkış olarak. contact için 1 kapalı demektir. Yalnızca izlemek içindir, güvenlik için kullanmayın.",
                    "The last state that Zigbee2MQTT reported: sensors as inputs, switches as outputs. For contact, 1 means closed. For watching only, never for safety.",
                ),
            ],
        }
    }

    async fn try_again(&self, ep: &Endpoint) {
        // Settings that cannot be read were never used to sign in.
        let _ = forget_refusal(ep);
    }

    async fn identify(&self, ep: &Endpoint) -> DriverResult<Identity> {
        let ieee = address(ep)?;
        let place = Installation::open(ep).await?;
        let behind = place.look(|b, l| Behind::of(b, &ieee, l)).await?;
        match behind.member {
            Some(member) => Ok(member.identity()),
            None if behind.has_list => Err(unlisted(&ieee)),
            None => Err(place.unknown().into()),
        }
    }

    fn route(&self, ep: &Endpoint) -> Route {
        Route {
            behind: base_topic(ep).ok(),
            ..settings::route(ep)
        }
    }

    async fn health(&self, ep: &Endpoint) -> DriverResult<HealthReport> {
        match health(ep).await {
            Err(Fault::Broker(trouble)) => Ok(trouble.report(ep)),
            other => Ok(other?),
        }
    }

    async fn read_io(&self, ep: &Endpoint, ranges: &[IoRange]) -> DriverResult<IoReport> {
        Ok(read_io(ep, ranges).await?)
    }
}
