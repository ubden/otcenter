mod common;

#[path = "enip/allow_list.rs"]
mod allow_list;
#[path = "enip/frames.rs"]
mod frames;
#[path = "enip/health.rs"]
mod health;
#[path = "enip/hostile.rs"]
mod hostile;
#[path = "enip/trouble.rs"]
mod trouble;

use std::time::Duration;

use common::{endpoint, tcp};
use otc_core::*;
use otc_drivers::enip::{CipIdentity, EnipClient, EnipDriver, Family};
use otc_sim::{
    Behavior, Sim, Wire,
    enip::{EnipDevice, EnipSession, Relay, Twist},
};

const DINT: u16 = 0xC4;

fn bytes(hex: &str) -> Vec<u8> {
    let digits: Vec<_> = hex.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    digits
        .chunks(2)
        .map(|c| u8::from_str_radix(std::str::from_utf8(c).unwrap(), 16).unwrap())
        .collect()
}

/// A CompactLogix whose program copies the AuditValue into a tag.
fn audited() -> EnipDevice {
    let plc = EnipDevice::compactlogix();
    let value = bytes("1122334455667708");
    plc.state.lock().unwrap().tags = [("OTC_Audit".into(), (DINT, value))].into();
    plc
}

fn controllogix_with_audit() -> EnipDevice {
    let plc = EnipDevice::controllogix();
    plc.state.lock().unwrap().tags = [("Audit".into(), (DINT, vec![1; 8]))].into();
    plc
}

/// Every device with the change value that suits it.
fn every_device() -> Vec<(EnipDevice, &'static str, &'static str)> {
    let slc = EnipDevice::slc();
    slc.legacy(|p| p.set_integer(7, 0, 0xBEEF));
    let micrologix = EnipDevice::micrologix();
    micrologix.legacy(|p| p.set_integer(255, 255, 0xBEEF));
    vec![
        (audited(), "0", "OTC_Audit"),
        (controllogix_with_audit(), "2", "Audit"),
        (EnipDevice::micro850(), "0", ""),
        (slc, "0", "N7:0"),
        (micrologix, "0", "N255:255"),
        (EnipDevice::plc5(), "0", ""),
        (EnipDevice::other(47, 0x0C, "NJ501-1300"), "0", ""),
    ]
}

/// How often a session was opened, once all of them have been given back.
async fn released(sim: &Sim<EnipDevice>) -> usize {
    let count = |code| {
        let commands = sim.device.commands.lock().unwrap();
        commands.iter().filter(|c| **c == code).count()
    };
    // The last frame gets no answer, so it may still be on its way.
    for _ in 0..100 {
        if count(0x65) == count(0x66) {
            return count(0x65);
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("{} of {} sessions given back", count(0x66), count(0x65));
}

#[tokio::test]
async fn identifies_a_compactlogix_through_its_slot() {
    let (sim, ep) = tcp(EnipDevice::compactlogix()).await;
    let id = EnipDriver.identify(&ep).await.unwrap();
    assert_eq!(id.vendor.as_deref(), Some("Rockwell Automation"));
    assert_eq!(id.model.as_deref(), Some("1769-L24ER-QB1B/A LOGIX5324ER"));
    assert_eq!(id.order_code.as_deref(), Some("1769-L24ER-QB1B/A"));
    assert_eq!(id.serial.as_deref(), Some("C01E335E"));
    assert_eq!(id.firmware.as_deref(), Some("27.11"));
    assert_eq!((id.hardware, id.name), (None, None), "not given by CIP");
    assert_eq!(id.extra, [("slot".into(), "0".into())].into());
    released(&sim).await;
    assert_eq!(
        *sim.device.commands.lock().unwrap(),
        [0x63, 0x65, 0x6F, 0x66]
    );
}

#[tokio::test]
async fn identifies_a_controllogix_behind_its_network_module() {
    let (_sim, ep) = tcp(EnipDevice::controllogix()).await;
    let id = EnipDriver.identify(&ep.with_option("slot", "2")).await;
    let id = id.unwrap();
    assert_eq!(id.model.as_deref(), Some("1756-L63/A LOGIX5563"));
    assert_eq!(id.extra["slot"], "2");
    assert_eq!(id.extra["network_module"], "1756-EN2T/D");
}

#[tokio::test]
async fn identifies_the_other_families() {
    for (device, model, code, frames) in [
        (
            EnipDevice::micro850(),
            "2080-L50E-24QBB",
            Some("2080-L50E-24QBB"),
            1,
        ),
        (EnipDevice::plc5(), "1785-L40E", Some("1785-L40E"), 1),
        (
            EnipDevice::slc(),
            "1747-L551 A/F - DC 2.19",
            Some("1747-L551"),
            4,
        ),
        (
            EnipDevice::other(1, 0x18, "PanelView Plus 7"),
            "PanelView Plus 7",
            None,
            1,
        ),
        (
            EnipDevice::other(243, 0x0E, "BMEP584040"),
            "BMEP584040",
            None,
            1,
        ),
    ] {
        let (sim, ep) = tcp(device).await;
        let id = EnipDriver.identify(&ep).await.unwrap();
        assert_eq!(id.model.as_deref(), Some(model));
        assert_eq!(id.order_code.as_deref(), code);
        released(&sim).await;
        assert_eq!(sim.requests(), frames, "{model}");
    }
    // The interface 1761-NET-ENI is not the processor behind it.
    let (_sim, ep) = tcp(EnipDevice::micrologix()).await;
    let id = EnipDriver.identify(&ep).await.unwrap();
    assert_eq!(id.extra["processor"], "1763-LEC");
}

#[tokio::test]
async fn logix_fingerprint_moves_with_tags_and_only_the_audit_value_with_logic() {
    let (sim, ep) = tcp(audited()).await;
    let first = EnipDriver.fingerprint(&ep).await.unwrap();
    assert_eq!(first.method, "logix-tag-changes");
    assert_eq!(first.value, "0005-0001-C580B203-C580B203-B847DEF8");
    assert_eq!(first.confidence, Confidence::Hint);
    assert_eq!(EnipDriver.fingerprint(&ep).await.unwrap(), first);
    sim.device.edit_logic();
    assert_eq!(EnipDriver.fingerprint(&ep).await.unwrap(), first);
    sim.device.edit_tags();
    assert_ne!(EnipDriver.fingerprint(&ep).await.unwrap(), first);

    let ep = ep.with_option("change_value", "OTC_Audit");
    let before = EnipDriver.fingerprint(&ep).await.unwrap();
    assert_eq!(before.method, "logix-audit-value");
    assert_eq!(before.confidence, Confidence::Hint);
    assert_eq!(before.parts["audit"], "0877665544332212");
    sim.device.edit_logic();
    let logic = EnipDriver.fingerprint(&ep).await.unwrap();
    assert_eq!(logic.parts["tags"], before.parts["tags"]);
    assert_ne!(logic.parts["audit"], before.parts["audit"]);
    sim.device.edit_tags();
    let tags = EnipDriver.fingerprint(&ep).await.unwrap();
    assert_ne!(tags.parts["tags"], logic.parts["tags"]);
    assert_eq!(tags.parts["audit"], logic.parts["audit"]);
}

#[tokio::test]
async fn slc_fingerprint_is_certain_only_with_the_rpc_word() {
    for device in [EnipDevice::slc(), EnipDevice::micrologix()] {
        let (sim, ep) = tcp(device).await;
        let first = EnipDriver.fingerprint(&ep).await.unwrap();
        assert_eq!(
            (first.method.as_str(), first.value.as_str()),
            ("slc-program-id", "1234")
        );
        assert_eq!(first.confidence, Confidence::Hint);
        sim.device.legacy(|p| p.edit_program());
        assert_eq!(EnipDriver.fingerprint(&ep).await.unwrap().value, "1235");

        for (address, file, element) in [("N7:3", 7, 3), ("N255:1", 255, 1), ("N9:255", 9, 255)] {
            let ep = ep.clone().with_option("change_value", address);
            sim.device.legacy(|p| p.set_integer(file, element, 0));
            let e = EnipDriver.fingerprint(&ep).await;
            assert!(
                matches!(e, Err(DriverError::Precondition(_))),
                "{address}: {e:?}"
            );
            sim.device.legacy(|p| p.set_integer(file, element, 0xBEEF));
            let sum = EnipDriver.fingerprint(&ep).await.unwrap();
            assert_eq!(
                (sum.method.as_str(), sum.value.as_str()),
                ("slc-rpc", "BEEF")
            );
            assert_eq!(sum.confidence, Confidence::Exact);
        }
    }
}

#[tokio::test]
async fn plc5_fingerprint_needs_a_finished_checksum() {
    let (sim, ep) = tcp(EnipDevice::plc5()).await;
    let first = EnipDriver.fingerprint(&ep).await.unwrap();
    assert_eq!(first.parts["program"], "1234");
    assert_eq!(first.parts["edited"], "1999-12-29 10:11:12");
    assert_eq!(first.confidence, Confidence::Hint);
    sim.device.legacy(|p| p.edit_program());
    let second = EnipDriver.fingerprint(&ep).await.unwrap();
    assert_eq!(second.parts["program"], "1335");
    assert_ne!(second.value, first.value);

    sim.device.legacy(|p| p.status()[1] &= !(1 << 13));
    let e = EnipDriver.fingerprint(&ep).await;
    assert!(matches!(e, Err(DriverError::Precondition(_))), "{e:?}");
    // A PLC-5/15 and a PLC-5/10 do not have the word.
    for code in [0x03, 0x22] {
        sim.device.legacy(|p| p.code = code);
        let e = EnipDriver.fingerprint(&ep).await;
        assert!(matches!(e, Err(DriverError::Unsupported(_))), "{e:?}");
    }
}

#[tokio::test]
async fn what_a_family_cannot_give_is_said_without_asking_for_it() {
    for device in [
        EnipDevice::micro850(),
        EnipDevice::other(47, 0x0C, "NJ501-1300"),
    ] {
        let (sim, ep) = tcp(device).await;
        let e = EnipDriver.fingerprint(&ep).await;
        assert!(matches!(e, Err(DriverError::Unsupported(_))), "{e:?}");
        assert_eq!(sim.requests(), 1, "only ListIdentity");
    }
    for (device, _, _) in every_device() {
        let (sim, ep) = tcp(device).await;
        let io = EnipDriver
            .read_io(&ep, &[IoRange::new("I:1.0/0", 16)])
            .await;
        assert!(matches!(io, Err(DriverError::Unsupported(_))), "{io:?}");
        let program = EnipDriver.capture(&ep, &Progress::silent()).await;
        assert!(matches!(program, Err(DriverError::Unsupported(_))));
        assert_eq!(sim.requests(), 0);
    }
}

#[test]
fn info_does_not_promise_more_than_was_tested() {
    let info = EnipDriver.info();
    assert_eq!((info.id.as_str(), info.default_port), ("cip", 44818));
    let slot = info.options.iter().find(|o| o.key == "slot").unwrap();
    assert_eq!(slot.default, "0");
    // A function that is listed counts as available, so the others must be missing.
    let listed: Vec<_> = info.capabilities.iter().map(|c| c.function).collect();
    let read = [Function::Identify, Function::Health, Function::Fingerprint];
    assert_eq!(listed, read);
    for c in &info.capabilities {
        assert_eq!(c.evidence, Evidence::Simulated);
        assert!(!c.note.tr.is_empty() && !c.note.en.is_empty());
    }
}
