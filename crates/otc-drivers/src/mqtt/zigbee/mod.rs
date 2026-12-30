//! Zigbee networks, read through Zigbee2MQTT: the installation itself and each device
//! behind it. Source: `docs/protokol/zigbee2mqtt.md`.
//!
//! Both drivers only listen, over one connection per broker that Zigbee has to itself. The
//! single request there is, for a backup, goes over a connection of its own, see
//! [`backup`]. A device is chosen by its IEEE address, because its name can change.

mod archive;
mod backup;
mod bridge;
pub(super) mod claims;
mod device;
mod health;
mod installation;
mod member;
mod readings;
mod text;
mod verdict;
mod wire;

use std::{sync::Arc, time::Duration};

use otc_core::{DriverError, DriverResult, Endpoint, OptionSpec, Text};

use super::{
    hub::{Hub, Line},
    permit::is_base_topic,
    settings::Purpose,
    trouble::{Fault, gone},
};
use bridge::Bridge;
use readings::Readings;

pub use device::ZigbeeDeviceDriver;
pub use installation::Zigbee2MqttDriver;

pub const BASE_TOPIC: &str = "zigbee2mqtt";

fn base_topic(ep: &Endpoint) -> DriverResult<String> {
    let base = ep.options.get("base_topic").map_or("", |v| v.trim());
    let base = if base.is_empty() { BASE_TOPIC } else { base };
    if !is_base_topic(base) {
        return Err(DriverError::Precondition(
            "option base_topic: the value of mqtt.base_topic, without + and # and without / at the ends".into(),
        ));
    }
    Ok(base.into())
}

fn base_topic_spec() -> OptionSpec {
    OptionSpec {
        key: "base_topic".into(),
        label: Text::new("Ana konu", "Base topic"),
        default: BASE_TOPIC.into(),
        help: Text::new(
            "Zigbee2MQTT ayarındaki mqtt.base_topic değeri. Yalnızca orada değiştirildiyse gerekir.",
            "The value of mqtt.base_topic in the settings of Zigbee2MQTT. Only needed if it was changed there.",
        ),
        ..Default::default()
    }
}

/// An installation, seen for the length of one question.
struct Installation {
    base: String,
    hub: Arc<Hub>,
    line: Line,
    patience: Duration,
}

impl Installation {
    async fn open(ep: &Endpoint) -> Result<Self, Fault> {
        let base = base_topic(ep)?;
        let hub = Hub::used_for(Purpose::Zigbee, ep)?;
        let line = Line::on(hub.clone(), Bridge::subject(&base), ep.timeout).await?;
        let complete = |b: &Bridge| b.is_complete().then_some(());
        line.stored(|m| m.picture().and_then(complete)).await?;
        Ok(Self {
            base,
            hub,
            line,
            patience: ep.timeout,
        })
    }

    /// `look` also gets how long we have been listening.
    async fn look<T>(&self, look: impl Fn(&Bridge, Duration) -> T) -> Result<T, Fault> {
        let nothing = Bridge::default();
        let seen = self
            .line
            .wait(|m| Some(look(m.picture().unwrap_or(&nothing), m.listening())));
        Ok(seen
            .await?
            .unwrap_or_else(|| look(&nothing, Duration::ZERO)))
    }

    /// Asks for one topic of a device.
    fn topic(&self, topic: String) -> Result<Line, Fault> {
        Line::begin(self.hub.clone(), Readings::subject(topic), self.patience)
    }

    fn unknown(&self) -> Fault {
        gone(format!(
            "no Zigbee2MQTT writes below the topic {} at this MQTT broker, or this account may not read it",
            self.base
        ))
    }

    /// The values that the broker holds may be old by now.
    fn silent(&self) -> Fault {
        gone(format!(
            "Zigbee2MQTT with the base topic {} has been silent for too long",
            self.base
        ))
    }

    fn offline(&self) -> Fault {
        gone(format!(
            "Zigbee2MQTT with the base topic {} is not running or has lost its connection to the MQTT broker",
            self.base
        ))
    }
}
