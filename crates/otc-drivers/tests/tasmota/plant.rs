use otc_core::{Credentials, Driver, DriverError, Endpoint, HealthReport};
use otc_drivers::tasmota::TasmotaDriver;
use otc_sim::{Sim, tasmota_http::*};

use crate::common::tcp;

/// With signs that mean something in an address.
pub const PASSWORD: &str = "gizli/parola&1 %ş";

/// The relay of a pump with a web password, and an endpoint that knows it.
pub async fn relay() -> (Sim<TasmotaHttp>, Endpoint) {
    start(Board::pump_relay(Some(PASSWORD))).await
}

pub async fn start(board: Board) -> (Sim<TasmotaHttp>, Endpoint) {
    let (sim, ep) = tcp(TasmotaHttp::new(board)).await;
    (sim, with_password(&ep, PASSWORD))
}

pub fn with_password(ep: &Endpoint, password: &str) -> Endpoint {
    let credentials = Credentials {
        username: String::new(),
        password: password.into(),
    };
    Endpoint {
        credentials: Some(credentials),
        ..ep.clone()
    }
}

/// What came out of every function that reads. No error may show password or address.
pub async fn run_all(ep: &Endpoint) -> Vec<Option<DriverError>> {
    let errors = vec![
        TasmotaDriver.identify(ep).await.err(),
        TasmotaDriver.health(ep).await.err(),
        TasmotaDriver.read_io(ep, &[]).await.err(),
    ];
    let shown = format!("{errors:?} {ep:?}");
    let words = ["gizli", "Basic", "YWRtaW4", "cmnd", "/cm"];
    assert!(!words.iter().any(|w| shown.contains(w)), "{shown}");
    errors
}

pub fn codes(report: &HealthReport) -> Vec<&str> {
    report.diagnostics.iter().map(|d| d.code.as_str()).collect()
}

/// The commands the board got, and whether the password came along.
pub fn asked(sim: &Sim<TasmotaHttp>) -> Vec<(String, bool)> {
    let seen = sim.device.seen();
    seen.iter()
        .map(|s| (s.query["cmnd"].clone(), s.basic().is_some()))
        .collect()
}
