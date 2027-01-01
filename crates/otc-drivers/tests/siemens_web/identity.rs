//! Name plate and change detection.

use otc_core::{Confidence, Driver, DriverError, Fingerprint};
use otc_drivers::siemens_web::SiemensWebDriver;
use otc_sim::siemens_web::Family;

use super::plant::*;

async fn trace(line: &Line) -> Fingerprint {
    SiemensWebDriver.fingerprint(&line.ep).await.unwrap()
}

/// The parts in which two fingerprints differ.
fn moved(a: &Fingerprint, b: &Fingerprint) -> Vec<String> {
    assert!(a.parts.keys().eq(b.parts.keys()));
    let names = a.parts.keys().filter(|n| a.parts[*n] != b.parts[*n]);
    let names: Vec<_> = names.cloned().collect();
    assert_eq!(names.is_empty(), a.value == b.value);
    names
}

#[tokio::test]
async fn reads_the_name_plate() {
    for family in [Family::S71500, Family::G2, Family::Redundant] {
        let line = start(cpu(family, 42)).await;
        let id = SiemensWebDriver.identify(&line.ep).await.unwrap();
        assert_eq!(id.vendor.as_deref(), Some("Siemens"));
        let (model, order) = match family {
            Family::G2 => ("CPU 1212C DC/DC/DC", "6ES7 212-1AG50-0XB0"),
            _ => ("CPU 1516-3 PN/DP", "6ES7 516-3AP03-0AB0"),
        };
        assert_eq!(id.model.as_deref(), Some(model));
        assert_eq!(id.order_code.as_deref(), Some(order));
        assert_eq!(id.serial.as_deref(), Some("S C-X4U123456789"));
        assert_eq!(id.firmware.as_deref(), Some("V4.2.0"));
        assert_eq!(id.hardware.as_deref(), Some("3"));
        assert_eq!(id.name.as_deref(), Some("S71500/ET200MP station_1"));
        assert_eq!(id.extra["module_name"], "PLC_1");
        assert_eq!(id.extra["project"], "Project1_V18");
        assert_eq!(id.extra["tia_portal"], "V18 SP1");
        assert!(!id.extra.contains_key("web_api_like"));
        line.assert_tidy();
    }
}

#[tokio::test]
async fn type_and_names_need_no_account() {
    let line = start(cpu(Family::S71500, 42)).await;
    let ep = without_account(&line.ep);
    let id = SiemensWebDriver.identify(&ep).await.unwrap();
    assert_eq!(id.model.as_deref(), Some("CPU 1516-3 PN/DP"));
    assert_eq!(id.extra["module_name"], "PLC_1");
    assert_eq!((id.serial, id.firmware), (None, None));
    assert_eq!(id.extra["web_api_like"], "S7-1500 V4.2+");
    assert_eq!(line.count("Api.Login"), 0);
}

#[tokio::test]
async fn what_an_old_cpu_does_not_tell_stays_empty() {
    for (family, version, like) in [
        (Family::S71500, 28, "S7-1500 V2.8+"),
        (Family::S71500, 29, "S7-1500 V2.9+"),
        (Family::S71500, 30, "S7-1500 V3.0+"),
        (Family::S71500, 31, "S7-1500 V3.1+"),
        // Not a version of this CPU, only the set of methods it resembles.
        (Family::G2, 10, "S7-1500 V3.1+"),
        (Family::S71200, 45, "S7-1500 V2.8+"),
    ] {
        let line = start(cpu(family, version)).await;
        let id = SiemensWebDriver.identify(&line.ep).await.unwrap();
        assert_eq!((id.model, id.order_code), (None, None));
        assert_eq!((id.serial, id.firmware, id.name), (None, None, None));
        assert_eq!(id.extra["web_api_like"], like);
        assert_eq!(line.called(), ["Api.Browse"], "{version}");
    }
}

#[tokio::test]
async fn the_plate_of_another_module_is_not_taken_for_that_of_the_cpu() {
    let line = start(cpu(Family::S71500, 42)).await;
    let elsewhere = r#"{"nodes":[{"hwid":32,"name":"s","type":"device","subtype":"central_device",
        "children":[{"hwid":49,"name":"DI 32","type":"module","subtype":"none"}]}]}"#;
    line.change(|s| {
        s.raw.insert("Modules.Browse".into(), elsewhere.into());
    });
    let id = SiemensWebDriver.identify(&line.ep).await.unwrap();
    assert_eq!((id.serial, id.firmware), (None, None));
    assert_eq!(id.model.as_deref(), Some("CPU 1516-3 PN/DP"));
    let plate = "Modules.ReadIdentificationMaintenance";
    assert_eq!(line.count(plate), 0);
}

#[tokio::test]
async fn a_plate_that_cannot_be_read_leaves_its_fields_empty() {
    for code in [1100, 1101, 1102, 1103] {
        let line = start(cpu(Family::S71500, 42)).await;
        line.change(|s| {
            let plate = "Modules.ReadIdentificationMaintenance";
            s.failing.insert(plate.into(), vec![code]);
        });
        let id = SiemensWebDriver.identify(&line.ep).await.unwrap();
        assert_eq!((id.serial, id.firmware), (None, None));
        assert_eq!(id.order_code.as_deref(), Some("6ES7 516-3AP03-0AB0"));
        assert_eq!(line.count("Modules.ReadIdentificationMaintenance"), 1);
    }
    let line = start(cpu(Family::S71500, 42)).await;
    line.change(|s| {
        let plate = "Modules.ReadIdentificationMaintenance";
        s.raw.insert(plate.into(), r#"{"data":{}}"#.into());
    });
    let id = SiemensWebDriver.identify(&line.ep).await.unwrap();
    assert_eq!((id.serial, id.firmware), (None, None));
    assert_eq!(id.model.as_deref(), Some("CPU 1516-3 PN/DP"));
}

#[tokio::test]
async fn only_the_edited_part_moves() {
    let line = start(cpu(Family::S71500, 42).failsafe()).await;
    let first = trace(&line).await;
    assert_eq!(first.confidence, Confidence::Exact);
    let names: Vec<_> = first.parts.keys().map(String::as_str).collect();
    let all = [
        "safety_changed",
        "safety_program",
        "standard_blocks",
        "text_lists",
    ];
    assert_eq!(names, all);

    line.change(|s| {
        s.mode = "stop".into();
        s.buffer.insert(0, "STOP".into());
    });
    assert_eq!(trace(&line).await, first);

    line.change(|s| s.edit_block("FB10", b"another"));
    let second = trace(&line).await;
    assert_eq!(moved(&first, &second), ["standard_blocks"]);

    line.change(|s| s.text_lists = b"new texts".to_vec());
    let third = trace(&line).await;
    assert_eq!(moved(&second, &third), ["text_lists"]);

    line.change(|s| s.edit_safety_block("F_MAIN", b"no emergency stop"));
    let fourth = trace(&line).await;
    assert_eq!(moved(&third, &fourth), ["safety_changed", "safety_program"]);

    // Undone, but somebody was there.
    line.change(|s| s.edit_safety_block("F_MAIN", b"emergency stop"));
    let fifth = trace(&line).await;
    assert_eq!(moved(&third, &fifth), ["safety_changed"]);
    line.assert_tidy();
}

#[tokio::test]
async fn a_safety_program_has_a_signature_before_the_blocks_have_one() {
    let line = start(cpu(Family::S71500, 31).failsafe()).await;
    let first = trace(&line).await;
    assert!(first.method.contains("standard blocks are not covered"));
    line.change(|s| s.edit_block("OB1", b"unseen"));
    assert_eq!(trace(&line).await, first);
    line.change(|s| s.safety_mode = false);
    let error = SiemensWebDriver.fingerprint(&line.ep).await.unwrap_err();
    assert!(matches!(error, DriverError::Unsupported(_)), "{error:?}");
}

#[tokio::test]
async fn a_safety_program_that_is_no_longer_covered_is_named() {
    let line = start(cpu(Family::S71500, 42).failsafe()).await;
    let covered = trace(&line).await.method;
    line.change(|s| s.safety_mode = false);
    let uncovered = trace(&line).await;
    assert!(uncovered.method.contains("safety program not covered"));
    assert_eq!(uncovered.parts.len(), 2);
    let standard = start(cpu(Family::S71500, 42)).await;
    let standard = trace(&standard).await.method;
    assert!(standard != uncovered.method && standard != covered);

    let signed = |signature: &str| {
        line.change(|s| {
            let answer = format!(
                r#"{{"type":"f_cpu","parameters":{{"last_f_program_modification":"2026-04-23T18:25:43Z",
                "collective_signature":{signature}}}}}"#
            );
            s.raw.insert("Failsafe.ReadParameters".into(), answer);
        });
    };
    signed("[197,114,188,22]");
    assert_eq!(
        trace(&line).await.parts["safety_program"],
        "[197,114,188,22]"
    );
    for nothing in ["\"\"", "null"] {
        signed(nothing);
        let error = SiemensWebDriver.fingerprint(&line.ep).await.unwrap_err();
        assert!(matches!(error, DriverError::Protocol(_)), "{error:?}");
    }
}

#[tokio::test]
async fn without_a_checksum_there_is_no_fingerprint() {
    for (family, version) in [
        (Family::S71500, 28),
        (Family::S71500, 31),
        (Family::S71500, 41),
        (Family::G2, 41),
        (Family::S71200, 45),
    ] {
        let line = start(cpu(family, version)).await;
        let error = SiemensWebDriver.fingerprint(&line.ep).await.unwrap_err();
        assert!(matches!(error, DriverError::Unsupported(_)), "{error:?}");
        line.assert_tidy();
    }
    let line = start(cpu(Family::S71500, 42)).await;
    let empty = r#"{"checksums":{"plc_program_standard_blocks":"","text_lists":""}}"#;
    line.change(|s| {
        s.raw.insert("Project.ReadInformation".into(), empty.into());
    });
    let error = SiemensWebDriver.fingerprint(&line.ep).await.unwrap_err();
    assert!(matches!(error, DriverError::Protocol(_)), "{error:?}");
}
