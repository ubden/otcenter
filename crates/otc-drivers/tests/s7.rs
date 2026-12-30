mod common;

use common::tcp;
use otc_core::*;
use otc_drivers::s7::S7Driver;
use otc_sim::{
    Behavior,
    s7::{Block, S7Cpu},
};

#[tokio::test]
async fn identifies_the_cpu() {
    let (_sim, ep) = tcp(S7Cpu::cpu_315("HAT-3")).await;
    let id = S7Driver.identify(&ep).await.unwrap();
    assert_eq!(id.order_code.as_deref(), Some("6ES7 315-2EH14-0AB0"));
    assert_eq!(id.firmware.as_deref(), Some("V3.2.14"));
    assert_eq!(id.model.as_deref(), Some("CPU 315-2 PN/DP"));
    assert_eq!(id.name.as_deref(), Some("HAT-3"));
    assert_eq!(id.serial.as_deref(), Some("S C-X4U421302009"));
}

#[tokio::test]
async fn reports_mode_and_faults() {
    let (sim, ep) = tcp(S7Cpu::cpu_315("A")).await;
    let h = S7Driver.health(&ep).await.unwrap();
    assert_eq!((h.condition, h.mode), (Condition::Ok, RunMode::Run));

    sim.device.state.lock().unwrap().mode = RunMode::Stop;
    let h = S7Driver.health(&ep).await.unwrap();
    assert_eq!((h.condition, h.mode), (Condition::Warning, RunMode::Stop));

    sim.device.state.lock().unwrap().bus_fault = true;
    let h = S7Driver.health(&ep).await.unwrap();
    assert_eq!(h.condition, Condition::Fault);
    assert_eq!(h.diagnostics[0].code, "LED 0x000b");
    assert!(!h.leaves_open("LED 0x0001"));

    // The CPU answers, but not this list: the bus fault is not over.
    sim.device.state.lock().unwrap().tells_leds = false;
    let h = S7Driver.health(&ep).await.unwrap();
    assert_eq!((h.contact, h.mode), (Contact::Device, RunMode::Stop));
    assert!(h.diagnostics.is_empty());
    assert!(h.leaves_open("LED 0x000b") && h.leaves_open("LED 0x0001"));
}

#[tokio::test]
async fn backs_up_every_user_block_byte_for_byte() {
    let (sim, ep) = tcp(S7Cpu::cpu_315("A")).await;
    let capture = S7Driver.capture(&ep, &Progress::silent()).await.unwrap();
    let state = sim.device.state.lock().unwrap();
    let user: Vec<&Block> = state.blocks.iter().filter(|b| b.kind != b'D').collect();
    // The 600-byte data block spans several upload fragments.
    assert!(user.iter().any(|b| b.image().len() > 600));
    assert_eq!(capture.artifacts.len(), user.len() + 1);
    for b in user {
        let prefix = match b.kind {
            b'8' => "OB",
            b'E' => "FB",
            b'C' => "FC",
            b'A' => "DB",
            _ => "SDB",
        };
        let path = format!("blocks/{prefix}{}.mc7", b.number);
        let stored = capture
            .artifacts
            .iter()
            .find(|a| a.path == path)
            .unwrap_or_else(|| panic!("{path} is missing"));
        assert_eq!(stored.bytes, b.image(), "{path}");
    }
    assert!(
        !capture.missing.is_empty(),
        "the lack of symbols must be stated"
    );
}

#[tokio::test]
async fn fingerprint_moves_only_for_the_edited_block() {
    let (sim, ep) = tcp(S7Cpu::cpu_315("A")).await;
    let before = S7Driver.fingerprint(&ep).await.unwrap();
    assert_eq!(before, S7Driver.fingerprint(&ep).await.unwrap());
    sim.device.edit_block(b'C', 105, &[1, 2, 3]);
    let after = S7Driver.fingerprint(&ep).await.unwrap();
    assert_ne!(before.value, after.value);
    let changed: Vec<_> = after
        .parts
        .iter()
        .filter(|(k, v)| before.parts.get(*k) != Some(v))
        .map(|(k, _)| k.as_str())
        .collect();
    assert_eq!(changed, ["FC105"]);
}

#[tokio::test]
async fn protection_is_reported_and_not_worked_around() {
    let (sim, ep) = tcp(S7Cpu::cpu_315("A")).await;
    sim.device.state.lock().unwrap().read_protected = true;
    let before = sim.requests();
    assert!(matches!(
        S7Driver.capture(&ep, &Progress::silent()).await,
        Err(DriverError::Protected(_))
    ));
    // Connect, set up, two identification lists and one refused block request.
    assert!(
        sim.requests() - before <= 8,
        "driver kept trying after a refusal"
    );
    assert!(
        S7Driver.identify(&ep).await.is_ok(),
        "identification stays available"
    );
}

#[tokio::test]
async fn reads_inputs_and_outputs_from_the_process_image() {
    let (sim, ep) = tcp(S7Cpu::cpu_315("A")).await;
    {
        let mut s = sim.device.state.lock().unwrap();
        s.inputs[0] = 0b0000_0101;
        s.inputs[1] = 0b0000_0010;
        s.outputs[4] = 0b1000_0000;
        s.inputs[64..66].copy_from_slice(&(-120i16).to_be_bytes());
    }
    let ranges = [
        IoRange::new("I0.0", 14),
        IoRange::new("A4.6", 2),
        IoRange::new("IW64", 1),
    ];
    let report = S7Driver.read_io(&ep, &ranges).await.unwrap();
    assert_eq!(report.source, IoSource::ProcessImage);
    assert_eq!(report.points.len(), 17);
    let on: Vec<_> = report
        .points
        .iter()
        .filter(|p| p.value == Some(1.0))
        .map(|p| p.address.as_str())
        .collect();
    assert_eq!(on, ["I0.0", "I0.2", "I1.1", "Q4.7"]);
    assert_eq!(report.points[14].direction, Direction::Output);
    assert_eq!(
        report.points[16],
        IoPoint::analog("IW64", Direction::Input, -120.0)
    );
}

#[tokio::test]
async fn a_long_range_is_read_in_parts() {
    let (sim, ep) = tcp(S7Cpu::cpu_315("A")).await;
    sim.device.state.lock().unwrap().inputs = vec![0xFF; 700];
    let report = S7Driver
        .read_io(&ep, &[IoRange::new("IW0", 300)])
        .await
        .unwrap();
    assert_eq!(report.points.len(), 300);
    assert!(report.points.iter().all(|p| p.value == Some(-1.0)));
}

#[tokio::test]
async fn refused_or_missing_addresses_are_told_apart() {
    let (sim, ep) = tcp(S7Cpu::cpu_315("A")).await;
    let read = |start: &str| {
        let (ep, ranges) = (ep.clone(), [IoRange::new(start, 8)]);
        async move { S7Driver.read_io(&ep, &ranges).await }
    };
    assert!(matches!(
        read("I500.0").await,
        Err(DriverError::Unsupported(_))
    ));
    assert!(matches!(
        read("M0.0").await,
        Err(DriverError::Precondition(_))
    ));
    sim.device.state.lock().unwrap().put_get = false;
    assert!(matches!(
        read("I0.0").await,
        Err(DriverError::Precondition(_))
    ));
}

#[tokio::test]
async fn bad_connections_fail_cleanly() {
    let (sim, ep) = tcp(S7Cpu::cpu_315("A")).await;
    sim.set_behavior(Behavior::Silent);
    assert_eq!(S7Driver.identify(&ep).await, Err(DriverError::Timeout));
    sim.set_behavior(Behavior::Truncated);
    let e = S7Driver.identify(&ep).await.unwrap_err();
    assert!(
        matches!(e, DriverError::Protocol(_) | DriverError::Unreachable(_)),
        "{e:?}"
    );
    drop(sim);
    let e = S7Driver.identify(&ep).await.unwrap_err();
    assert!(
        matches!(e, DriverError::Unreachable(_) | DriverError::Timeout),
        "{e:?}"
    );
}

#[tokio::test]
async fn monitoring_and_backup_send_only_read_functions() {
    let (sim, ep) = tcp(S7Cpu::cpu_315("A")).await;
    S7Driver.identify(&ep).await.unwrap();
    S7Driver.health(&ep).await.unwrap();
    S7Driver.fingerprint(&ep).await.unwrap();
    S7Driver
        .read_io(&ep, &[IoRange::new("Q0.0", 8)])
        .await
        .unwrap();
    S7Driver.capture(&ep, &Progress::silent()).await.unwrap();
    let allowed = [
        (1, 0xF0),
        (1, 0x04),
        (1, 0x1D),
        (1, 0x1E),
        (1, 0x1F),
        (7, 0x44),
        (7, 0x43),
    ];
    let seen = sim.device.seen.lock().unwrap();
    assert!(seen.iter().all(|f| allowed.contains(f)), "{seen:?}");
}
