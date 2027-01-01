#[path = "ftp/allow_list.rs"]
mod allow_list;
#[path = "ftp/backup.rs"]
mod backup;
#[path = "ftp/encryption.rs"]
mod encryption;
#[path = "ftp/frames.rs"]
mod frames;
#[path = "ftp/haul.rs"]
mod haul;
#[path = "ftp/hostile.rs"]
mod hostile;
#[path = "ftp/restore.rs"]
mod restore;
#[path = "ftp/strange.rs"]
mod strange;
#[path = "ftp/trouble.rs"]
mod trouble;

use std::{sync::LazyLock, time::Duration};

use otc_core::*;
use otc_drivers::ftp::{FtpClient, FtpDriver, Limits, OMRON, Profile};
use otc_sim::{
    Behavior,
    ftp::{Drip, FtpDevice, FtpSim, ListForm, Trouble},
};
use rcgen::{CertifiedKey, generate_simple_self_signed};

const SCHNEIDER: FtpDriver = FtpDriver::SCHNEIDER;
const HMI: FtpDriver = FtpDriver::HMI;
/// As delivered, but it does not wait a minute.
const QUICK_OMRON: FtpDriver = FtpDriver(&[Profile {
    settle: Duration::from_millis(30),
    ..OMRON
}]);

const UNHURRIED: Limits = Limits {
    time: Duration::from_secs(300),
    patience: Duration::from_secs(20),
};

struct Certificate {
    pem: String,
    key: String,
    sha256: String,
}

fn certificate() -> Certificate {
    let CertifiedKey { cert, signing_key } =
        generate_simple_self_signed(["127.0.0.1".to_owned()]).unwrap();
    Certificate {
        pem: cert.pem(),
        key: signing_key.serialize_pem(),
        sha256: sha256_hex(cert.der()),
    }
}

static CERTIFICATE: LazyLock<Certificate> = LazyLock::new(certificate);

fn m241() -> FtpDevice {
    FtpDevice::m241(&CERTIFICATE.pem, &CERTIFICATE.key).unwrap()
}

fn endpoint(port: u16) -> Endpoint {
    let mut ep = Endpoint::new("127.0.0.1").with_port(port);
    ep.timeout = Duration::from_secs(5);
    ep.credentials = Some(Credentials {
        username: "otc-oku".into(),
        password: "Gizli parola 1".into(),
    });
    ep
}

async fn start(device: FtpDevice) -> (FtpSim, Endpoint) {
    let sim = FtpSim::start(([127, 0, 0, 1], 0), device).await.unwrap();
    let ep = endpoint(sim.addr.port());
    (sim, ep)
}

async fn modicon() -> (FtpSim, Endpoint) {
    let (sim, ep) = start(m241()).await;
    (sim, ep.with_option("tls_sha256", &*CERTIFICATE.sha256))
}

async fn plain_modicon() -> (FtpSim, Endpoint) {
    let (sim, ep) = start(FtpDevice::m262()).await;
    (sim, ep.with_option("tls", "off"))
}

async fn panel(kind: &str) -> (FtpSim, Endpoint) {
    let device = match kind {
        "got2000" => FtpDevice::got2000(),
        "weintek" => FtpDevice::weintek(),
        _ => FtpDevice::dop100(),
    };
    let (sim, ep) = start(device).await;
    (sim, ep.with_option("panel", kind))
}

fn seen(sim: &FtpSim) -> Vec<String> {
    sim.device.state().seen.clone()
}

fn count(sim: &FtpSim, verb: &str) -> usize {
    let is_verb = |line: &&String| line.split(' ').next() == Some(verb);
    seen(sim).iter().filter(is_verb).count()
}

async fn capture(driver: &FtpDriver, ep: &Endpoint) -> DriverResult<Capture> {
    driver.capture(ep, &Progress::silent()).await
}

#[test]
fn the_drivers_say_what_they_can_do() {
    let ids = [SCHNEIDER, FtpDriver::OMRON, HMI].map(|d| d.info().id);
    assert_eq!(ids, ["schneider-ftp", "omron-ftp", "hmi-ftp"]);
    for id in ids {
        assert!(otc_drivers::by_id(&id).is_some(), "{id} is registered");
    }
    let info = HMI.info();
    let project = info
        .capabilities
        .iter()
        .find(|c| c.function == Function::ProgramRead)
        .unwrap();
    assert_eq!(project.access, Access::None, "data is not a project");
    for info in [SCHNEIDER, FtpDriver::OMRON, HMI].map(|d| d.info()) {
        assert!(info.needs_credentials);
        assert!(info.capabilities.iter().all(|c| c.function != Function::Io));
        assert!(
            info.capabilities
                .iter()
                .all(|c| c.evidence != Evidence::FieldVerified)
        );
    }
}

#[tokio::test]
async fn a_device_is_only_called_what_it_calls_itself() {
    let (sim, ep) = start(FtpDevice::nj501()).await;
    let id = QUICK_OMRON.identify(&ep).await.unwrap();
    assert_eq!(id.model.as_deref(), Some("NJ501-1500"));
    assert_eq!(id.vendor.as_deref(), Some("Omron"));
    assert_eq!(
        seen(&sim),
        ["QUIT"],
        "the greeting comes before the sign-in"
    );

    let (sim, ep) = panel("got2000").await;
    let id = HMI.identify(&ep).await.unwrap();
    assert_eq!(id.model.as_deref(), Some("GOT2000"));
    assert_eq!(seen(&sim), ["QUIT"]);

    for kind in ["weintek", "dop100"] {
        let (_sim, ep) = panel(kind).await;
        let id = HMI.identify(&ep).await.unwrap();
        assert_eq!((id.vendor, id.model), (None, None), "{kind}");
    }

    let (_sim, ep) = modicon().await;
    let id = SCHNEIDER.identify(&ep).await.unwrap();
    assert_eq!((id.vendor, id.model, id.firmware), (None, None, None));
    assert_eq!(id.extra["version_ini"], "[Version]\nFw=5.1.9.34");
    assert_eq!(id.extra["greeting"], "FTP server ready");

    let (_sim, ep) = plain_modicon().await;
    let id = SCHNEIDER.identify(&ep).await.unwrap();
    assert!(!id.extra.contains_key("version_ini"), "an M262 has none");
}

#[tokio::test]
async fn health_shows_an_answer_and_never_a_mode() {
    let (sim, ep) = plain_modicon().await;
    let report = SCHNEIDER.health(&ep).await.unwrap();
    assert_eq!(report.condition, Condition::Reachable);
    assert_eq!(report.mode, RunMode::Unknown);
    let codes: Vec<_> = report.diagnostics.iter().map(|d| d.code.as_str()).collect();
    assert_eq!(codes, ["FTP", "crash.txt"]);
    assert!(
        report
            .diagnostics
            .iter()
            .all(|d| d.severity == Severity::Info)
    );
    assert!(report.diagnostics[1].text.en.contains("Nov 2 03:04"));

    // The file server has few places, so the next rounds leave it alone.
    for _ in 0..3 {
        assert_eq!(SCHNEIDER.health(&ep).await.unwrap(), report);
    }
    assert_eq!(sim.device.state().sessions, 1);
    SCHNEIDER.try_again(&ep).await;
    SCHNEIDER.health(&ep).await.unwrap();
    assert_eq!(sim.device.state().sessions, 2, "a person may look at once");

    let (_sim, ep) = modicon().await;
    let report = SCHNEIDER.health(&ep).await.unwrap();
    assert_eq!(report.diagnostics.len(), 1, "no crash record");
    for kind in ["got2000", "weintek", "dop100"] {
        let (_sim, ep) = panel(kind).await;
        let report = HMI.health(&ep).await.unwrap();
        assert_eq!(
            (report.condition, report.mode),
            (Condition::Reachable, RunMode::Unknown)
        );
        assert_eq!(report.diagnostics.len(), 1);
    }
}

#[tokio::test]
async fn inputs_and_outputs_are_not_made_up() {
    let (sim, ep) = modicon().await;
    for driver in [SCHNEIDER, QUICK_OMRON, HMI] {
        let r = driver.read_io(&ep, &[IoRange::new("%I0.0", 8)]).await;
        assert!(matches!(r, Err(DriverError::Unsupported(_))), "{r:?}");
    }
    assert_eq!(sim.device.state().sessions, 0);
}
