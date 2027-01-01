use otc_sim::{
    Behavior, enip::EnipDevice, modbus::ModbusDevice, node_red::*, s7::S7Cpu, xgt::XgtPlc,
};

use super::*;

fn cpu(name: &str, slot: u8) -> S7Cpu {
    S7Cpu {
        slot: Some(slot),
        ..S7Cpu::cpu_315(name)
    }
}

#[tokio::test]
async fn a_chosen_protocol_finds_its_devices_and_their_slot() {
    let ip = net();
    let first = at(ip(1), 0, cpu("Dolum", 2)).await;
    let port = first.addr.port();
    let _second = at(ip(2), port, cpu("Paket", 1)).await;
    let _other = at(ip(3), port, ModbusDevice::default()).await;
    let silent = at(ip(4), port, cpu("Sessiz", 2)).await;
    silent.set_behavior(Behavior::Silent);
    let refusing = at(ip(5), port, cpu("Kapalı", 2)).await;
    refusing.set_behavior(Behavior::Refusing);

    let found = run(search(&format!("{}-6", ip(1)), way("s7", port)), vec![]).await;
    let seen: Vec<_> = found
        .iter()
        .map(|d| {
            let w = only(d);
            assert_eq!((w.driver.as_str(), w.port), ("s7", Some(port)));
            assert!(!w.asks_password);
            (
                d.address.clone(),
                w.identity.name.clone(),
                w.options["slot"].clone(),
            )
        })
        .collect();
    let one = |d, name: &str, slot: &str| (ip(d).to_string(), Some(name.into()), slot.into());
    assert_eq!(seen, [one(1, "Dolum", "2"), one(2, "Paket", "1")]);
    // Reading only, also while searching.
    let asked = first.device.seen.lock().unwrap().clone();
    assert!(
        asked.iter().all(|(kind, _)| [1, 7].contains(kind)),
        "{asked:?}"
    );
}

/// Only the broker can be found. The boards behind it have no address of their own here.
#[tokio::test]
async fn a_board_behind_a_broker_is_looked_for_by_its_broker() {
    let ip = net();
    let broker = at(ip(1), 0, ModbusDevice::default()).await;
    let port = broker.addr.port();
    let mut chosen = way("tasmota-mqtt", port).unwrap();
    chosen.options.insert("tls".into(), "on".into());
    let range = format!("{}-2", ip(1));
    let found = run(search(&range, Some(chosen.clone())), vec![]).await;
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].ports, [port]);
    let w = only(&found[0]);
    assert_eq!((w.driver.as_str(), w.port), ("tasmota-mqtt", Some(port)));
    assert_eq!(w.options["tls"], "on");

    // Without a port it is the one for an encrypted connection.
    let _secret = at(ip(2), 8883, ModbusDevice::default()).await;
    chosen.port = None;
    let found = run(search(&range, Some(chosen)), vec![]).await;
    let seen: Vec<_> = found.iter().map(|d| (&*d.address, &d.ports[..])).collect();
    assert_eq!(seen, [(&*ip(2).to_string(), &[8883][..])]);
}

/// Ports above 1024, so that this also runs where the lower ones need a right of their own.
#[tokio::test]
async fn without_a_choice_the_open_ports_tell_the_protocol() {
    let ip = net();
    let _logix = at(ip(1), 44818, EnipDevice::compactlogix()).await;
    let _xgt = at(ip(2), 2004, XgtPlc::xgk_cpuh()).await;
    let line = NodeRed::new(Runtime::filling_line("izleme", "gizli/parola"));
    let line = at(ip(3), 1880, line).await;
    let found = run(search(&format!("{}-4", ip(1)), None), vec![]).await;
    let seen: Vec<_> = found
        .iter()
        .map(|d| {
            (
                only(d).driver.as_str(),
                d.ports.as_slice(),
                only(d).asks_password,
            )
        })
        .collect();
    assert_eq!(
        seen,
        [
            ("cip", &[44818][..], false),
            ("xgt", &[2004][..], false),
            ("node-red", &[1880][..], true),
        ]
    );
    assert!(only(&found[0]).identity.model.is_some());
    assert!(line.device.seen().iter().all(|s| s.method == "GET"));
    assert_eq!(line.device.with(|r| r.live_tokens()), 0);
}

#[tokio::test]
async fn a_search_ends_when_nobody_listens() {
    let ip = net();
    let all = search(&format!("{}/24", ip(0)), way("modbus", 1));
    let (out, mut steps) = mpsc::channel(1);
    let task = tokio::spawn(all.run_at(vec![], out));
    steps.recv().await.unwrap();
    drop(steps);
    let ended = tokio::time::timeout(Duration::from_secs(2), task).await;
    ended.expect("it still searches").unwrap();
}
