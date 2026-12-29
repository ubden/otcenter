use otc_core::{Capture, Credentials, Driver, DriverError, Endpoint, HealthReport, Progress};
use otc_drivers::shelly::ShellyDriver;
use otc_sim::{Sim, shelly::*};

use crate::common::tcp;

pub const PASSWORD: &str = "gizli/parola:1 ş";

/// Second generation, with a password.
pub async fn fan() -> (Sim<Shelly>, Endpoint) {
    start(Device::fan_relay(Some(PASSWORD))).await
}

/// First generation, with a password.
pub async fn lamp() -> (Sim<Shelly>, Endpoint) {
    start(Device::old_lamp(Some(PASSWORD))).await
}

pub async fn start(device: Device) -> (Sim<Shelly>, Endpoint) {
    let (sim, ep) = tcp(Shelly::new(device)).await;
    (sim, with_account(&ep, "", PASSWORD))
}

pub fn with_account(ep: &Endpoint, user: &str, password: &str) -> Endpoint {
    let credentials = Credentials {
        username: user.into(),
        password: password.into(),
    };
    Endpoint {
        credentials: Some(credentials),
        ..ep.clone()
    }
}

/// What came out of every function after `identify`, which needs no password.
pub async fn run_all(ep: &Endpoint) -> Vec<Option<DriverError>> {
    let errors = vec![
        ShellyDriver.health(ep).await.err(),
        ShellyDriver.fingerprint(ep).await.err(),
        ShellyDriver.read_io(ep, &[]).await.err(),
        ShellyDriver.capture(ep, &Progress::silent()).await.err(),
    ];
    let shown = format!("{errors:?} {ep:?}");
    let words = ["gizli", "Basic", "Digest", "nonce", "Z2l6bGk"];
    assert!(!words.iter().any(|w| shown.contains(w)), "{shown}");
    errors
}

pub async fn capture(ep: &Endpoint) -> Capture {
    let capture = ShellyDriver.capture(ep, &Progress::silent()).await;
    capture.unwrap()
}

pub fn codes(report: &HealthReport) -> Vec<&str> {
    report.diagnostics.iter().map(|d| d.code.as_str()).collect()
}

/// How often somebody tried to sign in.
pub fn sign_ins(sim: &Sim<Shelly>) -> usize {
    let seen = sim.device.seen();
    let with = seen
        .iter()
        .filter(|s| !s.header("authorization").is_empty());
    with.count()
}
