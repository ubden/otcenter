//! Shelly relays, sensors and meters over HTTP: the first generation with its pages, the
//! later ones with JSON-RPC.
//!
//! Written from the vendor's documentation at shelly-api-docs.shelly.cloud, read in
//! December 2026; see `docs/arastirma/iot-pinler-saglik.md`. The allow-list in `permit.rs`
//! names the page for each question.

mod digest;
mod health;
mod link;
mod parts;
mod permit;
mod program;

use async_trait::async_trait;
use otc_core::*;
use serde_json::Value;

use self::{
    link::{About, Link, PORT, foreign},
    permit::{CONFIG, STATUS},
};
use crate::boards::{capability, select};

pub use permit::{METHODS, PAGES, Request};

pub struct ShellyDriver;

/// Asks one question the way the driver does. Everything outside the allow-list is
/// `Blocked` before a connection is made.
pub async fn send(ep: &Endpoint, request: Request<'_>) -> DriverResult<()> {
    Link::new(ep)?.exchange(&request).await.map(drop)
}

/// The device with its present state and its settings.
async fn look(ep: &Endpoint) -> DriverResult<(About, Value, Value)> {
    let link = Link::new(ep)?;
    let about = link.greet().await?;
    let (status, settings) = match about.generation {
        0 | 1 => (link.page("/status").await?, link.page("/settings").await?),
        _ => {
            let status = link.call(STATUS, Value::Null).await?;
            let config = link.call(CONFIG, Value::Null).await?;
            (status.ok_or_else(foreign)?, config.ok_or_else(foreign)?)
        }
    };
    Ok((about, status, settings))
}

fn identity(about: &About) -> Identity {
    let some = |text: &str| (!text.is_empty()).then(|| text.to_owned());
    Identity {
        vendor: Some("Shelly".into()),
        model: some(&about.model),
        serial: some(&about.mac),
        firmware: some(&about.firmware),
        name: some(&about.name),
        extra: [
            ("generation", about.generation.to_string()),
            ("application", about.application.clone()),
        ]
        .into_iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(key, value)| (key.to_owned(), value))
        .collect(),
        ..Identity::default()
    }
}

#[async_trait]
impl Driver for ShellyDriver {
    fn info(&self) -> DriverInfo {
        DriverInfo {
            id: "shelly".into(),
            name: "Shelly".into(),
            transport: Transport::Tcp,
            default_port: PORT,
            options: Vec::new(),
            needs_credentials: true,
            capabilities: vec![
                capability(
                    Function::Identify,
                    "Model, MAC adresi ve sürüm, parola gerekmeden. Kullanıcı adı boşsa admin kullanılır. Birinci nesil cihazlarda (Gen1) parola ağdan şifresiz geçer.",
                    "Model, MAC address and version, without a password. An empty user name means admin. With devices of the first generation (Gen1) the password crosses the network unencrypted.",
                ),
                capability(
                    Function::Health,
                    "Eksik parola, MQTT üzerinden yönetime açık olma, aşırı ısınma ve yük, bağlantı ve sürüm",
                    "Missing password, control over MQTT, overheating and overload, connection and version",
                ),
                capability(
                    Function::Fingerprint,
                    "Sürüm, ayarlar, betikler ve zamanlamaların özeti",
                    "Digest of version, settings, scripts and schedules",
                ),
                capability(
                    Function::ProgramRead,
                    "Ayarlar, betikler ve zamanlamalar, parolalar olmadan. Gen1 cihazlarda yalnızca ayarlar.",
                    "Settings, scripts and schedules, without passwords. Only the settings of Gen1 devices.",
                ),
                capability(
                    Function::Io,
                    "Çıkışlar, girişler ve ölçülen değerler. Shelly GPIO numarası vermez, bu yüzden adres olarak kendi numaraları görünür (switch:0).",
                    "Outputs, inputs and measured values. Shelly gives no GPIO numbers, so its own numbers appear as addresses (switch:0).",
                ),
            ],
        }
    }

    async fn try_again(&self, ep: &Endpoint) {
        link::forget_refusal(ep);
    }

    /// The page that every Shelly shows without a password also tells whether it has one.
    async fn greet(&self, ep: &Endpoint) -> DriverResult<Greeting> {
        let about = Link::new(ep)?.greet().await?;
        Ok(Greeting {
            asks_password: about.has_password,
            ..identity(&about).into()
        })
    }

    async fn identify(&self, ep: &Endpoint) -> DriverResult<Identity> {
        Ok(identity(&Link::new(ep)?.greet().await?))
    }

    async fn health(&self, ep: &Endpoint) -> DriverResult<HealthReport> {
        let (about, status, settings) = look(ep).await?;
        Ok(match about.generation {
            0 | 1 => health::judge_old(about.has_password, &status, &settings),
            _ => health::judge(about.has_password, &status, &settings),
        })
    }

    async fn fingerprint(&self, ep: &Endpoint) -> DriverResult<Fingerprint> {
        let link = Link::new(ep)?;
        let about = link.greet().await?;
        let program =
            program::read(&link, about.generation, ep.timeout, &Progress::silent()).await?;
        let mut parts = program.hashes;
        parts.insert("firmware".into(), about.firmware);
        let all: String = parts.iter().map(|(k, v)| format!("{k}\0{v}\0")).collect();
        Ok(Fingerprint {
            method: "SHA-256 of version, settings, scripts and schedules".into(),
            value: sha256_hex(all.as_bytes()),
            confidence: Confidence::Hint,
            parts,
        })
    }

    async fn read_io(&self, ep: &Endpoint, ranges: &[IoRange]) -> DriverResult<IoReport> {
        // A wrong address is found before the device is troubled.
        select(Vec::new(), ranges)?;
        let (about, status, settings) = look(ep).await?;
        let points = match about.generation {
            0 | 1 => parts::old_points(&status, &settings),
            _ => parts::points(&status, &settings),
        };
        Ok(IoReport {
            source: IoSource::Firmware,
            points: select(points, ranges)?,
        })
    }

    async fn capture(&self, ep: &Endpoint, progress: &Progress) -> DriverResult<Capture> {
        let link = Link::new(ep)?;
        let about = link.greet().await?;
        let program = program::read(&link, about.generation, ep.timeout, progress).await?;
        let mut included: Vec<ArtifactClass> = program.files.iter().map(|f| f.class).collect();
        included.sort();
        included.dedup();
        Ok(Capture {
            identity: identity(&about),
            artifacts: program.files,
            included,
            missing: program.missing,
            restorable: false,
        })
    }
}
