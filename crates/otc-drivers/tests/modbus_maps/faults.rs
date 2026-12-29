//! Findings of each family, and maps that belong to another device.

use Severity::{Fault, Info, Warning};

use super::*;

#[tokio::test]
async fn an_m2x1_tells_why_it_stands_still() {
    let (sim, ep) = tcp(MapDevice::m241()).await;
    let m2x1 = driver("schneider-m2x1");
    let h = m2x1.health(&ep).await.unwrap();
    assert!(h.diagnostics.is_empty(), "{:?}", h.diagnostics);
    assert_eq!(metrics(&h), [("battery", 100.0, "%")]);
    assert_eq!(sim.requests(), 4);

    // HALT after a division by zero, the program in the flash is an older one.
    sim.device.set(60_012, &[4, 2, 3, 0x0102]);
    let h = m2x1.health(&ep).await.unwrap();
    assert_eq!((h.mode, h.condition), (RunMode::Stop, Condition::Fault));
    assert_eq!(
        codes(&h),
        [
            (Fault, "%MW60012 = 4"),
            (Fault, "%MW60015 = 0102"),
            (Info, "%MW60014 = 0003"),
            (Warning, "%MW60013 = 2"),
        ]
    );
    let error = &h.diagnostics[1].text;
    assert_eq!(error.en, "Last application error: integer division by zero");

    // While the program runs, the same code is history, and so is the last stop.
    sim.device.set(60_012, &[2, 0xFFFF, 3, 0x0102]);
    let h = m2x1.health(&ep).await.unwrap();
    assert_eq!((h.mode, h.condition), (RunMode::Run, Condition::Ok));
    assert_eq!(codes(&h), [(Info, "%MW60015 = 0102")]);

    // TM3 error, short circuit at an output, empty battery.
    sim.device.set(60_015, &[0, 0xFFFD, 0xFFFF, 0xFFFF, 0xFFFF]);
    sim.device.set(60_020, &[0xFFFB]);
    sim.device.set(60_024, &[3, 2, 0]);
    let h = m2x1.health(&ep).await.unwrap();
    assert_eq!(h.condition, Condition::Warning);
    assert_eq!(
        codes(&h),
        [
            (Warning, "i_lwSystemFault_1 bit 1"),
            (Warning, "%MW60024 = 3"),
            (Info, "%MW60020 = FFFB FFFF FFFF FFFF"),
            (Warning, "%MW60025 = 2"),
            (Warning, "%MW60026 = 0"),
        ]
    );
    assert_eq!(h.diagnostics[0].text.en, "TM3 error");
}

#[tokio::test]
async fn the_three_families_are_told_apart() {
    let m2x1 = driver("schneider-m2x1");
    // Bit 9 is the TM4 bus of an M241 and M251, and something else on an M262.
    for (plc, text, battery) in [
        (MapDevice::m241(), "TM4 error", true),
        (MapDevice::m251(), "TM4 error", true),
        (MapDevice::m262(), "Communication bus error", false),
    ] {
        plc.set(60_016, &[0xFDFF]);
        plc.set(60_025, &[4, 0]);
        let (_sim, ep) = tcp(plc).await;
        let h = m2x1.health(&ep).await.unwrap();
        assert_eq!(h.diagnostics[0].text.en, text);
        assert_eq!(h.diagnostics[1].code, "%MW60025 = 4");
        assert_eq!(h.diagnostics.len(), 2 + usize::from(battery));
        assert_eq!(h.metrics.len(), usize::from(battery));
    }
    // Without a proven order, nobody can say which bit it is.
    let plc = MapDevice::m262();
    plc.set(60_016, &[0xFFFD]);
    plc.memory().naming = Naming::Unknown;
    let (_sim, ep) = tcp(plc).await;
    let h = m2x1.health(&ep).await.unwrap();
    assert_eq!(codes(&h), [(Warning, "%MW60016 = FFFD FFFF FFFF FFFF")]);
}

/// Value 2 is RUN on an M241 and STOP on an M221. Neither may be shown while the
/// controller could be the other one.
#[tokio::test]
async fn mode_2_needs_a_controller_that_is_known() {
    // An M221 whose registers look like those of an M241.
    let twin = || {
        let plc = MapDevice::m241();
        plc.set(60_001, &[0x0600]);
        plc
    };
    let told = |product: &str| Naming::Objects(vec![(1, product.into())], 3);
    for (plc, id, naming, mode) in [
        (twin(), "schneider-m2x1", Naming::Unknown, RunMode::Unknown),
        (twin(), "schneider-m2x1", Naming::Ignored, RunMode::Unknown),
        (twin(), "schneider-m2x1", told("TM241CE24T"), RunMode::Run),
        (twin(), "schneider-m221", Naming::Ignored, RunMode::Unknown),
        // An M241 always knows the function, so this one is an M221.
        (twin(), "schneider-m221", Naming::Unknown, RunMode::Stop),
        (twin(), "schneider-m221", told("TM221CE16R"), RunMode::Stop),
        // The product number of an M262 is published.
        (
            MapDevice::m262(),
            "schneider-m2x1",
            Naming::Unknown,
            RunMode::Run,
        ),
    ] {
        let what = format!("{id} {naming:?}");
        plc.memory().naming = naming;
        let (sim, ep) = tcp(plc).await;
        let h = driver(id).health(&ep).await.unwrap();
        assert_eq!(h.mode, mode, "{what}");
        let explained = (h.diagnostics.iter()).any(|d| d.text.en.contains("the mode is not shown"));
        assert_eq!(explained, mode == RunMode::Unknown, "{what}");
        // The other values mean the same on both or exist on one of them only.
        sim.device.set(60_012, &[4]);
        let h = driver(id).health(&ep).await.unwrap();
        assert_eq!((h.mode, h.condition), (RunMode::Stop, Condition::Fault));
    }
}

#[tokio::test]
async fn a_dvp_names_its_errors() {
    let (sim, ep) = tcp(MapDevice::dvp()).await;
    let dvp = driver("delta-dvp");
    for m in [1004, 1009, 1066, 1067, 1075] {
        sim.device.set_coil(0x0800 + m, true);
    }
    sim.device.set(0x13EC, &[0x0C01]);
    sim.device.set(0x142B, &[0x0E19, 312]);
    let h = dvp.health(&ep).await.unwrap();
    assert_eq!((h.mode, h.condition), (RunMode::Run, Condition::Fault));
    assert_eq!(
        codes(&h),
        [
            (Warning, "M1009"),
            (Fault, "M1004, D1004 = 0C01"),
            (Fault, "M1066"),
            (Warning, "D1067 = 0E19, D1068 = 312"),
            (Fault, "M1075"),
        ]
    );
    let text = &h.diagnostics[3].text;
    assert_eq!(text.en, "Error while the program runs: division by zero");
    assert_eq!(text.tr, "Program çalışırken hata: sıfıra bölme");

    // The next start clears M1067 and D1067, but not M1068 and D1068.
    let (sim, ep) = tcp(MapDevice::dvp()).await;
    sim.device.set_coil(0x0C2C, true);
    sim.device.set(0x142B, &[0, 312]);
    let h = dvp.health(&ep).await.unwrap();
    assert_eq!(codes(&h), [(Warning, "M1068, D1068 = 312")]);
    assert!(h.diagnostics[0].text.en.contains("earlier"));

    // M1069 may stand for a password, but only one open project says so.
    let (sim, ep) = tcp(MapDevice::dvp()).await;
    sim.device.set_coil(0x0C2D, true);
    let h = dvp.health(&ep).await.unwrap();
    assert!(h.diagnostics.is_empty());
}

#[tokio::test]
async fn a_panel_warns_about_its_space_and_tells_that_uploads_are_off() {
    let (sim, ep) = tcp(MapDevice::weintek()).await;
    sim.device.set_coil(9033, true);
    sim.device.set_coil(9036, true);
    sim.device.set_long(9074, 512);
    let h = driver("weintek").health(&ep).await.unwrap();
    assert_eq!(h.condition, Condition::Warning);
    assert_eq!(codes(&h), [(Warning, "LB-9036"), (Info, "LB-9033")]);
    assert_eq!(metrics(&h)[2], ("sd_free", 512.0, "KB"));
}

#[tokio::test]
async fn an_fbs_tells_its_stop_cause_and_its_id() {
    let (sim, ep) = tcp(MapDevice::fbs()).await;
    let fbs = driver("fatek-fbs");
    sim.device.set(4139, &[1 << 6 | 1 << 2]);
    sim.device.set(4049, &[2]);
    let h = fbs.health(&ep).await.unwrap();
    assert_eq!((h.mode, h.condition), (RunMode::Stop, Condition::Fault));
    assert_eq!(
        codes(&h),
        [
            (Fault, "R4139 bit 2"),
            (Info, "R4139 bit 6"),
            (Fault, "R4049 = 2"),
        ]
    );
    sim.device.set(4049, &[77]);
    let h = fbs.health(&ep).await.unwrap();
    assert!(h.diagnostics[2].text.en.contains("no document lists"));
    // With an emergency stop the RUN bit stays on, although nothing runs.
    sim.device.set(4139, &[1 << 7 | 1]);
    let h = fbs.health(&ep).await.unwrap();
    assert_eq!((h.mode, h.condition), (RunMode::Unknown, Condition::Fault));
    assert_eq!(codes(&h), [(Fault, "R4139 bit 7")]);
    assert!(h.metrics.is_empty(), "scan times of a program at rest");
}

/// Each driver on each device it was not made for.
#[tokio::test]
async fn a_map_on_a_foreign_device_is_noticed_and_shows_no_values() {
    for (device, own) in PLANT {
        for profile in ALL.into_iter().filter(|p| p.id != own) {
            let (sim, ep) = tcp(device()).await;
            let ep = ep.with_option("unit", sim.device.unit.to_string());
            let d = MapDriver(profile);
            let what = format!("{} on a device for {own}", profile.id);
            let h = d.health(&ep).await.unwrap();
            assert_eq!(h.mode, RunMode::Unknown, "{what}");
            assert_eq!(h.condition, Condition::Reachable, "{what}");
            assert!(h.metrics.is_empty(), "{what}");
            assert_eq!(h.diagnostics.len(), 1, "{what}");
            let map = h.diagnostics[0].text.en.contains("address map");
            assert!(map, "{what}");
            let mut errors = vec![
                d.identify(&ep).await.unwrap_err(),
                d.fingerprint(&ep).await.unwrap_err(),
            ];
            if !profile.terminals.is_empty() {
                let r = d.read_io(&ep, &[IoRange::new("Y0", 1)]).await;
                errors.push(r.unwrap_err());
            }
            for e in errors {
                assert_eq!(e.kind(), ErrorKind::Unsupported, "{what}: {e:?}");
            }
        }
    }
}

#[tokio::test]
async fn the_check_values_of_the_note_are_used() {
    for (plc, id, first, wrong, shown) in [
        (
            MapDevice::m241(),
            "schneider-m2x1",
            60_000,
            vec![0x1234],
            "FC03 60000: 1234",
        ),
        // EH3 and SV2, whose addresses nobody has proven.
        (
            MapDevice::dvp(),
            "delta-dvp",
            0x13EA,
            vec![30_000],
            "D1002 = 30000",
        ),
        // The size does not fit the size in KB, or is not known.
        (
            MapDevice::weintek(),
            "weintek",
            9118,
            vec![5],
            "LW-9116 = 3456789, LW-9118 = 5",
        ),
        (
            MapDevice::weintek(),
            "weintek",
            9116,
            vec![0; 4],
            "LW-9116 = 0, LW-9118 = 0",
        ),
        (
            MapDevice::fbs(),
            "fatek-fbs",
            3968,
            vec![0xA55A],
            "R3968 = A55A",
        ),
        (
            MapDevice::fbs(),
            "fatek-fbs",
            4167,
            vec![0x0901],
            "R4167 = 0901",
        ),
        // A meter with small numbers everywhere would pass for an FBs-24MA in RUN.
        (
            MapDevice::fbs(),
            "fatek-fbs",
            4055,
            vec![0x5500],
            "R4055 = 5500",
        ),
    ] {
        plc.set(first, &wrong);
        let (_sim, ep) = tcp(plc).await;
        let h = driver(id).health(&ep).await.unwrap();
        assert_eq!(codes(&h), [(Info, shown)]);
        assert_eq!(h.condition, Condition::Reachable);
        let e = driver(id).identify(&ep).await.unwrap_err();
        assert!(e.to_string().contains(shown), "{e}");
    }
    // The smallest FBs has the model code 0.
    let plc = MapDevice::fbs();
    plc.set(4167, &[0]);
    let (_sim, ep) = tcp(plc).await;
    let id = driver("fatek-fbs").identify(&ep).await.unwrap();
    assert_eq!(id.model.as_deref(), Some("FBs-10MA"));
}
