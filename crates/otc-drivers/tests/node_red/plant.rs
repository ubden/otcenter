use otc_core::{Credentials, Diagnostic, Endpoint, HealthReport};
use otc_sim::{Sim, node_red::*};

use crate::common::tcp;

pub const USER: &str = "izleme";
pub const PASSWORD: &str = "gizli/parola&1";

/// The filling line of the demo plant, and an endpoint with the right account.
pub async fn line() -> (Sim<NodeRed>, Endpoint) {
    start(Runtime::filling_line(USER, PASSWORD)).await
}

pub async fn start(runtime: Runtime) -> (Sim<NodeRed>, Endpoint) {
    let (sim, ep) = tcp(NodeRed::new(runtime)).await;
    (sim, with_password(ep, PASSWORD))
}

pub fn with_password(ep: Endpoint, password: &str) -> Endpoint {
    let credentials = Credentials {
        username: USER.into(),
        password: password.into(),
    };
    Endpoint {
        credentials: Some(credentials),
        ..ep
    }
}

pub fn without_account(ep: &Endpoint) -> Endpoint {
    Endpoint {
        credentials: None,
        ..ep.clone()
    }
}

pub fn codes(report: &HealthReport) -> Vec<&str> {
    report.diagnostics.iter().map(|d| d.code.as_str()).collect()
}

pub fn find<'r>(report: &'r HealthReport, code: &str) -> &'r Diagnostic {
    let found = report.diagnostics.iter().find(|d| d.code == code);
    found.unwrap_or_else(|| panic!("no {code} in {:?}", codes(report)))
}

/// `GET /flows` and so on, as the runtime saw them.
pub fn requests(sim: &Sim<NodeRed>) -> Vec<String> {
    let seen = sim.device.seen();
    seen.iter()
        .map(|s| format!("{} {}", s.method, s.path))
        .collect()
}

pub fn count(sim: &Sim<NodeRed>, request: &str) -> usize {
    requests(sim).iter().filter(|r| *r == request).count()
}
