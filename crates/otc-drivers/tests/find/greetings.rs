//! Nobody signs in while searching, also where the account is known already.

use otc_core::{Credentials, DriverError, Endpoint, Greeting};
use otc_drivers::by_id;
use otc_sim::{
    esphome::{Board, Esphome},
    ftp::{FtpDevice, FtpSim},
    raspberry::{Raspberry, RaspberryModel, RaspberrySim},
    shelly::{Device, Shelly},
    siemens_web::{Family, State, WebCpu},
    tls::TlsFront,
    xgt::XgtPlc,
};
use rcgen::{CertifiedKey, generate_simple_self_signed};

use super::*;

const HERE: (Ipv4Addr, u16) = (Ipv4Addr::LOCALHOST, 0);

async fn greet(driver: &str, port: u16) -> Result<Greeting, DriverError> {
    let mut ep = Endpoint::new("127.0.0.1").with_port(port);
    ep.timeout = Duration::from_secs(2);
    ep.credentials = Some(Credentials {
        username: "admin".into(),
        password: "test-only".into(),
    });
    by_id(driver).unwrap().greet(&ep).await
}

#[tokio::test]
async fn the_web_api_shows_the_certificate_that_a_person_has_to_confirm() {
    let state =
        State::new(Family::S71500, 42).with_user("admin", "test-only", &["read_diagnostics"]);
    let cpu = Sim::tcp(HERE, WebCpu::new(state)).await.unwrap();
    let CertifiedKey { cert, signing_key } =
        generate_simple_self_signed(vec!["127.0.0.1".into()]).unwrap();
    let (cert, key) = (cert.pem(), signing_key.serialize_pem());
    let front = TlsFront::start(HERE.into(), cpu.addr, &cert, &key);
    let front = front.await.unwrap();
    let greeting = greet("siemens-web", front.addr.port()).await.unwrap();
    assert!(greeting.asks_password);
    assert_eq!(greeting.identity.vendor.as_deref(), Some("Siemens"));
    // Nothing is trusted in silence: the fingerprint is not part of the suggestion.
    assert!(greeting.options.is_empty());
    assert_eq!(cpu.device.called(), ["Api.Browse"]);
    assert_eq!(cpu.device.state().open_sessions(), 0);
}

#[tokio::test]
async fn an_ssh_server_is_only_listened_to() {
    let pi = RaspberrySim::start(HERE, Raspberry::new(RaspberryModel::Pi4))
        .await
        .unwrap();
    let greeting = greet("raspberry", pi.addr.port()).await.unwrap();
    assert!(greeting.asks_password);
    assert!(greeting.identity.extra["greeting"].starts_with("SSH-2.0-"));
    assert_eq!(pi.device.sign_ins(), 0);

    let other = Sim::tcp(HERE, otc_sim::modbus::ModbusDevice::default())
        .await
        .unwrap();
    assert!(greet("raspberry", other.addr.port()).await.is_err());
}

#[tokio::test]
async fn a_file_server_tells_its_name_before_the_sign_in() {
    let got = FtpSim::start(HERE, FtpDevice::got2000()).await.unwrap();
    let greeting = greet("hmi-ftp", got.addr.port()).await.unwrap();
    assert!(greeting.asks_password);
    assert_eq!(greeting.identity.model.as_deref(), Some("GOT2000"));
    assert_eq!(greeting.options["panel"], "got2000");
    let asked = got.device.state().seen.clone();
    assert!(
        !asked
            .iter()
            .any(|c| c.starts_with("USER") || c.starts_with("PASS")),
        "{asked:?}"
    );

    // Another panel does not say which one it is, so a person has to.
    let panel = FtpSim::start(HERE, FtpDevice::weintek()).await.unwrap();
    let greeting = greet("hmi-ftp", panel.addr.port()).await.unwrap();
    assert_eq!((greeting.identity.model, greeting.options.len()), (None, 0));

    let nj = FtpSim::start(HERE, FtpDevice::nj501()).await.unwrap();
    let greeting = greet("omron-ftp", nj.addr.port()).await.unwrap();
    assert_eq!(greeting.identity.vendor.as_deref(), Some("Omron"));
}

#[tokio::test]
async fn a_controller_of_ls_tells_its_family_when_the_code_is_clear() {
    for (plc, family) in [
        (XgtPlc::xgk_cpuh(), None),
        (XgtPlc::xgi_cpuu(), Some("xgi")),
        (XgtPlc::xgr_cpuh(), Some("xgr")),
        (XgtPlc::xec(), Some("xec")),
    ] {
        let plc = Sim::tcp(HERE, plc).await.unwrap();
        let greeting = greet("xgt", plc.addr.port()).await.unwrap();
        let told = greeting.options.get("family").map(String::as_str);
        assert_eq!(told, family);
        assert_eq!(greeting.identity.vendor.as_deref(), Some("LS ELECTRIC"));
    }
}

#[tokio::test]
async fn boards_tell_whether_they_have_a_password() {
    for password in [None, Some("test-only")] {
        let relay = Shelly::new(Device::fan_relay(password));
        let relay = Sim::tcp(HERE, relay).await.unwrap();
        let greeting = greet("shelly", relay.addr.port()).await.unwrap();
        assert_eq!(greeting.asks_password, password.is_some());
        assert!(greeting.identity.model.is_some());
        assert_eq!(relay.device.seen().len(), 1);
    }
    for key in [None, Some([7; 32])] {
        let board = Sim::tcp(HERE, Esphome::new(Board::boiler_room(key)))
            .await
            .unwrap();
        let greeting = greet("esphome", board.addr.port()).await.unwrap();
        assert_eq!(greeting.asks_password, key.is_some());
        assert_eq!(greeting.identity.name.is_some(), key.is_none());
    }
}
