use otc_drivers::find::Target;
use otc_sim::{
    enip::EnipDevice,
    shelly::{Device, Shelly},
};

use super::*;

/// Answers every question with the same datagram.
struct Announcer(Vec<u8>);

impl Wire for Announcer {
    type Session = ();

    fn frame_len(buf: &[u8]) -> Option<usize> {
        Some(buf.len())
    }

    fn reply(&self, _: &mut (), _: &[u8]) -> Vec<Vec<u8>> {
        vec![self.0.clone()]
    }
}

fn target<W>(sim: &Sim<W>) -> Target {
    Target {
        from: Ipv4Addr::LOCALHOST,
        to: sim.addr,
    }
}

fn labels(name: &str) -> Vec<u8> {
    let one = |l: &str| [&[l.len() as u8], l.as_bytes()].concat();
    [name.split('.').flat_map(one).collect(), vec![0]].concat()
}

fn announcement(service: &str, name: &str, text: &[&str]) -> Vec<u8> {
    let whole = format!("{name}.{service}");
    let mut packet = vec![0, 0, 0x84, 0, 0, 0, 0, 1, 0, 0, 0, 1];
    let text: Vec<u8> = text
        .iter()
        .flat_map(|t| [&[t.len() as u8], t.as_bytes()].concat())
        .collect();
    for (owner, kind, data) in [(service, 12, labels(&whole)), (&whole, 16, text)] {
        packet.extend(labels(owner));
        packet.extend([0, kind, 0, 1, 0, 0, 0, 10]);
        packet.extend((data.len() as u16).to_be_bytes());
        packet.extend(data);
    }
    packet
}

/// The CPU is asked once more over TCP, which gives the way to connect to it.
#[tokio::test]
async fn a_broadcast_finds_a_controller() {
    let ip = net();
    let device = Sim::udp((ip(1), 0), EnipDevice::compactlogix())
        .await
        .unwrap();
    let range = ip(1).to_string();
    let calls = vec![Call::Cip(target(&device))];
    let found = run(search(&range, way("cip", 1)), calls).await;
    assert_eq!(found.len(), 1);
    assert_eq!(only(&found[0]).driver, "cip");
    assert!(only(&found[0]).identity.serial.is_some());
    // Asked twice, because datagrams get lost, and reported once.
    assert_eq!(device.requests(), 2);

    // What is outside of the range stays out of the list, whoever answers.
    let calls = vec![Call::Cip(target(&device))];
    assert_eq!(
        run(search(&ip(2).to_string(), way("cip", 1)), calls).await,
        []
    );
    // A search for something else asks nobody.
    let calls = vec![Call::Cip(target(&device))];
    run(search(&range, way("modbus", 1)), calls).await;
    assert_eq!(device.requests(), 4);
}

#[tokio::test]
async fn an_announced_board_needs_no_knock() {
    let ip = net();
    let text = [
        "version=2026.12.0",
        "mac=a4cf12b0c1d2",
        "board=esp32dev",
        "friendly_name=Kazan dairesi",
        "api_encryption=Noise_NNpsk0_25519_ChaChaPoly_SHA256",
    ];
    let packet = announcement("_esphomelib._tcp.local", "kazan", &text);
    let board = Sim::udp((ip(7), 0), Announcer(packet)).await.unwrap();
    let calls = vec![Call::Names(target(&board))];
    let found = run(search(&ip(7).to_string(), way("esphome", 1)), calls).await;
    let w = only(&found[0]);
    assert_eq!(
        (w.driver.as_str(), w.port, w.asks_password),
        ("esphome", None, true)
    );
    assert_eq!(w.identity.name.as_deref(), Some("Kazan dairesi"));
    assert_eq!(w.identity.model.as_deref(), Some("esp32dev"));
    assert_eq!(w.identity.firmware.as_deref(), Some("ESPHome 2026.12.0"));
}

#[tokio::test]
async fn a_page_is_only_looked_at_when_a_shelly_announces_it() {
    let ip = net();
    let packet = |name| announcement("_http._tcp.local", name, &[]);
    let relay = Sim::udp((ip(1), 0), Announcer(packet("shelly1-AABBCC")))
        .await
        .unwrap();
    let printer = Sim::udp((ip(2), 0), Announcer(packet("Yazıcı")))
        .await
        .unwrap();
    let calls = vec![Call::Names(target(&relay)), Call::Names(target(&printer))];
    let found = run(search(&format!("{}-2", ip(1)), None), calls).await;
    // Nobody answers on port 80 of these addresses, so there is nothing to connect to.
    assert_eq!(found, []);

    let page = Shelly::new(Device::old_lamp(None));
    let Ok(page) = Sim::tcp((ip(1), 80), page).await else {
        return; // Linux keeps this port for the administrator.
    };
    let calls = vec![Call::Names(target(&relay))];
    let found = run(search(&ip(1).to_string(), way("shelly", 1)), calls).await;
    assert_eq!(only(&found[0]).driver, "shelly");
    assert_eq!(page.device.seen().len(), 1);
}
