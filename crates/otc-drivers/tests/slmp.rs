mod common;
/// Frames byte by byte and the allow-list.
#[path = "slmp/wire.rs"]
mod wire;

use common::tcp;
use otc_core::*;
use otc_drivers::slmp::SlmpDriver;
use otc_sim::{
    Behavior,
    slmp::{File, MelsecCpu, Series},
};

#[tokio::test]
async fn identifies_every_family() {
    let (_sim, ep) = tcp(MelsecCpu::fx5u()).await;
    let id = SlmpDriver.identify(&ep).await.unwrap();
    assert_eq!(id.vendor.as_deref(), Some("Mitsubishi Electric"));
    assert_eq!(id.model.as_deref(), Some("FX5U-32MR/ES"));
    assert_eq!(id.order_code, id.model);
    assert_eq!((id.serial, id.firmware, id.name), (None, None, None));

    let (_sim, ep) = tcp(MelsecCpu::r04()).await;
    let id = SlmpDriver.identify(&ep).await.unwrap();
    assert_eq!(id.model.as_deref(), Some("R04CPU"));
    assert_eq!(id.order_code, None);
    assert_eq!(id.extra["model_code"], "4800");

    let (_sim, ep) = tcp(MelsecCpu::q_built_in()).await;
    let id = SlmpDriver.identify(&ep).await.unwrap();
    assert_eq!(id.model, None);
    assert_eq!(id.extra["series"], "MELSEC Q/L");
}

#[tokio::test]
async fn reports_the_mode_and_never_guesses() {
    for cpu in [
        MelsecCpu::q_built_in(),
        MelsecCpu::q_module(),
        MelsecCpu::r04(),
        MelsecCpu::fx5u(),
    ] {
        let (sim, ep) = tcp(cpu).await;
        for (mode, condition) in [
            (RunMode::Run, Condition::Ok),
            (RunMode::Stop, Condition::Warning),
            (RunMode::Pause, Condition::Warning),
        ] {
            sim.device.set_mode(mode);
            let h = SlmpDriver.health(&ep).await.unwrap();
            assert_eq!(
                (h.mode, h.condition),
                (mode, condition),
                "{}",
                sim.device.name
            );
        }
        let times: Vec<_> = SlmpDriver.health(&ep).await.unwrap().metrics;
        let times: Vec<_> = times.iter().map(|m| (m.id.as_str(), m.value)).collect();
        assert_eq!(
            times,
            [
                ("scan_time", 4.25),
                ("scan_time_min", 3.9),
                ("scan_time_max", 12.6)
            ]
        );
        sim.device.set_mode(RunMode::Run);
        {
            // Both contacts at once, or on iQ-R and FX5 a second source that disagrees.
            let mut s = sim.device.state.lock().unwrap();
            match sim.device.code {
                0x4800 => s.sd[203] = 2,
                0x4A21 => s.sm[8000] = false,
                _ => (s.sm[203], s.sm[204]) = (true, true),
            }
        }
        let h = SlmpDriver.health(&ep).await.unwrap();
        assert_eq!(
            (h.mode, h.condition),
            (RunMode::Unknown, Condition::Unknown)
        );
    }
}

/// SM203 and SM204 are both 0 in RUN, and so is a register that means something else.
#[tokio::test]
async fn zeros_alone_are_never_taken_for_run() {
    let families = [
        MelsecCpu::q_built_in,
        MelsecCpu::q_module,
        MelsecCpu::r04,
        MelsecCpu::fx5u,
    ];
    for new in families {
        let (sim, ep) = tcp(new()).await;
        {
            let mut s = sim.device.state.lock().unwrap();
            s.sm.fill(false);
            s.sd.fill(0);
        }
        let h = SlmpDriver.health(&ep).await.unwrap();
        assert_eq!(
            (h.mode, h.condition),
            (RunMode::Unknown, Condition::Unknown),
            "{}",
            sim.device.name
        );
    }
    // SD203 says STOP or a value no manual lists, the contacts say RUN.
    for new in &families[..3] {
        for state in [2, 3, 4, 0xF] {
            let (sim, ep) = tcp(new()).await;
            sim.device.state.lock().unwrap().sd[203] = state;
            let h = SlmpDriver.health(&ep).await.unwrap();
            assert_eq!(h.mode, RunMode::Unknown, "{} {state}", sim.device.name);
        }
    }
    // STEP-RUN is described for Q only.
    for (new, mode) in [(families[0], RunMode::Run), (families[2], RunMode::Unknown)] {
        let (sim, ep) = tcp(new()).await;
        sim.device.state.lock().unwrap().sd[203] = 1;
        assert_eq!(SlmpDriver.health(&ep).await.unwrap().mode, mode);
    }
    // An FX5 whose STOP contact is on while SM8000 says that it runs.
    let (sim, ep) = tcp(MelsecCpu::fx5u()).await;
    sim.device.set_mode(RunMode::Stop);
    sim.device.state.lock().unwrap().sm[8000] = true;
    let h = SlmpDriver.health(&ep).await.unwrap();
    assert_eq!(h.mode, RunMode::Unknown);
}

#[tokio::test]
async fn reports_errors_as_the_manual_of_the_family_writes_them() {
    let first = |h: &HealthReport| {
        let d = &h.diagnostics[0];
        (d.severity, d.code.clone(), d.text.tr.clone())
    };
    let (sim, ep) = tcp(MelsecCpu::q_module()).await;
    sim.device.raise(1600);
    let h = SlmpDriver.health(&ep).await.unwrap();
    assert_eq!(h.condition, Condition::Warning);
    assert_eq!(
        first(&h),
        (
            Severity::Warning,
            "1600".into(),
            "Son kaydedilen hata (29.12.26 07:15:30): pil".into()
        )
    );
    // Error 2200 stopped this CPU; SD203 names an error as the reason.
    sim.device.raise(2200);
    sim.device.set_mode(RunMode::Stop);
    sim.device.state.lock().unwrap().sd[203] = 0x42;
    let h = SlmpDriver.health(&ep).await.unwrap();
    assert_eq!((h.condition, h.mode), (Condition::Fault, RunMode::Stop));
    assert_eq!(h.diagnostics[1].text.tr, "Durdurma nedeni: hata");

    let (sim, ep) = tcp(MelsecCpu::fx5u()).await;
    sim.device.raise(0x1900);
    sim.device.raise(0x1090);
    sim.device.state.lock().unwrap().sm[52] = true;
    let h = SlmpDriver.health(&ep).await.unwrap();
    assert_eq!(
        first(&h).2,
        "Son kaydedilen hata (29.12.2026 07:15:30): pil"
    );
    let codes = |h: &HealthReport| -> Vec<String> {
        h.diagnostics.iter().map(|d| d.code.clone()).collect()
    };
    assert_eq!(codes(&h), ["1090H", "1900H", "SM52"]);

    // Somebody reset the errors. The register keeps the last one, which must not keep the
    // warning alive.
    {
        let mut s = sim.device.state.lock().unwrap();
        (s.sm[0], s.sm[1], s.sm[52]) = (false, false, false);
        s.sd[10..26].fill(0);
    }
    let h = SlmpDriver.health(&ep).await.unwrap();
    assert_eq!((h.condition, h.mode), (Condition::Ok, RunMode::Run));
    assert_eq!(codes(&h), ["SD0 = 1090H"]);
    assert_eq!(h.diagnostics[0].severity, Severity::Info);

    // A time that cannot be one is left out, and a battery that recovered is only a hint.
    let (sim, ep) = tcp(MelsecCpu::r04()).await;
    sim.device.raise(0x2450);
    {
        let mut s = sim.device.state.lock().unwrap();
        s.sd[2] = 13;
        s.sm[51] = true;
    }
    let h = SlmpDriver.health(&ep).await.unwrap();
    assert_eq!(first(&h).1, "2450H");
    assert!(first(&h).2.starts_with("Son kaydedilen hata: "));
    assert_eq!(h.diagnostics[1].severity, Severity::Info);
}

fn on(report: &IoReport) -> Vec<&str> {
    let lit = report.points.iter().filter(|p| p.value == Some(1.0));
    lit.map(|p| p.address.as_str()).collect()
}

#[tokio::test]
async fn reads_hexadecimal_terminals_across_words() {
    for cpu in [
        MelsecCpu::q_built_in(),
        MelsecCpu::q_module(),
        MelsecCpu::r04(),
    ] {
        let (sim, ep) = tcp(cpu).await;
        {
            let mut s = sim.device.state.lock().unwrap();
            for n in [0x0F, 0x1E, 0x20, 0x22] {
                s.x[n] = true;
            }
            s.y[0x100] = true;
        }
        let ranges = [IoRange::new("X1E", 4), IoRange::new("yFE", 3)];
        let report = SlmpDriver.read_io(&ep, &ranges).await.unwrap();
        assert_eq!(report.source, IoSource::ProcessImage);
        let names: Vec<_> = report.points.iter().map(|p| p.address.as_str()).collect();
        assert_eq!(names, ["X1E", "X1F", "X20", "X21", "YFE", "YFF", "Y100"]);
        assert_eq!(on(&report), ["X1E", "X20", "Y100"]);
        assert_eq!(report.points[0].direction, Direction::Input);
        assert_eq!(report.points[6].direction, Direction::Output);
        assert!(report.points.iter().all(|p| p.forced.is_none()));
        assert_eq!(
            *sim.device.reads.lock().unwrap(),
            [(0x9C, 0x10, 2), (0x9D, 0xF0, 2)]
        );
    }
}

#[tokio::test]
async fn reads_octal_terminals_of_the_fx5_from_number_zero() {
    let (sim, ep) = tcp(MelsecCpu::fx5u()).await;
    {
        let mut s = sim.device.state.lock().unwrap();
        for n in [0o7, 0o10, 0o17, 0o20, 0o1777] {
            s.x[n] = true;
        }
        s.y[0o12] = true;
    }
    let ranges = [
        IoRange::new("X6", 11),
        IoRange::new("Y10", 4),
        IoRange::new("X1770", 8),
    ];
    let report = SlmpDriver.read_io(&ep, &ranges).await.unwrap();
    let names: Vec<_> = report.points.iter().map(|p| p.address.as_str()).collect();
    assert_eq!(names[..5], ["X6", "X7", "X10", "X11", "X12"]);
    assert_eq!(names[8..12], ["X16", "X17", "X20", "Y10"]);
    assert_eq!(on(&report), ["X7", "X10", "X17", "X20", "Y12", "X1777"]);
    assert_eq!(
        *sim.device.reads.lock().unwrap(),
        [(0x9C, 0, 2), (0x9D, 0, 1), (0x9C, 0, 64)]
    );
}

#[tokio::test]
async fn wrong_missing_and_undecidable_addresses_are_told_apart() {
    let read = async |ep: &Endpoint, start: &str, count| {
        SlmpDriver.read_io(ep, &[IoRange::new(start, count)]).await
    };
    let (sim, ep) = tcp(MelsecCpu::q_module()).await;
    for wrong in ["M0", "D100", "motor"] {
        let e = read(&ep, wrong, 1).await.unwrap_err();
        assert_eq!(e.kind(), ErrorKind::Precondition, "{wrong}");
    }
    assert_eq!(sim.requests(), 0, "a wrong name must not reach the device");
    let e = read(&ep, "X2000", 1).await.unwrap_err();
    assert_eq!(e.kind(), ErrorKind::Unsupported);
    let all = read(&ep, "XF", 1024).await.unwrap();
    assert_eq!(all.points[1023].address, "X40E");

    let (_sim, ep) = tcp(MelsecCpu::fx5u()).await;
    let e = read(&ep, "X8", 1).await.unwrap_err();
    assert_eq!(e.kind(), ErrorKind::Precondition);

    let unknown = MelsecCpu::new(Series::IqR, "R99CPU", 0x4999);
    let (sim, ep) = tcp(unknown).await;
    let e = read(&ep, "X0", 1).await.unwrap_err();
    assert_eq!(e.kind(), ErrorKind::Unsupported);
    let h = SlmpDriver.health(&ep).await.unwrap();
    assert_eq!(
        (h.condition, h.mode),
        (Condition::Reachable, RunMode::Unknown)
    );
    assert!(sim.device.reads.lock().unwrap().is_empty());
}

#[tokio::test]
async fn fingerprint_moves_only_for_the_edited_file() {
    for (cpu, drive, edited) in [
        (MelsecCpu::q_module(), 0, r"0:\MAIN.QPG"),
        (MelsecCpu::r04(), 4, r"4:\$MELPRJ$\MAIN.PRG"),
    ] {
        {
            // More than one page, with gaps left by deleted files; one gap fills a page.
            let mut s = cpu.state.lock().unwrap();
            s.files.extend((0..80).map(|i| File {
                deleted: i % 5 == 0 || (10..50).contains(&i),
                ..File::new(drive, &format!("LOG{i:02}.CSV"), i)
            }));
        }
        let (sim, ep) = tcp(cpu).await;
        let before = SlmpDriver.fingerprint(&ep).await.unwrap();
        assert_eq!(before, SlmpDriver.fingerprint(&ep).await.unwrap());
        assert_eq!(before.confidence, Confidence::Hint);
        let files = sim.device.state.lock().unwrap().files.clone();
        let present = files.iter().filter(|f| !f.deleted).count();
        assert_eq!(before.parts.len(), present);

        sim.device
            .edit_file(edited.rsplit('\\').next().unwrap(), 9_000);
        let after = SlmpDriver.fingerprint(&ep).await.unwrap();
        assert_ne!(before.value, after.value);
        let changed: Vec<_> = after
            .parts
            .iter()
            .filter(|(k, v)| before.parts.get(*k) != Some(v))
            .collect();
        assert_eq!(changed.len(), 1);
        assert_eq!(changed[0].0, edited);
        assert_eq!(changed[0].1, "2026-12-29 07:15:30, 9000 bytes");
    }
}

#[tokio::test]
async fn what_a_port_cannot_give_is_unsupported() {
    for cpu in [MelsecCpu::q_built_in(), MelsecCpu::fx5u()] {
        let (sim, ep) = tcp(cpu).await;
        let e = SlmpDriver.fingerprint(&ep).await.unwrap_err();
        assert_eq!(e.kind(), ErrorKind::Unsupported);
        let e = SlmpDriver.capture(&ep, &Progress::silent()).await;
        assert_eq!(e.unwrap_err().kind(), ErrorKind::Unsupported);
        assert_eq!(*sim.device.seen.lock().unwrap(), [(0x0101, 0)]);
    }
}

#[tokio::test]
async fn protection_is_reported_and_not_worked_around() {
    let (sim, ep) = tcp(MelsecCpu::fx5u()).await;
    sim.device.state.lock().unwrap().locked = true;
    let io = [IoRange::new("X0", 8)];
    let errors = [
        SlmpDriver.identify(&ep).await.unwrap_err(),
        SlmpDriver.health(&ep).await.unwrap_err(),
        SlmpDriver.fingerprint(&ep).await.unwrap_err(),
        SlmpDriver.read_io(&ep, &io).await.unwrap_err(),
    ];
    assert!(errors.iter().all(|e| e.kind() == ErrorKind::Protected));
    // Each function asks once and stops at the refusal.
    assert_eq!(*sim.device.seen.lock().unwrap(), [(0x0101, 0); 4]);
}

#[tokio::test]
async fn bad_connections_fail_cleanly() {
    let (sim, ep) = tcp(MelsecCpu::fx5u()).await;
    sim.set_behavior(Behavior::Silent);
    assert_eq!(SlmpDriver.identify(&ep).await, Err(DriverError::Timeout));
    for behavior in [Behavior::Truncated, Behavior::Refusing] {
        sim.set_behavior(behavior);
        let kind = SlmpDriver.health(&ep).await.unwrap_err().kind();
        assert!(
            matches!(kind, ErrorKind::Protocol | ErrorKind::Unreachable),
            "{behavior:?}: {kind:?}"
        );
    }
    drop(sim);
    let kind = SlmpDriver.identify(&ep).await.unwrap_err().kind();
    assert!(matches!(kind, ErrorKind::Unreachable | ErrorKind::Timeout));
}

#[tokio::test]
async fn the_port_has_to_be_given() {
    let (sim, ep) = tcp(MelsecCpu::fx5u()).await;
    let mut none = ep.clone();
    none.port = None;
    let e = SlmpDriver.identify(&none).await.unwrap_err();
    assert_eq!(e.kind(), ErrorKind::Precondition);
    let named = none.with_option("port", sim.addr.port().to_string());
    assert!(SlmpDriver.identify(&named).await.is_ok());
    assert_eq!(SlmpDriver.info().default_port, 0);
    assert_eq!(SlmpDriver.info().options[0].key, "port");
}

#[tokio::test]
async fn all_functions_together_send_only_reading_commands() {
    for cpu in [
        MelsecCpu::q_built_in(),
        MelsecCpu::q_module(),
        MelsecCpu::r04(),
        MelsecCpu::fx5u(),
    ] {
        let (sim, ep) = tcp(cpu).await;
        SlmpDriver.identify(&ep).await.unwrap();
        SlmpDriver.health(&ep).await.unwrap();
        let io = [IoRange::new("X0", 16), IoRange::new("Y0", 16)];
        SlmpDriver.read_io(&ep, &io).await.unwrap();
        let _ = SlmpDriver.fingerprint(&ep).await;
        let _ = SlmpDriver.capture(&ep, &Progress::silent()).await;
        let allowed = [(0x0101, 0), (0x0401, 0), (0x1810, 0), (0x1810, 0x40)];
        let seen = sim.device.seen.lock().unwrap();
        assert!(seen.iter().all(|c| allowed.contains(c)), "{seen:04X?}");
        let reads = sim.device.reads.lock().unwrap();
        assert!(
            reads
                .iter()
                .all(|(d, ..)| [0x91, 0x9C, 0x9D, 0xA9].contains(d))
        );
    }
}
