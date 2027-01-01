//! The application of a Modicon goes back, whole or not at all.

use super::*;
use otc_drivers::ftp::SchneiderWriter;
use otc_sim::ftp::Accident;

const APP: &str = "/usr/App/Application.app";
const CRC: &str = "/usr/App/Application.crc";
const SOURCE: &str = "/usr/App/Archive.prj";
const SYMBOLS: &str = "/usr/App/OpcUASymbolConf.map";
const CFG: &str = "/usr/Cfg/Machine.cfg";

fn permit() -> MaintenancePermit {
    MaintenancePermit::issue(PermitGates {
        job_id: "j".into(),
        device_id: "d".into(),
        typed_name_matches: true,
        safety_acknowledged: true,
        current_state_saved: true,
        identity_matches: true,
        no_safety_program: true,
    })
    .unwrap()
}

struct Line {
    sim: FtpSim,
    /// With the account that may only read.
    reader: Endpoint,
    writer: Endpoint,
    /// The version that goes back.
    old: Capture,
}

impl Line {
    /// A backup was made, and then somebody loaded another application.
    async fn start(device: FtpDevice, option: (&str, &str)) -> Self {
        let device = device.with_writer("otc-yaz", "Gizli parola 2");
        let (sim, mut reader) = start(device).await;
        reader = reader.with_option(option.0, option.1);
        // A device that is gone shall not hold the test up.
        reader.timeout = Duration::from_secs(2);
        let old = capture(&SCHNEIDER, &reader).await.unwrap();
        sim.device.edit_file(APP, &[7; 90_000]);
        sim.device.edit_file(CRC, &[1, 2, 3, 4]);
        sim.device.edit_file(CFG, b"param=1106;2\r\n");
        sim.device.edit_file(SYMBOLS, b"<new/>");
        let mut writer = reader.clone();
        writer.credentials = Some(Credentials {
            username: "otc-yaz".into(),
            password: "Gizli parola 2".into(),
        });
        Self {
            sim,
            reader,
            writer,
            old,
        }
    }

    async fn m241() -> Self {
        Self::start(m241(), ("tls_sha256", &CERTIFICATE.sha256)).await
    }

    async fn restore(&self, ep: &Endpoint) -> DriverResult<()> {
        let quiet = Progress::silent();
        SchneiderWriter
            .restore(ep, &self.old, &permit(), &quiet)
            .await
    }

    fn files(&self) -> Vec<(String, Vec<u8>)> {
        let state = self.sim.device.state();
        let files = state.files.iter();
        files.map(|(p, f)| (p.clone(), f.bytes.clone())).collect()
    }

    fn holds(&self, path: &str) -> Option<Vec<u8>> {
        let state = self.sim.device.state();
        state.files.get(path).map(|f| f.bytes.clone())
    }

    fn of_version(&self, path: &str) -> Vec<u8> {
        let path = path.trim_start_matches('/');
        let file = self.old.artifacts.iter().find(|a| a.path == path);
        file.unwrap().bytes.clone()
    }

    fn accidents(&self, list: impl IntoIterator<Item = Accident>) {
        self.sim.device.state().accidents.extend(list);
    }

    fn written(&self) -> Vec<String> {
        self.sim.device.state().written.clone()
    }
}

#[tokio::test]
async fn the_application_goes_back_and_nothing_else_changes() {
    let p = Line::m241().await;
    p.restore(&p.writer).await.unwrap();
    for path in [APP, CRC, CFG, SOURCE] {
        assert_eq!(p.holds(path), Some(p.of_version(path)), "{path}");
    }
    assert_eq!(p.holds(SYMBOLS), None, "the version had none");
    let gone = format!("-{SYMBOLS}");
    // What is the same already is not written, and the two that belong together come last.
    assert_eq!(p.written(), [CFG, &gone, APP, CRC]);
    assert_eq!(p.sim.device.state().harm, [""; 0]);
    let now = capture(&SCHNEIDER, &p.reader).await.unwrap();
    let proves = |c: &Capture| {
        let files = c
            .artifacts
            .iter()
            .filter(|a| SchneiderWriter.proves(&a.path));
        files
            .map(|a| (a.path.clone(), a.bytes.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(proves(&now), proves(&p.old));
    assert!(proves(&now).len() > 2);

    // Once more: there is nothing to do.
    p.restore(&p.writer).await.unwrap();
    assert_eq!(p.written().len(), 4);
}

#[tokio::test]
async fn an_older_controller_without_encryption_takes_it_too() {
    let p = Line::start(FtpDevice::m262(), ("tls", "off")).await;
    p.restore(&p.writer).await.unwrap();
    assert_eq!(p.holds(APP), Some(p.of_version(APP)));
    let firewall = "/usr/Cfg/FirewallDefault.cmd";
    assert!(!p.written().iter().any(|f| f == firewall));
}

#[tokio::test]
async fn an_account_that_may_only_read_changes_nothing() {
    let p = Line::m241().await;
    let before = p.files();
    let e = p.restore(&p.reader).await.unwrap_err();
    assert!(matches!(&e, DriverError::Precondition(t) if t.contains("ADD_REMOVE")));
    assert_eq!(p.files(), before);
    assert_eq!(count(&p.sim, "STOR"), 1, "asked once");
    let mut nobody = p.writer.clone();
    nobody.credentials.as_mut().unwrap().password = "başka".into();
    let e = p.restore(&nobody).await.unwrap_err();
    assert!(matches!(e, DriverError::Auth), "{e:?}");
    assert_eq!(p.files(), before);
}

#[tokio::test]
async fn what_breaks_off_once_is_done_again() {
    for accident in [Accident::Cut, Accident::Full, Accident::Half] {
        let p = Line::m241().await;
        // The second file is the application.
        p.accidents([Accident::None, accident]);
        p.restore(&p.writer).await.unwrap();
        assert_eq!(p.holds(APP), Some(p.of_version(APP)), "{accident:?}");
        assert_eq!(p.holds(CRC), Some(p.of_version(CRC)), "{accident:?}");
        assert_eq!(p.holds(SYMBOLS), None, "{accident:?}");
    }
}

#[tokio::test]
async fn what_never_fits_leaves_the_files_of_before() {
    let p = Line::m241().await;
    let before = p.files();
    p.accidents([
        Accident::None,
        Accident::Full,
        Accident::Full,
        Accident::Full,
    ]);
    let e = p.restore(&p.writer).await.unwrap_err();
    assert!(
        matches!(&e, DriverError::Precondition(t) if t.contains("nothing has changed")),
        "{e:?}"
    );
    assert_eq!(p.files(), before);
}

#[tokio::test]
async fn a_controller_that_goes_away_in_between_is_not_called_unchanged() {
    let p = Line::m241().await;
    p.accidents([Accident::None, Accident::Dead]);
    let e = p.restore(&p.writer).await.unwrap_err();
    assert!(
        matches!(&e, DriverError::Protocol(t) if t.contains("mixture")),
        "{e:?}"
    );
    // It is back, and the next restore ends the mixture.
    p.sim.device.state().is_dead = false;
    p.restore(&p.writer).await.unwrap();
    assert_eq!(p.holds(APP), Some(p.of_version(APP)));
    assert_eq!(p.holds(CRC), Some(p.of_version(CRC)));
}

#[tokio::test]
async fn an_empty_application_has_nothing_to_save() {
    let p = Line::m241().await;
    assert!(!SchneiderWriter.is_waiting(&p.writer).await.unwrap());
    p.sim.device.edit_file(APP, b"");
    assert!(SchneiderWriter.is_waiting(&p.writer).await.unwrap());
    p.restore(&p.writer).await.unwrap();
    assert_eq!(p.holds(APP), Some(p.of_version(APP)));
    // It may be there, but this account does not see it.
    let folder = "/usr/App".to_owned();
    p.sim.device.state().closed.insert(folder);
    assert!(!SchneiderWriter.is_waiting(&p.writer).await.unwrap());
}

#[tokio::test]
async fn a_source_project_without_an_application_is_not_replaced_unsaved() {
    let p = Line::m241().await;
    p.sim.device.state().files.remove(APP);
    let e = SchneiderWriter.is_waiting(&p.writer).await.unwrap_err();
    assert!(
        matches!(&e, DriverError::Precondition(t) if t.contains("Archive.prj")),
        "{e:?}"
    );
}

#[tokio::test]
async fn half_a_version_is_not_written() {
    let mut p = Line::m241().await;
    p.old.artifacts.retain(|a| !a.path.ends_with(".crc"));
    let sessions = p.sim.device.state().sessions;
    let e = p.restore(&p.writer).await.unwrap_err();
    assert!(matches!(e, DriverError::Precondition(_)), "{e:?}");
    assert_eq!(p.sim.device.state().sessions, sessions, "not even asked");
}
