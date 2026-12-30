mod common;

#[path = "fins/allow_list.rs"]
mod allow_list;
#[path = "fins/backup.rs"]
mod backup;
#[path = "fins/frames.rs"]
mod frames;
#[path = "fins/hostile.rs"]
mod hostile;
#[path = "fins/trouble.rs"]
mod trouble;

use common::{endpoint, tcp};
use otc_core::*;
use otc_drivers::fins::FinsDriver;
use otc_sim::{
    Behavior, Sim, Wire,
    fins::{FinsPlc, FinsSession},
};

async fn udp(plc: FinsPlc) -> (Sim<FinsPlc>, Endpoint) {
    let sim = Sim::udp(([127, 0, 0, 1], 0), plc).await.unwrap();
    let ep = endpoint(sim.addr.port());
    (sim, ep)
}

async fn over_tcp(plc: FinsPlc) -> (Sim<FinsPlc>, Endpoint) {
    let (sim, ep) = tcp(plc).await;
    (sim, ep.with_option("transport", "tcp"))
}

fn bytes(hex: &str) -> Vec<u8> {
    hex.as_bytes()
        .chunks(2)
        .map(|c| u8::from_str_radix(std::str::from_utf8(c).unwrap(), 16).unwrap())
        .collect()
}

#[tokio::test]
async fn a_rack_lists_its_units_and_names_are_cleaned_up() {
    let (_sim, ep) = udp(FinsPlc::cj2m()).await;
    let id = FinsDriver.identify(&ep).await.unwrap();
    assert_eq!(id.extra["unit_10"], "CJ2M-EIP21");
    assert!(!id.extra.contains_key("unit_00"), "the CPU is not a unit");

    let (_sim, ep) = udp(FinsPlc::cs1g()).await;
    let id = FinsDriver.identify(&ep).await.unwrap();
    assert_eq!(id.model.as_deref(), Some("CS1G-CPU44H"));
    assert_eq!(id.extra["reported_model"], "CS1G_CPU44H");

    let mut large = FinsPlc::cj2m();
    large.units = (0..60).map(|n| (n, format!("UNIT-{n}"))).collect();
    let (sim, ep) = udp(large).await;
    let id = FinsDriver.identify(&ep).await.unwrap();
    assert_eq!(id.extra["unit_3b"], "UNIT-59");
    assert_eq!(sim.requests(), 4, "one identity and three pages of units");
}

#[tokio::test]
async fn reports_every_mode() {
    let (sim, ep) = udp(FinsPlc::cj2m()).await;
    for (mode, fatal, expected, condition) in [
        (4, 0, RunMode::Run, Condition::Ok),
        (2, 0, RunMode::Monitor, Condition::Ok),
        (0, 0, RunMode::Program, Condition::Warning),
        (4, 0x0200, RunMode::Stop, Condition::Fault),
        (7, 0, RunMode::Unknown, Condition::Unknown),
    ] {
        {
            let mut s = sim.device.state.lock().unwrap();
            (s.mode, s.fatal) = (mode, fatal);
        }
        let h = FinsDriver.health(&ep).await.unwrap();
        assert_eq!((h.mode, h.condition), (expected, condition));
        let running = matches!(expected, RunMode::Run | RunMode::Monitor);
        assert_eq!(h.metrics.is_empty(), !running, "{expected:?}");
    }
    // On standby nothing is executed, whatever the mode says.
    sim.device.state.lock().unwrap().status = 0x84;
    sim.device.state.lock().unwrap().mode = 4;
    let h = FinsDriver.health(&ep).await.unwrap();
    assert_eq!((h.mode, h.condition), (RunMode::Stop, Condition::Warning));
    assert_eq!(h.diagnostics[0].code, "STANDBY");
    // PROGRAM mode and an executed program exclude each other: nobody may read "stopped".
    sim.device.state.lock().unwrap().status = 0x05;
    sim.device.state.lock().unwrap().mode = 0;
    let h = FinsDriver.health(&ep).await.unwrap();
    assert_eq!(
        (h.mode, h.condition),
        (RunMode::Unknown, Condition::Unknown)
    );
    // Cycle time cannot be read in PROGRAM mode, so it was only asked for while running.
    let seen = sim.device.seen.lock().unwrap();
    assert_eq!(seen.iter().filter(|(c, _)| *c == [6, 0x20]).count(), 2);
}

#[tokio::test]
async fn names_every_error_and_not_only_the_worst() {
    let (sim, ep) = udp(FinsPlc::cj2m()).await;
    let codes = |h: &HealthReport| -> Vec<String> {
        h.diagnostics.iter().map(|d| d.code.clone()).collect()
    };
    {
        let mut s = sim.device.state.lock().unwrap();
        (s.fatal, s.non_fatal, s.error_code) = (0x4000, 0x0090, 0x80C1);
    }
    let h = FinsDriver.health(&ep).await.unwrap();
    assert_eq!(h.condition, Condition::Fault);
    assert_eq!(codes(&h), ["80C1", "A402.07", "A402.04"]);

    {
        let mut s = sim.device.state.lock().unwrap();
        (s.fatal, s.non_fatal, s.error_code) = (0, 0x8000, 0x410C);
        s.message = "TANK LEVEL LOW".into();
    }
    let h = FinsDriver.health(&ep).await.unwrap();
    assert_eq!(h.condition, Condition::Warning);
    assert_eq!(
        h.diagnostics[0].text.en,
        "FAL raised by the program (FAL 12: TANK LEVEL LOW)"
    );

    {
        let mut s = sim.device.state.lock().unwrap();
        (s.fatal, s.non_fatal, s.error_code) = (0x0001, 0x0001, 0x00D1);
    }
    let h = FinsDriver.health(&ep).await.unwrap();
    // A bit without a description and a code without a bit are still shown.
    assert_eq!(codes(&h), ["A401.00", "A402.00", "00D1"]);
}

/// The CPU names the worst error only. A battery that is still low must not be over because
/// something worse has happened.
#[tokio::test]
async fn a_worse_error_does_not_end_the_others() {
    let (sim, ep) = udp(FinsPlc::cj2m()).await;
    let set = |fatal, non_fatal, code| {
        let mut s = sim.device.state.lock().unwrap();
        (s.fatal, s.non_fatal, s.error_code) = (fatal, non_fatal, code);
    };
    let read = async || {
        let h = FinsDriver.health(&ep).await.unwrap();
        let codes: Vec<_> = h.diagnostics.iter().map(|d| d.code.clone()).collect();
        (h, codes)
    };
    set(0, 0x0010, 0x00F7);
    assert_eq!(read().await.1, ["00F7"]);
    set(0x4000, 0x0010, 0x80C1);
    let (h, codes) = read().await;
    assert_eq!(codes, ["80C1", "A402.04"]);
    assert!(h.leaves_open("00F7") && !h.leaves_open("009A"));
    // The rack is back; the battery has its own code again.
    set(0, 0x0010, 0x00F7);
    let (h, codes) = read().await;
    assert_eq!(codes, ["00F7"]);
    assert!(h.leaves_open("A402.04") && !h.leaves_open("80C1"));
    // Two alarms of the program share one bit.
    set(0, 0x8000, 0x4102);
    assert!(read().await.0.leaves_open("4101"));
    // An option board has no bit of its own.
    set(0x4000, 0x0001, 0x80C1);
    assert!(read().await.0.leaves_open("00D1"));
    set(0, 0, 0);
    let (h, codes) = read().await;
    assert!(codes.is_empty() && h.unjudged.is_empty());
}

#[tokio::test]
async fn both_classes_of_an_nj_have_a_code_of_their_own() {
    let (sim, ep) = udp(FinsPlc::nj501()).await;
    {
        let mut s = sim.device.state.lock().unwrap();
        (s.fatal, s.non_fatal) = (1, 1);
    }
    let h = FinsDriver.health(&ep).await.unwrap();
    let codes: Vec<_> = h.diagnostics.iter().map(|d| d.code.as_str()).collect();
    assert_eq!(codes, ["0001.major", "0001.minor"]);
}

#[tokio::test]
async fn an_nj_is_watched_but_never_asked_for_more() {
    let (sim, ep) = udp(FinsPlc::nj501()).await;
    {
        let mut s = sim.device.state.lock().unwrap();
        (s.fatal, s.non_fatal) = (0, 1);
    }
    let id = FinsDriver.identify(&ep).await.unwrap();
    assert_eq!(id.model.as_deref(), Some("NJ501-1300"));
    let h = FinsDriver.health(&ep).await.unwrap();
    assert_eq!(h.diagnostics[0].text.en, "Partial or minor fault");
    assert_eq!(h.metrics[0].label.en, "Primary task time, average");
    sim.device.seen.lock().unwrap().clear();

    let refused = |e| matches!(e, DriverError::Unsupported(_));
    assert!(refused(FinsDriver.fingerprint(&ep).await.unwrap_err()));
    assert!(refused(
        FinsDriver
            .capture(&ep, &Progress::silent())
            .await
            .unwrap_err()
    ));
    let ranges = [IoRange::new("CIO0.00", 8)];
    assert!(refused(FinsDriver.read_io(&ep, &ranges).await.unwrap_err()));
    let seen = sim.device.seen.lock().unwrap();
    assert!(seen.iter().all(|(c, _)| *c == [5, 1]), "{seen:?}");
}

#[tokio::test]
async fn a_cp2e_and_unknown_models_are_only_watched() {
    for model in ["CP2E-N20DR-D", "NX102-1200", "SOMETHING"] {
        let mut plc = FinsPlc::cp1l();
        plc.model = model.into();
        let (sim, ep) = udp(plc).await;
        assert!(FinsDriver.health(&ep).await.is_ok());
        for r in [
            FinsDriver.fingerprint(&ep).await.map(drop),
            FinsDriver.capture(&ep, &Progress::silent()).await.map(drop),
            FinsDriver
                .read_io(&ep, &[IoRange::new("CIO0.00", 1)])
                .await
                .map(drop),
        ] {
            assert!(matches!(r, Err(DriverError::Unsupported(_))), "{model}");
        }
        let seen = sim.device.seen.lock().unwrap();
        let watching = [[5, 1], [6, 1], [6, 0x20]];
        assert!(seen.iter().all(|(c, _)| watching.contains(c)), "{model}");
        let cycle_asked = seen.iter().any(|(c, _)| *c == [6, 0x20]);
        assert_eq!(cycle_asked, model.starts_with("CP2E"));
    }
}

#[tokio::test]
async fn reads_terminals_across_channels_with_their_forced_state() {
    let (sim, ep) = udp(FinsPlc::cp1l()).await;
    let d = &sim.device;
    d.set_input(0, 0, true, false);
    d.set_input(0, 11, true, true);
    d.set_input(1, 0, true, false);
    d.set_input(1, 1, false, true);
    d.set_input(100, 7, true, false);
    let ranges = [
        IoRange::new("CIO0.00", 12),
        IoRange::new("0.10", 8),
        IoRange::new("CIO100.07", 1),
    ];
    let report = FinsDriver.read_io(&ep, &ranges).await.unwrap();
    assert_eq!(report.source, IoSource::ProcessImage);
    let names: Vec<_> = report.points[12..20]
        .iter()
        .map(|p| p.address.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "CIO0.10", "CIO0.11", "CIO0.12", "CIO0.13", "CIO0.14", "CIO0.15", "CIO1.00", "CIO1.01"
        ]
    );
    let pick = |on: fn(&IoPoint) -> bool| -> Vec<&str> {
        let points = report.points.iter().filter(|p| on(p));
        points.map(|p| p.address.as_str()).collect()
    };
    assert_eq!(
        pick(|p| p.value == Some(1.0)),
        ["CIO0.00", "CIO0.11", "CIO0.11", "CIO1.00", "CIO100.07"]
    );
    assert_eq!(
        pick(|p| p.forced == Some(true)),
        ["CIO0.11", "CIO0.11", "CIO1.01"]
    );
    assert!(report.points.iter().all(|p| p.forced.is_some()));
    assert_eq!(report.points[0].direction, Direction::Input);
    assert_eq!(report.points[20].direction, Direction::Output);

    let seen = d.seen.lock().unwrap();
    assert_eq!(seen[1], ([1, 1], vec![0xF0, 0, 0, 0, 0, 1]));
    assert_eq!(seen[2], ([1, 1], vec![0xF0, 0, 0, 0, 0, 2]));
    assert_eq!(seen[3], ([1, 1], vec![0xF0, 0, 100, 0, 0, 1]));
}

#[tokio::test]
async fn a_long_range_is_read_in_parts_and_a_rack_names_no_direction() {
    let (sim, ep) = udp(FinsPlc::cj2m()).await;
    // Every word differs, so a block that starts one word off does not go unnoticed.
    let pattern = |word: usize| (word as u16).wrapping_mul(0x2F1D);
    {
        let s = &mut *sim.device.state.lock().unwrap();
        for word in 0..1000 {
            (s.cio[word], s.forced[word]) = (pattern(word), !pattern(word));
        }
    }
    let report = FinsDriver
        .read_io(&ep, &[IoRange::new("CIO300.08", 1024)])
        .await
        .unwrap();
    assert_eq!(report.points.len(), 1024);
    assert_eq!(report.points[1023].address, "CIO364.07");
    for (n, p) in report.points.iter().enumerate() {
        let (word, bit) = ((300 * 16 + 8 + n) / 16, (8 + n) % 16);
        let on = pattern(word) >> bit & 1 == 1;
        assert_eq!(p.address, format!("CIO{word}.{bit:02}"));
        assert_eq!((p.value, p.forced), (Some(f64::from(on)), Some(!on)));
    }
    assert!(
        report
            .points
            .iter()
            .all(|p| p.direction == Direction::Other)
    );
    assert_eq!(sim.requests(), 3);
}

#[tokio::test]
async fn addresses_without_terminals_are_refused() {
    let (sim, ep) = udp(FinsPlc::cp1l()).await;
    for (start, count) in [
        ("D0.00", 1),
        ("CIO0.1", 1),
        ("CIO1000.00", 1),
        ("CIO0.00", 0),
    ] {
        let e = FinsDriver.read_io(&ep, &[IoRange::new(start, count)]).await;
        assert!(matches!(e, Err(DriverError::Precondition(_))), "{start}");
    }
    assert_eq!(sim.requests(), 0);
    let e = FinsDriver
        .read_io(&ep, &[IoRange::new("CIO199.15", 2)])
        .await;
    assert!(matches!(e, Err(DriverError::Unsupported(_))), "{e:?}");
}
