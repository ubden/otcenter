use super::*;

fn codes(h: &HealthReport) -> Vec<&str> {
    h.diagnostics.iter().map(|d| d.code.as_str()).collect()
}

#[tokio::test]
async fn logix_mode_comes_from_state_and_key() {
    use Condition::{Fault, Ok, Unknown, Warning};
    let (sim, ep) = tcp(EnipDevice::compactlogix()).await;
    for (status, mode, condition, expected) in [
        (0x1060, RunMode::Run, Ok, vec![]),
        (0x3060, RunMode::Monitor, Ok, vec![]),
        (0x3160, RunMode::Monitor, Warning, vec!["Status/8"]),
        (0x2070, RunMode::Program, Warning, vec![]),
        (0x3070, RunMode::Program, Warning, vec![]),
        (0x3260, RunMode::Monitor, Warning, vec!["Status/9"]),
        (0x3450, RunMode::Unknown, Fault, vec!["Status/10"]),
        (0x3850, RunMode::Unknown, Fault, vec!["Status/11"]),
        (0x3050, RunMode::Unknown, Fault, vec!["Status/4-7=5"]),
        // A minor fault more, and still the same trouble.
        (
            0x3150,
            RunMode::Unknown,
            Fault,
            vec!["Status/8", "Status/4-7=5"],
        ),
        // RUN and a major fault exclude each other.
        (0x1460, RunMode::Unknown, Fault, vec!["Status/10"]),
        (0x3860, RunMode::Unknown, Fault, vec!["Status/11"]),
        (0x3470, RunMode::Program, Fault, vec!["Status/10"]),
        (0x3040, RunMode::Unknown, Fault, vec!["Status/4-7=4"]),
        (0x0010, RunMode::Unknown, Warning, vec!["Status/4-7=1"]),
        // Running with the key in PROG contradicts itself, 3 is reserved.
        (0x2060, RunMode::Unknown, Unknown, vec![]),
        (0x0060, RunMode::Unknown, Unknown, vec![]),
        (0x3030, RunMode::Unknown, Unknown, vec![]),
        (0x7060, RunMode::Monitor, Ok, vec!["Status/14"]),
        (0xB060, RunMode::Monitor, Ok, vec!["Status/15"]),
    ] {
        sim.device.set_status(status);
        let h = EnipDriver.health(&ep).await.unwrap();
        assert_eq!((h.mode, h.condition), (mode, condition), "{status:04X}");
        assert_eq!(codes(&h), expected, "{status:04X}");
        // Faulted, although the bit of the major fault takes its place.
        let hidden = matches!(status, 0x3450 | 0x3850);
        assert_eq!(h.leaves_open("Status/4-7=5"), hidden, "{status:04X}");
    }
}

#[tokio::test]
async fn the_status_of_the_network_module_is_not_taken_for_the_controller() {
    let (sim, ep) = tcp(EnipDevice::controllogix()).await;
    sim.device.state.lock().unwrap().port.status = 0x3860;
    let ep = ep.with_option("slot", "2");
    let h = EnipDriver.health(&ep).await.unwrap();
    assert_eq!((h.mode, h.condition), (RunMode::Run, Condition::Ok));
}

#[tokio::test]
async fn micro800_mode_comes_from_attribute_8() {
    let (sim, ep) = tcp(EnipDevice::micro850()).await;
    for (state, status, mode, condition) in [
        (3, 0x0034, RunMode::Run, Condition::Ok),
        (2, 0x0034, RunMode::Program, Condition::Warning),
        (4, 0x0034, RunMode::Unknown, Condition::Fault),
        (5, 0x0034, RunMode::Unknown, Condition::Fault),
        (0, 0x0034, RunMode::Unknown, Condition::Unknown),
        (3, 0x0134, RunMode::Run, Condition::Warning),
        (3, 0x0834, RunMode::Unknown, Condition::Fault),
        (3, 0x0434, RunMode::Unknown, Condition::Fault),
    ] {
        sim.device.state.lock().unwrap().port.state = state;
        sim.device.set_status(status);
        let h = EnipDriver.health(&ep).await.unwrap();
        assert_eq!((h.mode, h.condition), (mode, condition), "{state}");
        assert_eq!(h.unjudged, [""; 0]);
    }
    // Firmware without the attribute: the mode stays open.
    sim.device.state.lock().unwrap().refusals = vec![(0x0E, bytes("8e001400"))];
    let h = EnipDriver.health(&ep).await.unwrap();
    assert_eq!((h.mode, h.condition), (RunMode::Unknown, Condition::Fault));
    assert_eq!(h.unjudged, ["State=4", "State=5"]);

    // The status word names the fault that attribute 8 has told before.
    sim.device.state.lock().unwrap().port.state = 4;
    let h = EnipDriver.health(&ep).await.unwrap();
    assert_eq!(codes(&h), ["Status/10"]);
    assert_eq!(h.unjudged, ["State=4"]);
}

#[tokio::test]
async fn slc_modes() {
    let (sim, ep) = tcp(EnipDevice::slc()).await;
    for value in 0..32u16 {
        let expected = match value {
            6 => RunMode::Monitor,
            30 => RunMode::Run,
            0 | 1 | 16 | 17 => RunMode::Program,
            3 | 27 => RunMode::Pause,
            _ => RunMode::Unknown,
        };
        sim.device.legacy(|p| p.status()[1] = value);
        let h = EnipDriver.health(&ep).await.unwrap();
        assert_eq!(h.mode, expected, "{value}");
        let told = matches!(value, 0 | 16 | 7..=9);
        assert_eq!(
            codes(&h),
            if told { vec!["S:1/0-4"] } else { vec![] },
            "{value}"
        );
    }
}

#[tokio::test]
async fn slc_faults_battery_forces_and_edits() {
    let (sim, ep) = tcp(EnipDevice::slc()).await;
    let set = |s1: u16, s5: u16, s6: u16| {
        sim.device.legacy(|p| {
            let s = p.status();
            (s[1], s[5], s[6]) = (s1, s5, s6);
        });
    };
    set(0x201E, 0, 0x0022);
    let h = EnipDriver.health(&ep).await.unwrap();
    assert_eq!((h.mode, h.condition), (RunMode::Stop, Condition::Fault));
    assert_eq!(codes(&h), ["S:6=0022h"]);
    assert!(h.diagnostics[0].text.en.contains("watchdog"));

    set(0x4026, 0x0B0D, 0);
    let h = EnipDriver.health(&ep).await.unwrap();
    assert_eq!(
        (h.mode, h.condition),
        (RunMode::Monitor, Condition::Warning)
    );
    let expected = [
        "S:1/5", "S:1/14", "S:5/0", "S:5/2", "S:5/3", "S:5/8", "S:5/9", "S:5/11",
    ];
    assert_eq!(codes(&h), expected);

    set(0x0046, 0, 0);
    sim.device.legacy(|p| (p.edits, p.owner) = (0xC0, 5));
    let h = EnipDriver.health(&ep).await.unwrap();
    assert_eq!(h.condition, Condition::Ok, "hints only: {h:?}");
    assert_eq!(codes(&h), ["S:1/6", "06/03 1/6", "06/03 1/7", "06/03 24=5"]);
    assert!(!h.leaves_open("06/03 24/0"));
    // An answer that ends before the byte with the file directory.
    sim.device.legacy(|p| p.short = Some(23));
    let h = EnipDriver.health(&ep).await.unwrap();
    assert_eq!(codes(&h), ["S:1/6", "06/03 1/6", "06/03 1/7"]);
    assert_eq!(h.unjudged, ["06/03 24/0"]);
    sim.device.legacy(|p| p.short = None);

    // A processor the manual does not describe: its extra bytes are not interpreted.
    sim.device.legacy(|p| p.code = 0x99);
    let h = EnipDriver.health(&ep).await.unwrap();
    assert_eq!(codes(&h), ["S:1/6"]);
    sim.device.legacy(|p| p.short = Some(19));
    let h = EnipDriver.health(&ep).await.unwrap();
    assert_eq!(h.mode, RunMode::Monitor);
}

#[tokio::test]
async fn plc5_modes_faults_and_scan_times() {
    let (sim, ep) = tcp(EnipDevice::plc5()).await;
    for (state, mode, condition) in [
        (0, RunMode::Program, Condition::Warning),
        (2, RunMode::Run, Condition::Ok),
        (4, RunMode::Program, Condition::Warning),
        (5, RunMode::Unknown, Condition::Unknown),
        (6, RunMode::Monitor, Condition::Ok),
        (7, RunMode::Unknown, Condition::Unknown),
        // Major fault that S:11 does not explain.
        (8, RunMode::Program, Condition::Fault),
        // The program does not go on before the fault is cleared.
        (8 | 2, RunMode::Unknown, Condition::Fault),
        (8 | 6, RunMode::Unknown, Condition::Fault),
    ] {
        sim.device.legacy(|p| p.mode = state);
        let h = EnipDriver.health(&ep).await.unwrap();
        assert_eq!((h.mode, h.condition), (mode, condition), "{state}");
        let scan: Vec<_> = h.metrics.iter().map(|m| (m.id.as_str(), m.value)).collect();
        assert_eq!(scan, [("scan_last", 12.0), ("scan_longest", 31.0)]);
    }

    sim.device.legacy(|p| {
        p.memory_protected = true;
        let s = p.status();
        (s[1], s[10], s[11]) = (0x2182, 1, 0x0101);
        (s[12], s[13], s[14]) = (16, 2, 7);
    });
    let h = EnipDriver.health(&ep).await.unwrap();
    let expected = ["S:11/0", "S:11/8", "S:1/8", "S:10/0", "06/03 17"];
    assert_eq!(codes(&h), expected);
    assert_eq!(h.unjudged, ["06/03 1/3"], "S:11 names the same fault");
    assert_eq!(
        h.diagnostics[1].text.en,
        "Watchdog time exceeded (code, file:rung 16, 2:7)"
    );

    // An older processor: only the first byte is used and the status file is not read.
    sim.device.legacy(|p| (p.code, p.mode) = (0x03, 2));
    let before = sim.requests();
    let h = EnipDriver.health(&ep).await.unwrap();
    assert_eq!((h.mode, h.condition), (RunMode::Run, Condition::Ok));
    assert!(h.metrics.is_empty());
    assert_eq!(sim.requests() - before, 4);
    for code in ["S:11/0", "S:11/15", "S:10/0", "S:1/0", "S:1/8", "06/03 18"] {
        assert!(h.leaves_open(code), "{code}");
    }
}

#[tokio::test]
async fn devices_of_other_makers_are_reachable_or_faulted() {
    // 0060 would be RUN on a Logix.
    let (sim, ep) = tcp(EnipDevice::other(243, 0x0E, "BMEP584040")).await;
    for (status, condition, expected) in [
        (0x0060, Condition::Reachable, vec![]),
        (0x0100, Condition::Warning, vec!["Status/8"]),
        (0x0460, Condition::Fault, vec!["Status/10"]),
        (0x0800, Condition::Fault, vec!["Status/11"]),
    ] {
        sim.device.set_status(status);
        let h = EnipDriver.health(&ep).await.unwrap();
        assert_eq!((h.mode, h.condition), (RunMode::Unknown, condition));
        assert_eq!(codes(&h), expected);
    }
    assert_eq!(sim.requests(), 4, "one ListIdentity each, no session");
}
