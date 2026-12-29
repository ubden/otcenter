//! Change detection and reading the program.

use super::*;

#[tokio::test]
async fn fingerprint_moves_only_for_the_edited_part() {
    let (sim, ep) = udp(FinsPlc::cs1g()).await;
    let before = FinsDriver.fingerprint(&ep).await.unwrap();
    assert_eq!(before, FinsDriver.fingerprint(&ep).await.unwrap());
    assert_eq!(before.value, "0530291426120002|1500010926120002");
    assert_eq!(before.confidence, Confidence::Hint);

    sim.device.edit_program(8, &[1, 2, 3]);
    let program = FinsDriver.fingerprint(&ep).await.unwrap();
    assert_ne!(program.parts["program"], before.parts["program"]);
    assert_eq!(program.parts["parameters"], before.parts["parameters"]);

    sim.device.edit_parameter(0x8010, 0, 7);
    let parameters = FinsDriver.fingerprint(&ep).await.unwrap();
    assert_eq!(parameters.parts["program"], program.parts["program"]);
    assert_ne!(parameters.parts["parameters"], program.parts["parameters"]);
}

#[tokio::test]
async fn words_that_are_no_dates_give_no_fingerprint() {
    let (sim, ep) = udp(FinsPlc::cp1l()).await;
    for changes in [[0; 10], [0x1234, 0x9999, 0, 0, 0, 0, 0, 0, 0, 0]] {
        sim.device.state.lock().unwrap().changes = changes;
        let e = FinsDriver.fingerprint(&ep).await;
        assert!(matches!(e, Err(DriverError::Unsupported(_))), "{e:?}");
    }
    let mut old = FinsPlc::cs1g();
    old.model = "CS1G-CPU44-V1".into();
    let (sim, ep) = udp(old).await;
    assert!(FinsDriver.fingerprint(&ep).await.is_err());
    assert_eq!(sim.requests(), 1, "this model is known to have no dates");
}

#[tokio::test]
async fn backs_up_program_and_settings_byte_for_byte() {
    for (sim, ep) in [udp(FinsPlc::cp1l()).await, over_tcp(FinsPlc::cs1g()).await] {
        let capture = FinsDriver.capture(&ep, &Progress::silent()).await.unwrap();
        let state = sim.device.state.lock().unwrap();
        assert!(state.program.len() > 2 * 992, "several blocks");
        let files: Vec<_> = capture.artifacts.iter().map(|a| a.path.as_str()).collect();
        assert_eq!(
            files,
            [
                "program.bin",
                "plc-setup.bin",
                "io-table.bin",
                "routing.bin",
                "cpu-bus-setup.bin"
            ]
        );
        assert_eq!(capture.artifacts[0].bytes, state.program);
        for (i, area) in [0x8010, 0x8012, 0x8013, 0x8002].iter().enumerate() {
            let words: Vec<u8> = state.parameters[area]
                .iter()
                .flat_map(|w| w.to_be_bytes())
                .collect();
            assert_eq!(capture.artifacts[i + 1].bytes, words, "{area:X}");
        }
        assert!(!capture.restorable);
        assert_eq!(capture.missing.len(), 3);
    }
}

#[tokio::test]
async fn a_backup_tells_what_the_cpu_did_not_give() {
    let (sim, ep) = udp(FinsPlc::cs1g()).await;
    {
        let mut s = sim.device.state.lock().unwrap();
        s.parameters.remove(&0x8013);
        s.parameters.insert(0x8012, vec![0; 640]);
        s.changes[9] = 0b0010;
    }
    let capture = FinsDriver.capture(&ep, &Progress::silent()).await.unwrap();
    let files: Vec<_> = capture.artifacts.iter().map(|a| a.path.as_str()).collect();
    assert_eq!(files, ["program.bin", "plc-setup.bin", "cpu-bus-setup.bin"]);
    let missing: String = capture.missing.iter().map(|t| t.en.as_str()).collect();
    for part in ["Registered I/O table", "Routing tables", "Some tasks"] {
        assert!(missing.contains(part), "{part}");
    }
}

#[tokio::test]
async fn an_edit_during_the_backup_is_noticed() {
    let (sim, ep) = udp(FinsPlc::cj2m()).await;
    let device = sim.device.clone();
    let progress = Progress::new(move |_, _, what| {
        if what == "routing.bin" {
            device.edit_program(0, &[9]);
        }
    });
    let e = FinsDriver.capture(&ep, &progress).await.unwrap_err();
    assert!(matches!(e, DriverError::Precondition(_)), "{e:?}");
}

#[tokio::test]
async fn protection_is_reported_and_not_worked_around() {
    // Documented lock bits are enough to not even ask for the program.
    for lock in [0b0001, 0b1000] {
        let (sim, ep) = udp(FinsPlc::cs1g()).await;
        sim.device.state.lock().unwrap().changes[9] = lock;
        let e = FinsDriver.capture(&ep, &Progress::silent()).await;
        assert!(matches!(e, Err(DriverError::Protected(_))), "{e:?}");
        assert_eq!(sim.requests(), 3, "identity, units and dates");
        assert!(FinsDriver.identify(&ep).await.is_ok());
    }
    // Elsewhere the CPU decides, and its first refusal is the end.
    for code in [[0x20, 0x02], [0x26, 0x04]] {
        let (sim, ep) = udp(FinsPlc::cp1l()).await;
        let refusal = ([3, 6], code.to_vec());
        sim.device.state.lock().unwrap().refusals.push(refusal);
        let e = FinsDriver.capture(&ep, &Progress::silent()).await;
        assert!(matches!(e, Err(DriverError::Protected(_))), "{e:?}");
        assert_eq!(sim.requests(), 3, "identity, dates and one refused block");
    }
}
