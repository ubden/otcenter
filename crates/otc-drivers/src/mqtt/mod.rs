//! Boards that report to an MQTT broker: ESP boards with our own library and boards
//! with Tasmota.
//!
//! `Endpoint::host` is the broker and the option `device` names the board. All devices
//! behind one broker and account share a connection, see [`hub`]. Broker trouble is told
//! apart from a device that is gone: `health` then answers "unknown" with the finding
//! `mqtt.broker` or `mqtt.tls`. Sources: `docs/protokol/otc-dugumu.md` and
//! `docs/arastirma/iot-baglanti.md`.
//!
//! The drivers only read. The one part that writes is [`load`]: it is no driver, has its
//! own connection and allow-list, and sends nothing without a permit.

mod hub;
mod node;
mod permit;
mod search;
mod settings;
mod task;
pub(crate) mod tasmota;
pub(crate) mod text;
mod trouble;

use otc_core::{Access, Capability, DriverResult, Endpoint, Evidence, Function, Text};
use tokio::time::Instant;

pub use node::{NodeDriver, load};
pub use permit::Packet;
pub use search::{Claim, Found, Kind, search};
pub use settings::broker_of;
pub use tasmota::TasmotaDriver;
pub use trouble::{Trouble, Why};

/// Sends one packet over the shared connection of this broker. Everything outside the
/// allow-list is `Blocked` before a connection is made.
pub async fn send(ep: &Endpoint, packet: Packet) -> DriverResult<()> {
    permit::check(&packet)?;
    let hub = hub::Hub::of(ep)?;
    Ok(hub.send(packet, Instant::now() + ep.timeout).await?)
}

/// A refused name or password is not tried again until this is called. Call it only
/// when a person asks for another attempt.
pub fn forget_refusal(ep: &Endpoint) -> DriverResult<()> {
    hub::Hub::forget_refusal(&settings::Settings::of(ep)?);
    Ok(())
}

fn capability(function: Function, tr: &str, en: &str) -> Capability {
    Capability {
        function,
        access: Access::Automatic,
        evidence: Evidence::Simulated,
        requires_stop: Some(false),
        note: Text::new(tr, en),
    }
}
