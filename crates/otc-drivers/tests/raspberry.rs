//! The Raspberry Pi driver against the virtual computers of `otc-sim`.

#[path = "raspberry/backup.rs"]
mod backup;
#[path = "raspberry/guard.rs"]
mod guard;
#[path = "raspberry/hostile.rs"]
mod hostile;
#[path = "raspberry/reading.rs"]
mod reading;
#[path = "raspberry/sign_in.rs"]
mod sign_in;

use std::time::Duration;

use otc_core::{Credentials, Endpoint};
use otc_sim::raspberry::{Raspberry, RaspberryModel, RaspberrySim};

const PASSWORD: &str = "sim-raspberry";

async fn start(model: RaspberryModel) -> (RaspberrySim, Endpoint) {
    let sim = RaspberrySim::start(([127, 0, 0, 1], 0), Raspberry::new(model))
        .await
        .unwrap();
    let ep = endpoint(&sim);
    (sim, ep)
}

/// A connection as a person sets it up, with the key confirmed.
fn endpoint(sim: &RaspberrySim) -> Endpoint {
    let mut ep = Endpoint::new("127.0.0.1")
        .with_port(sim.addr.port())
        .with_option("host_key", sim.device.host_key());
    ep.timeout = Duration::from_millis(400);
    sign_with(ep, PASSWORD)
}

fn sign_with(mut ep: Endpoint, secret: &str) -> Endpoint {
    ep.credentials = Some(Credentials {
        username: "otcenter".into(),
        password: secret.into(),
    });
    ep
}
