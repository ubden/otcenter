//! Boards with Tasmota that are asked over HTTP, without a broker. The driver for boards
//! behind a broker is [`crate::mqtt::TasmotaDriver`].
//!
//! Written from the sources of Tasmota 9.5 to 16.1 (`HandleHttpCommand`, `CmndStatus`,
//! `CmndGpio`) and tasmota.github.io/docs/Commands; see
//! `docs/arastirma/iot-pinler-saglik.md`.

mod answers;
mod board;
mod health;
mod permit;

use async_trait::async_trait;
use otc_core::*;

use self::{
    answers::{Device, Firmware, Network, part},
    board::{Board, PORT, foreign},
};
use crate::boards::{capability, select, text::cleaned};

pub use permit::{OnlyLists, QUESTIONS, Question};

/// Older releases answer `GPIORead` with "Unknown" and blink their LED about it.
const GPIO_READ: permit::Release = (13, 3, 0);

pub struct TasmotaDriver;

/// Asks one question the way the driver does. Everything outside the allow-list is
/// `Blocked` before a connection is made.
pub async fn send(ep: &Endpoint, question: Question<'_>) -> DriverResult<()> {
    Board::new(ep)?.ask(question).await.map(drop)
}

#[async_trait]
impl Driver for TasmotaDriver {
    fn info(&self) -> DriverInfo {
        DriverInfo {
            id: "tasmota".into(),
            name: "Tasmota (HTTP)".into(),
            transport: Transport::Tcp,
            default_port: PORT,
            options: Vec::new(),
            needs_credentials: true,
            capabilities: vec![
                capability(
                    Function::Identify,
                    "Ad, yonga, MAC adresi ve sürüm. Parola, kartın web parolasıdır; ağdan şifresiz geçer ve 9.3 sürümünden itibaren kullanılabilir. 15.5 veya daha yeni sürümle kurulan kartlar yalnızca SetOption128 1 komutu verilmişse yanıt verir.",
                    "Name, chip, MAC address and version. The password is the web password of the board; it crosses the network unencrypted and can be used from version 9.3 on. Boards set up with version 15.5 or newer answer only after the command SetOption128 1.",
                ),
                capability(
                    Function::Health,
                    "Eksik web parolası, yeniden başlama nedeni, çökme kaydı, bellek ve Wi-Fi sinyali",
                    "Missing web password, reason of the last start, crash record, memory and Wi-Fi signal",
                ),
                capability(
                    Function::Io,
                    "Pinlerin işlevi ve seviyesi, 13.3 sürümünden itibaren. Adında _i olan işlevlerde 0 açık demektir.",
                    "Function and level of the pins, from version 13.3 on. Where the function ends in _i, 0 means on.",
                ),
            ],
        }
    }

    async fn try_again(&self, ep: &Endpoint) {
        board::forget_refusal(ep);
    }

    async fn identify(&self, ep: &Endpoint) -> DriverResult<Identity> {
        let answer = Board::new(ep)?.ask(Question::Text("Status 0")).await?;
        let firmware: Firmware = part(answer.body(), "StatusFWR").ok_or_else(foreign)?;
        let network: Network = part(answer.body(), "StatusNET").unwrap_or_default();
        let device: Device = part(answer.body(), "Status").unwrap_or_default();
        let module = device.module.map(|m| m.to_string());
        let extra = [
            ("ip", &network.ip),
            ("hostname", &network.hostname),
            ("built", &firmware.build_date_time),
            ("core", &firmware.core),
            ("module", &module),
        ];
        Ok(Identity {
            model: cleaned(&firmware.hardware, 40),
            serial: cleaned(&network.mac, 24),
            firmware: cleaned(&firmware.version, 60).map(|v| format!("Tasmota {v}")),
            name: cleaned(&device.device_name, 60),
            extra: extra
                .into_iter()
                .filter_map(|(key, value)| Some((key.to_owned(), cleaned(value, 60)?)))
                .collect(),
            ..Identity::default()
        })
    }

    async fn health(&self, ep: &Endpoint) -> DriverResult<HealthReport> {
        let mut board = Board::new(ep)?;
        let answer = board.ask(Question::Text("Status 0")).await?;
        health::judge(answer.body(), board.is_open()).ok_or_else(foreign)
    }

    async fn read_io(&self, ep: &Endpoint, ranges: &[IoRange]) -> DriverResult<IoReport> {
        // A wrong address is found before the board is troubled.
        select(Vec::new(), ranges)?;
        let mut board = Board::new(ep)?;
        let answer = board.ask(Question::Text("Status 2")).await?;
        let firmware: Firmware = part(answer.body(), "StatusFWR").ok_or_else(foreign)?;
        let release = firmware.release();
        if release.is_none_or(|r| r < GPIO_READ) {
            return Err(DriverError::Unsupported(
                "Tasmota tells the levels of its pins from version 13.3 on".into(),
            ));
        }
        let hardware = firmware.hardware.as_deref().unwrap_or_default();
        let list = match OnlyLists::of(release, hardware) {
            Some(proof) => Question::AllPins(proof),
            None => Question::Text("GPIO"),
        };
        let functions = board.ask(list).await?;
        let levels = board.ask(Question::Text("GPIORead")).await?;
        let points = answers::points(functions.body(), levels.body()).ok_or_else(foreign)?;
        Ok(IoReport {
            source: IoSource::Firmware,
            points: select(points, ranges)?,
        })
    }
}
