//! ESP boards with ESPHome over their native API. The driver only asks; see
//! [`permit`](self) for the short list of messages it may send.
//!
//! Written from `api.proto` and the frame helpers of ESPHome 2026.12 and the description of
//! the protocol at developers.esphome.io; see `docs/arastirma/iot-baglanti.md`.

mod entities;
mod health;
mod link;
mod permit;
mod proto;

use async_trait::async_trait;
use otc_core::*;

use self::{link::PORT, permit::DEVICE_INFO, proto::Message};
use crate::boards::{capability, select, text::clean};

pub use link::Link;
pub use permit::ALLOWED;

pub struct EsphomeDriver;

/// Name of the device as its owner reads it, and what else it says about itself.
struct About {
    name: String,
    friendly_name: String,
    mac: String,
    version: String,
    built: String,
    model: String,
    maker: String,
    project: String,
    project_version: String,
    area: String,
    wants_password: bool,
}

impl About {
    async fn ask(link: &mut Link) -> DriverResult<Self> {
        link.send(DEVICE_INFO, &[]).await?;
        let frame = link.receive().await?;
        if frame.kind != DEVICE_INFO + 1 {
            return Err(DriverError::protocol("this is not the API of ESPHome"));
        }
        let m = Message::parse(&frame.data)?;
        let text = |field| clean(&m.text(field), 80);
        Ok(Self {
            name: text(2),
            friendly_name: text(13),
            mac: text(3),
            version: text(4),
            built: text(5),
            model: text(6),
            maker: text(12),
            project: text(8),
            project_version: text(9),
            area: text(16),
            wants_password: m.flag(1),
        })
    }

    fn shown_name(&self) -> &str {
        match self.friendly_name.is_empty() {
            true => &self.name,
            false => &self.friendly_name,
        }
    }

    /// Before 2025.8 a device let nobody ask for more who had not sent a password message,
    /// even if it had no password.
    fn is_too_old(&self) -> bool {
        let mut numbers = self.version.split('.').map_while(|n| n.parse::<u32>().ok());
        let release = numbers.next().zip(numbers.next());
        release.is_some_and(|r| r < (2025, 8))
    }

    /// The old password travels openly and would need a message that is not allowed here.
    fn may_enter(&self) -> DriverResult<()> {
        match self.wants_password {
            true => Err(DriverError::Protected(
                "the device asks for the old API password; update ESPHome and use an \
                 encryption key instead"
                    .into(),
            )),
            false => Ok(()),
        }
    }
}

/// The device with all its entities and their first values.
async fn look(
    ep: &Endpoint,
) -> DriverResult<(bool, Vec<entities::Entity>, Vec<entities::Reading>)> {
    let mut link = Link::open(ep).await?;
    let about = About::ask(&mut link).await?;
    about.may_enter()?;
    let found = entities::list(&mut link, &about, ep.timeout).await?;
    let readings = entities::read(&mut link, &found, ep.timeout).await?;
    let is_sealed = link.is_sealed();
    link.close().await;
    Ok((is_sealed, found, readings))
}

async fn about(ep: &Endpoint) -> DriverResult<About> {
    let mut link = Link::open(ep).await?;
    let about = About::ask(&mut link).await?;
    link.close().await;
    Ok(about)
}

#[async_trait]
impl Driver for EsphomeDriver {
    fn info(&self) -> DriverInfo {
        DriverInfo {
            id: "esphome".into(),
            name: "ESPHome".into(),
            transport: Transport::Tcp,
            default_port: PORT,
            options: Vec::new(),
            needs_credentials: true,
            capabilities: vec![
                capability(
                    Function::Identify,
                    "Ad, yonga, MAC adresi ve sürüm. Parola alanına ESPHome ayarındaki şifreleme anahtarı (api: encryption: key:) yazılır, kullanıcı adı boş kalır.",
                    "Name, chip, MAC address and version. The password is the encryption key from the ESPHome configuration (api: encryption: key:); the user name stays empty.",
                ),
                capability(
                    Function::Health,
                    "Şifresiz bağlantı ve okunamayan sensörler. Wi-Fi sinyali, çalışma süresi ve yeniden başlama nedeni yalnızca programda tanımlıysa görünür.",
                    "Missing encryption and sensors that fail. Wi-Fi signal, uptime and the reason of the last start only show if the program contains them.",
                ),
                capability(
                    Function::Fingerprint,
                    "ESPHome sürümü ve derleme zamanı. Aynı program yeniden derlenince de değişir.",
                    "Version of ESPHome and time of the build. Building the same program again changes it too.",
                ),
                capability(
                    Function::Io,
                    "Sensörlerin, anahtarların ve lambaların durumu. ESPHome GPIO numarası vermez, bu yüzden adres olarak kendi adları görünür.",
                    "State of sensors, switches and lights. ESPHome gives no GPIO numbers, so they appear under their own names.",
                ),
            ],
        }
    }

    async fn try_again(&self, ep: &Endpoint) {
        if let Some(account) = link::account(ep) {
            account.forget();
        }
    }

    async fn identify(&self, ep: &Endpoint) -> DriverResult<Identity> {
        let about = about(ep).await?;
        let some = |text: &str| (!text.is_empty()).then(|| text.to_owned());
        let extra = [
            ("built", &about.built),
            ("hostname", &about.name),
            ("project", &about.project),
            ("project_version", &about.project_version),
            ("area", &about.area),
        ];
        Ok(Identity {
            vendor: some(&about.maker),
            model: some(&about.model),
            serial: some(&about.mac),
            firmware: some(&about.version).map(|v| format!("ESPHome {v}")),
            name: some(about.shown_name()),
            extra: extra
                .into_iter()
                .filter_map(|(key, value)| Some((key.to_owned(), some(value)?)))
                .collect(),
            ..Identity::default()
        })
    }

    async fn health(&self, ep: &Endpoint) -> DriverResult<HealthReport> {
        let (is_sealed, entities, readings) = look(ep).await?;
        Ok(health::judge(is_sealed, &entities, &readings))
    }

    async fn fingerprint(&self, ep: &Endpoint) -> DriverResult<Fingerprint> {
        let about = about(ep).await?;
        if about.built.is_empty() {
            return Err(DriverError::Unsupported(
                "the device does not tell when its program was built".into(),
            ));
        }
        let parts = [
            ("version", about.version),
            ("built", about.built),
            ("project", about.project),
            ("project_version", about.project_version),
        ];
        let parts = parts.into_iter().filter(|(_, v)| !v.is_empty());
        let parts: std::collections::BTreeMap<String, String> =
            parts.map(|(k, v)| (k.to_owned(), v)).collect();
        let all: Vec<&str> = parts.values().map(String::as_str).collect();
        Ok(Fingerprint {
            method: "ESPHome version and build time".into(),
            value: sha256_hex(all.join("\0").as_bytes()),
            confidence: Confidence::Hint,
            parts,
        })
    }

    async fn read_io(&self, ep: &Endpoint, ranges: &[IoRange]) -> DriverResult<IoReport> {
        // A wrong address is found before the device is troubled.
        select(Vec::new(), ranges)?;
        let (_, entities, readings) = look(ep).await?;
        let points = entities.iter().zip(&readings);
        let points = points.map(|(e, r)| entities::point(e, r)).collect();
        Ok(IoReport {
            source: IoSource::Firmware,
            points: select(points, ranges)?,
        })
    }
}
