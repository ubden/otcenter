use std::time::Duration;

use otc_core::Endpoint;
use otc_sim::{Sim, Wire};

pub async fn tcp<W: Wire>(device: W) -> (Sim<W>, Endpoint) {
    let sim = Sim::tcp(([127, 0, 0, 1], 0), device).await.unwrap();
    let ep = endpoint(sim.addr.port());
    (sim, ep)
}

pub fn endpoint(port: u16) -> Endpoint {
    let mut ep = Endpoint::new("127.0.0.1").with_port(port);
    ep.timeout = Duration::from_millis(400);
    ep
}
