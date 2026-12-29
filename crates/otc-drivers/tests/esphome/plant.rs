use otc_core::{Credentials, Driver, DriverError, Endpoint, HealthReport, Progress};
use otc_drivers::esphome::EsphomeDriver;
use otc_sim::{Sim, esphome::*};

use crate::common::tcp;

pub const KEY: [u8; 32] = [0x5a; 32];

/// The boiler room with encryption, and an endpoint with its key.
pub async fn boiler() -> (Sim<Esphome>, Endpoint) {
    start(Board::boiler_room(Some(KEY))).await
}

/// The same board as many people have it: without a key.
pub async fn open_boiler() -> (Sim<Esphome>, Endpoint) {
    start(Board::boiler_room(None)).await
}

pub async fn start(board: Board) -> (Sim<Esphome>, Endpoint) {
    let key = board.key_text();
    let (sim, ep) = tcp(Esphome::new(board)).await;
    (sim, with_key(&ep, &key))
}

pub fn with_key(ep: &Endpoint, key: &str) -> Endpoint {
    let credentials = (!key.is_empty()).then(|| Credentials {
        username: String::new(),
        password: key.into(),
    });
    Endpoint {
        credentials,
        ..ep.clone()
    }
}

/// What came out of every function of the driver.
pub async fn run_all(ep: &Endpoint) -> Vec<Option<DriverError>> {
    let d = EsphomeDriver;
    vec![
        d.identify(ep).await.err(),
        d.health(ep).await.err(),
        d.fingerprint(ep).await.err(),
        d.read_io(ep, &[]).await.err(),
        d.capture(ep, &Progress::silent()).await.err(),
    ]
}

pub fn codes(report: &HealthReport) -> Vec<&str> {
    report.diagnostics.iter().map(|d| d.code.as_str()).collect()
}
