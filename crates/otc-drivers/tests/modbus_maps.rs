mod common;

#[path = "modbus_maps/allow_list.rs"]
mod allow_list;
#[path = "modbus_maps/faults.rs"]
mod faults;
#[path = "modbus_maps/frames.rs"]
mod frames;
#[path = "modbus_maps/noise.rs"]
mod noise;
#[path = "modbus_maps/trouble.rs"]
mod trouble;

use common::{endpoint, tcp};
use otc_core::*;
use otc_drivers::modbus_maps::{ALL, MapDriver};
use otc_sim::{
    Behavior, Wire,
    modbus_maps::{MapDevice, Naming},
};

/// Makes a virtual device.
type Maker = fn() -> MapDevice;
/// Each device with the driver that belongs to it.
const PLANT: [(Maker, &str); 7] = [
    (MapDevice::m241, "schneider-m2x1"),
    (MapDevice::m251, "schneider-m2x1"),
    (MapDevice::m262, "schneider-m2x1"),
    (MapDevice::m221, "schneider-m221"),
    (MapDevice::dvp, "delta-dvp"),
    (MapDevice::weintek, "weintek"),
    (MapDevice::fbs, "fatek-fbs"),
];

fn driver(id: &str) -> MapDriver {
    MapDriver(ALL.into_iter().find(|p| p.id == id).unwrap())
}

fn bytes(hex: &str) -> Vec<u8> {
    hex.as_bytes()
        .chunks(2)
        .map(|c| u8::from_str_radix(std::str::from_utf8(c).unwrap(), 16).unwrap())
        .collect()
}

fn extra(id: &Identity) -> Vec<(&str, &str)> {
    (id.extra.iter())
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect()
}

/// Severity and code of everything a report says.
fn codes(h: &HealthReport) -> Vec<(Severity, &str)> {
    (h.diagnostics.iter())
        .map(|d| (d.severity, d.code.as_str()))
        .collect()
}

fn metrics(h: &HealthReport) -> Vec<(&str, f64, &str)> {
    (h.metrics.iter())
        .map(|m| (m.id.as_str(), m.value, m.unit.as_str()))
        .collect()
}

#[test]
fn the_drivers_are_registered_and_claim_only_what_is_tested() {
    for profile in ALL {
        let info = otc_drivers::by_id(profile.id).unwrap().info();
        assert_eq!(info.options[0].default, profile.unit.to_string());
        for c in &info.capabilities {
            assert_eq!(c.evidence, Evidence::Simulated);
            assert!(!c.note.tr.is_empty() && !c.note.en.is_empty());
        }
        let can = |f| info.capabilities.iter().any(|c| c.function == f);
        assert_eq!(can(Function::Io), !profile.terminals.is_empty());
        assert_eq!(can(Function::Fingerprint), profile.id != "fatek-fbs");
        assert!(!can(Function::ProgramRead));
    }
}

#[tokio::test]
async fn schneider_controllers_name_themselves() {
    let m2x1 = driver("schneider-m2x1");
    for (plc, order_code, product) in [
        (MapDevice::m241(), "TM241CE24T", "0701"),
        (MapDevice::m251(), "TM251MESE", "0702"),
        (MapDevice::m262(), "TM262L20MESE8T", "0810"),
    ] {
        plc.set_bytes(60_006, &[5, 1, 8, 4]);
        let (sim, ep) = tcp(plc).await;
        let id = m2x1.identify(&ep).await.unwrap();
        assert_eq!(id.vendor.as_deref(), Some("Schneider Electric"));
        assert_eq!(id.order_code.as_deref(), Some(order_code));
        assert_eq!(id.firmware.as_deref(), Some("05.01.12.06"));
        assert_eq!(id.serial.as_deref(), Some("123456"));
        assert_eq!(id.name.as_deref(), Some("dolum_hatti"));
        assert_eq!(
            extra(&id),
            [
                ("boot_version", "05.01.08.04"),
                ("mac", "00:80:F4:0A:1B:2C"),
                ("product_code", product),
            ]
        );
        assert_eq!(sim.requests(), 5);
    }

    let (sim, ep) = tcp(MapDevice::m221()).await;
    let m221 = driver("schneider-m221");
    let id = m221.identify(&ep).await.unwrap();
    assert_eq!(id.model.as_deref(), Some("TM221CE16R"));
    assert_eq!((id.serial, id.name), (None, None));
    assert_eq!(sim.requests(), 1);
    // Nothing else in an M221 tells what it is, and a version alone does not either.
    let version = Naming::Objects(vec![(2, "1.0".into())], 3);
    for naming in [Naming::Unknown, version] {
        sim.device.memory().naming = naming;
        let e = m221.identify(&ep).await.unwrap_err();
        assert_eq!(e.kind(), ErrorKind::Unsupported);
    }

    // Registers without a name are not a name.
    let plc = MapDevice::m262();
    plc.set(60_059, &[0xFFFF; 8]);
    let (_sim, ep) = tcp(plc).await;
    assert_eq!(m2x1.identify(&ep).await.unwrap().name, None);
}

#[tokio::test]
async fn values_in_an_unproven_order_are_only_shown_raw() {
    let m2x1 = driver("schneider-m2x1");
    // Another order of bytes, a version that reads the same both ways, no text to compare.
    for case in 0..3 {
        let (sim, ep) = tcp(MapDevice::m262()).await;
        match case {
            0 => sim.device.swap_bytes(60_002, 6),
            1 => {
                sim.device.set_bytes(60_004, &[5, 5, 12, 12]);
                let same = vec![(1, "TM262L20".into()), (2, "05.05.12.12".into())];
                sim.device.memory().naming = Naming::Objects(same, 3);
            }
            _ => sim.device.memory().naming = Naming::Unknown,
        }
        let id = m2x1.identify(&ep).await.unwrap();
        assert_eq!((id.serial.as_deref(), id.name.as_deref()), (None, None));
        assert!(id.model.as_deref().unwrap().starts_with("TM262L20"));
        assert!(!id.extra.contains_key("mac") && !id.extra.contains_key("boot_version"));
        assert_eq!(id.extra["raw_60002"].len(), 29, "six registers");
        assert!(id.extra["raw_60056"].starts_with("8000 0AF4 2C1B"));
        assert_eq!(id.firmware.is_none(), case == 2);
    }
}

#[tokio::test]
async fn the_others_tell_what_their_registers_hold() {
    let (_sim, ep) = tcp(MapDevice::dvp()).await;
    let id = driver("delta-dvp").identify(&ep).await.unwrap();
    assert_eq!(id.vendor.as_deref(), Some("Delta Electronics"));
    assert_eq!((id.model.as_deref(), id.firmware.as_deref()), (None, None));
    assert_eq!(
        extra(&id),
        [
            ("extension_input_points", "8"),
            ("extension_output_points", "6"),
            ("os_code", "8840"),
            ("program_capacity_steps", "7920"),
            ("right_side_modules", "1"),
        ]
    );

    let (sim, ep) = tcp(MapDevice::weintek()).await;
    let id = driver("weintek").identify(&ep).await.unwrap();
    assert_eq!(id.firmware.as_deref(), Some("2024-05-14"));
    assert_eq!(id.name.as_deref(), Some("paketleme_2"));
    assert_eq!(
        extra(&id),
        [
            ("model_code", "66051"),
            ("project_date", "2026-11-03"),
            ("project_size_kb", "3375"),
            ("tool_version", "61001"),
        ]
    );
    // 0 stands for "unknown".
    sim.device.set(9025, &[0; 4]);
    let id = driver("weintek").identify(&ep).await.unwrap();
    assert_eq!(id.firmware, None);

    let (_sim, ep) = tcp(MapDevice::fbs()).await;
    let id = driver("fatek-fbs").identify(&ep).await.unwrap();
    assert_eq!(id.model.as_deref(), Some("FBs-32MC"));
    assert_eq!(extra(&id), [("model_code", "0104")]);
}

#[tokio::test]
async fn reports_every_mode() {
    use Condition::{Fault, Ok, Reachable, Warning};
    use RunMode::{Pause, Run, Stop, Unknown};
    let check = async |plc: MapDevice, id: &str, modes: &[(u16, RunMode, Condition)]| {
        let (sim, ep) = tcp(plc).await;
        for &(value, mode, condition) in modes {
            sim.device.set(60_012, &[value]);
            let h = driver(id).health(&ep).await.unwrap();
            assert_eq!((h.mode, h.condition), (mode, condition), "{id} {value}");
        }
    };
    let m2x1 = [
        (0, Stop, Warning),
        (1, Stop, Warning),
        (2, Run, Ok),
        (3, Unknown, Reachable),
        (4, Stop, Fault),
        (8, Pause, Warning),
    ];
    for plc in [MapDevice::m241(), MapDevice::m251(), MapDevice::m262()] {
        check(plc, "schneider-m2x1", &m2x1).await;
    }
    // The same value, the opposite meaning.
    let m221 = [
        (0, Stop, Warning),
        (1, Unknown, Reachable),
        (2, Stop, Warning),
        (3, Run, Ok),
        (4, Stop, Fault),
        (5, Unknown, Reachable),
    ];
    check(MapDevice::m221(), "schneider-m221", &m221).await;

    let (sim, ep) = tcp(MapDevice::dvp()).await;
    let h = driver("delta-dvp").health(&ep).await.unwrap();
    assert_eq!((h.mode, h.condition), (Run, Ok));
    let times = [
        ("scan_time", 1.2, "ms"),
        ("scan_time_min", 0.8, "ms"),
        ("scan_time_max", 5.7, "ms"),
    ];
    assert_eq!(metrics(&h), times);
    sim.device.set_coil(0x0BE8, false);
    let h = driver("delta-dvp").health(&ep).await.unwrap();
    assert_eq!((h.mode, h.condition), (Stop, Warning));
    assert!(h.metrics.is_empty(), "old times of a stopped program");

    let (sim, ep) = tcp(MapDevice::fbs()).await;
    let h = driver("fatek-fbs").health(&ep).await.unwrap();
    assert_eq!((h.mode, h.condition), (Run, Ok));
    let times = [
        ("scan_time", 5.0, "ms"),
        ("scan_time_min", 3.0, "ms"),
        ("scan_time_max", 11.0, "ms"),
    ];
    assert_eq!(metrics(&h), times);
    sim.device.set(4139, &[0]);
    let h = driver("fatek-fbs").health(&ep).await.unwrap();
    assert_eq!((h.mode, h.condition), (Stop, Warning));

    let (_sim, ep) = tcp(MapDevice::weintek()).await;
    let h = driver("weintek").health(&ep).await.unwrap();
    assert_eq!((h.mode, h.condition), (Unknown, Reachable));
    // The SD card and the USB disk give 0, which is no value.
    let values = [("load", 17.0, "%"), ("memory_free", 180_000.0, "KB")];
    assert_eq!(metrics(&h), values);
}

#[tokio::test]
async fn terminals_are_read_across_byte_borders() {
    let names = |r: &IoReport| -> Vec<String> {
        (r.points.iter())
            .filter(|p| p.value == Some(1.0))
            .map(|p| p.address.clone())
            .collect()
    };
    let (sim, ep) = tcp(MapDevice::dvp()).await;
    let dvp = driver("delta-dvp");
    // Y7, Y10 and Y377 in octal are the outputs 7, 8 and 255. X has an area of its own.
    for coil in [7, 8, 255] {
        sim.device.set_coil(0x0500 + coil, true);
    }
    for input in [0, 8, 255] {
        (sim.device.memory().discrete).insert(0x0400 + input, true);
    }
    let r = dvp.read_io(&ep, &[IoRange::new("Y6", 4)]).await.unwrap();
    assert_eq!(r.source, IoSource::ProcessImage);
    let all: Vec<_> = r.points.iter().map(|p| p.address.as_str()).collect();
    assert_eq!(all, ["Y6", "Y7", "Y10", "Y11"]);
    assert!(r.points.iter().all(|p| p.direction == Direction::Output));
    assert_eq!(names(&r), ["Y7", "Y10"]);
    let r = dvp.read_io(&ep, &[IoRange::new("Y0", 256)]).await.unwrap();
    assert_eq!(names(&r), ["Y7", "Y10", "Y377"]);
    let both = [IoRange::new("x0", 256), IoRange::new("Y0", 8)];
    let r = dvp.read_io(&ep, &both).await.unwrap();
    assert_eq!(names(&r), ["X0", "X10", "X377", "Y7"]);
    assert_eq!(r.points[8].direction, Direction::Input);
    assert_eq!(r.points[256].direction, Direction::Output);

    let (sim, ep) = tcp(MapDevice::fbs()).await;
    for coil in [7, 10, 1000, 1008, 1255] {
        sim.device.set_coil(coil, true);
    }
    let ranges = [
        IoRange::new("X0", 16),
        IoRange::new("y7", 4),
        IoRange::new("X250", 6),
    ];
    let r = driver("fatek-fbs").read_io(&ep, &ranges).await.unwrap();
    assert_eq!(names(&r), ["X0", "X8", "Y7", "Y10", "X255"]);
    let of = |i: usize| (r.points[i].direction, r.points[i].forced);
    assert_eq!(of(0), (Direction::Input, None));
    assert_eq!(of(16), (Direction::Output, None));
}

#[tokio::test]
async fn what_a_family_does_not_offer_is_said_without_a_request() {
    for (device, id) in PLANT {
        let (sim, ep) = tcp(device()).await;
        let d = driver(id);
        let unsupported = |e: DriverError| assert_eq!(e.kind(), ErrorKind::Unsupported, "{id}");
        unsupported(d.capture(&ep, &Progress::silent()).await.unwrap_err());
        if id == "fatek-fbs" {
            unsupported(d.fingerprint(&ep).await.unwrap_err());
        } else {
            let e = d.read_io(&ep, &[IoRange::new("%I0.0", 1)]).await;
            if id == "delta-dvp" {
                assert_eq!(e.unwrap_err().kind(), ErrorKind::Precondition);
            } else {
                unsupported(e.unwrap_err());
            }
        }
        for ranges in [vec![], vec![IoRange::new("Y0", 2000)]] {
            let e = d.read_io(&ep, &ranges).await.unwrap_err();
            assert_eq!(e.kind(), ErrorKind::Precondition);
        }
        assert_eq!(sim.requests(), 0, "{id}");
    }
}

#[tokio::test]
async fn the_fingerprint_moves_with_the_program_and_nothing_else() {
    for (device, id) in PLANT.into_iter().filter(|p| p.1 != "fatek-fbs") {
        let (sim, ep) = tcp(device()).await;
        let d = driver(id);
        let before = d.fingerprint(&ep).await.unwrap();
        let exact = before.confidence == Confidence::Exact;
        assert_eq!(exact, id == "schneider-m221", "{id}");
        // A stop, a fault and other numbers of the running machine.
        sim.device.set(0, &[7, 7, 7]);
        match id {
            "schneider-m2x1" => sim.device.set(60_012, &[4, 2, 3, 0x0102, 0xFFFD]),
            "schneider-m221" => sim.device.set(60_012, &[4]),
            "delta-dvp" => {
                sim.device.set_coil(0x0BE8, false);
                sim.device.set(0x13F2, &[99, 9, 999]);
            }
            _ => sim.device.set(9025, &[88]),
        }
        assert_eq!(d.fingerprint(&ep).await.unwrap(), before, "{id}");
        sim.device.edit_program();
        let after = d.fingerprint(&ep).await.unwrap();
        assert_ne!(after.value, before.value, "{id}");
        assert_eq!((after.method, after.parts), (before.method, before.parts));
    }

    let value = async |plc: MapDevice, id: &str| {
        let (_sim, ep) = tcp(plc).await;
        driver(id).fingerprint(&ep).await.unwrap().value
    };
    assert_eq!(
        value(MapDevice::m221(), "schneider-m221").await,
        "91F3 0000 0000 0000 0000 0000 0000"
    );
    assert_eq!(value(MapDevice::dvp(), "delta-dvp").await, "7920-E110");
}

#[tokio::test]
async fn no_fingerprint_without_a_program() {
    for (device, id, first, blank) in [
        (MapDevice::m241(), "schneider-m2x1", 60_028, vec![0; 8]),
        (MapDevice::m262(), "schneider-m2x1", 60_028, vec![0xFFFF; 8]),
        // "No application", with a signature left over.
        (MapDevice::m241(), "schneider-m2x1", 60_012, vec![0]),
        (MapDevice::m221(), "schneider-m221", 60_028, vec![0; 7]),
        (MapDevice::m221(), "schneider-m221", 60_012, vec![0]),
        (MapDevice::dvp(), "delta-dvp", 0x13EB, vec![0]),
    ] {
        device.set(first, &blank);
        let (_sim, ep) = tcp(device).await;
        let e = driver(id).fingerprint(&ep).await.unwrap_err();
        assert_eq!(e.kind(), ErrorKind::Unsupported, "{id} {first}");
    }
}
