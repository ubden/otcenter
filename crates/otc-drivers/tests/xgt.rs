/// Only permitted requests leave.
#[path = "xgt/allow_list.rs"]
mod allow_list;
mod common;
/// The documented frames and answers that do not fit.
#[path = "xgt/frames.rs"]
mod frames;
/// Refusals, silence, and data that nobody confirmed.
#[path = "xgt/trouble.rs"]
mod trouble;

use std::time::Duration;

use common::{endpoint, tcp};
use otc_core::*;
use otc_drivers::xgt::{CpuInfo, Flags, Status, XgtClient, XgtDriver};
use otc_sim::{Behavior, xgt::XgtPlc};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    task::JoinHandle,
};

fn xgt(ep: Endpoint, family: &str) -> Endpoint {
    ep.with_option("family", family)
}

fn hex(s: &str) -> Vec<u8> {
    s.split_whitespace()
        .map(|b| u8::from_str_radix(b, 16).unwrap())
        .collect()
}

/// A peer that expects exact requests, gives fixed answers and wants silence afterwards.
async fn scripted(exchanges: &[(&str, &str)]) -> (JoinHandle<()>, Endpoint) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ep = endpoint(listener.local_addr().unwrap().port());
    let exchanges: Vec<_> = exchanges.iter().map(|(q, a)| (hex(q), hex(a))).collect();
    let peer = tokio::spawn(async move {
        let mut stream = listener.accept().await.unwrap().0;
        for (request, answer) in exchanges {
            let mut got = vec![0; request.len()];
            stream.read_exact(&mut got).await.unwrap();
            assert_eq!(got, request);
            stream.write_all(&answer).await.unwrap();
        }
        assert_eq!(stream.read(&mut [0; 64]).await.unwrap_or(0), 0);
    });
    (peer, ep)
}

fn codes(report: &HealthReport) -> Vec<&str> {
    let list = report.diagnostics.iter();
    list.map(|d| d.code.as_str()).collect()
}

#[tokio::test]
async fn identifies_every_family() {
    for (plc, family, model, firmware) in [
        (XgtPlc::xgk_cpuh(), "XGK", "XGK-CPUH", Some("3.50")),
        (XgtPlc::xgi_cpuu(), "xgi", "XGI", Some("3.50")),
        (XgtPlc::xgr_cpuh(), "xgr", "XGR", Some("3.50")),
        (XgtPlc::xbc(), "xgb", "XGB (XBC/XBM)", None),
        (XgtPlc::xec(), " xec ", "XGB (XEC)", None),
    ] {
        let cpu_type = format!("{:04X}", plc.cpu_type);
        let (_sim, ep) = tcp(plc).await;
        let id = XgtDriver.identify(&xgt(ep, family)).await.unwrap();
        assert_eq!(id.vendor.as_deref(), Some("LS ELECTRIC"));
        assert_eq!(id.model.as_deref(), Some(model));
        assert_eq!(id.firmware.as_deref(), firmware);
        assert_eq!((id.order_code, id.serial, id.name), (None, None, None));
        assert_eq!(id.extra["cpu_type"], cpu_type);
    }
}

#[tokio::test]
async fn identity_tells_how_sure_it_is() {
    // The code comes from one untested program.
    let mut plc = XgtPlc::xgk_cpuh();
    (plc.cpu_type, plc.version) = (0xA007, 0x04A1);
    let (_sim, ep) = tcp(plc).await;
    let id = XgtDriver.identify(&xgt(ep, "xgk")).await.unwrap();
    assert_eq!(id.model.as_deref(), Some("XGK"));
    assert_eq!(id.extra["probable_model"], "XGK-CPUSN");
    assert_eq!(id.firmware, None);
    assert_eq!(id.extra["version_code"], "04A1");

    // One bit tells the standby CPU; without it the PLC may have a single CPU.
    for (standby, role) in [(true, "standby"), (false, "master or single")] {
        let mut plc = XgtPlc::xgr_cpuh();
        plc.standby = standby;
        let (_sim, ep) = tcp(plc).await;
        let id = XgtDriver.identify(&xgt(ep, "xgr")).await.unwrap();
        assert_eq!(id.extra["role"], role);
    }

    // An XGI that is taken for an XGK gets no model at all.
    let (_sim, ep) = tcp(XgtPlc::xgi_cpuu()).await;
    let id = XgtDriver.identify(&xgt(ep, "xgk")).await.unwrap();
    assert_eq!(id.model, None);
    assert_eq!(id.extra["cpu_info"], "A4");
    assert_eq!(id.extra.len(), 1);
}

#[tokio::test]
async fn the_family_must_be_chosen() {
    let (sim, ep) = tcp(XgtPlc::xgk_cpuh()).await;
    // GLOFA speaks a similar protocol with other meanings and is not supported yet.
    for ep in [ep.clone(), xgt(ep.clone(), ""), xgt(ep, "glofa")] {
        let ranges = [IoRange::new("P0000", 1)];
        for e in [
            XgtDriver.identify(&ep).await.unwrap_err(),
            XgtDriver.health(&ep).await.unwrap_err(),
            XgtDriver.fingerprint(&ep).await.unwrap_err(),
            XgtDriver.read_io(&ep, &ranges).await.unwrap_err(),
        ] {
            assert_eq!(e.kind(), ErrorKind::Precondition, "{e}");
        }
    }
    assert_eq!(sim.requests(), 0);
}

#[tokio::test]
async fn reports_the_mode_and_never_guesses() {
    for (plc, family) in [
        (XgtPlc::xgk_cpuh(), "xgk"),
        (XgtPlc::xgi_cpuu(), "xgi"),
        (XgtPlc::xgr_cpuh(), "xgr"),
        (XgtPlc::xbc(), "xgb"),
        (XgtPlc::xec(), "xec"),
    ] {
        let (sim, ep) = tcp(plc).await;
        let ep = xgt(ep, family);
        for mode in [RunMode::Run, RunMode::Stop, RunMode::Program] {
            sim.device.set_mode(mode);
            let h = XgtDriver.health(&ep).await.unwrap();
            assert_eq!(h.mode, mode, "{family}");
            assert_eq!(codes(&h), [""; 0], "{family}");
        }
        // ERROR, no mode at all, and two that exclude each other.
        for (bits, mode) in [
            (4, RunMode::Stop),
            (6, RunMode::Stop),
            (0, RunMode::Unknown),
            (3, RunMode::Unknown),
        ] {
            sim.device.state.lock().unwrap().mode = bits;
            let h = XgtDriver.health(&ep).await.unwrap();
            assert_eq!(h.mode, mode, "{family} {bits}");
            let fault = h.diagnostics.iter().any(|d| d.severity == Severity::Fault);
            assert_eq!(fault, bits & 4 != 0, "{family} {bits}");
        }
    }
}

#[tokio::test]
async fn faults_and_warnings_are_named() {
    let (sim, ep) = tcp(XgtPlc::xgk_cpuh()).await;
    {
        let mut s = sim.device.state.lock().unwrap();
        (s.mode, s.system) = (2, 1 << 16 | 1 << 17 | 1 << 11);
        (s.errors, s.warnings) = (
            1 << 2 | 1 << 17 | 1 << 30,
            1 << 5 | 1 << 7 | 1 << 9 | 1 << 21,
        );
    }
    let h = XgtDriver.health(&xgt(ep, "xgk")).await.unwrap();
    assert_eq!(
        codes(&h),
        [
            "_SYS_STATE bit 16",
            "_SYS_STATE bit 17",
            "_CNF_ER bit 2",
            "_CNF_ER bit 17",
            "_CNF_ER bit 30",
            "_CNF_WAR bit 5",
            "_CNF_WAR bit 7",
            "_CNF_WAR bit 9",
            "_CNF_WAR bit 21",
        ]
    );
    let text = |i: usize| h.diagnostics[i].text.en.as_str();
    assert_eq!(text(2), "Module detached");
    assert_eq!(text(3), "Base information error");
    assert_eq!(text(4), "Unknown bit 30");
    assert_eq!(text(5), "Battery low");
    assert_eq!(h.diagnostics[6].severity, Severity::Info);
    assert_eq!(text(7), "High-speed link 2 error");
    assert_eq!(text(8), "P2P 2 error");

    // The header told the error before a flag named it; it has not gone since.
    assert!(h.leaves_open("PLC info error"));

    // The lists of XBC and XBM have neither a fuse nor a battery.
    let (sim, ep) = tcp(XgtPlc::xbc()).await;
    let set = |errors, warnings| {
        let mut s = sim.device.state.lock().unwrap();
        (s.errors, s.warnings) = (errors, warnings);
    };
    let ep = xgt(ep, "xgb");
    set(1 << 3 | 1 << 12, 1 << 5);
    let h = XgtDriver.health(&ep).await.unwrap();
    let texts: Vec<_> = h.diagnostics.iter().map(|d| d.text.en.as_str()).collect();
    assert_eq!(texts, ["Unknown bit 3", "Program error", "Unknown bit 5"]);
    set(0, 0);
    let h = XgtDriver.health(&ep).await.unwrap();
    assert_eq!(codes(&h), [""; 0], "the fault went away");

    // Those of the XEC do have the battery, but no full log.
    let (sim, ep) = tcp(XgtPlc::xec()).await;
    sim.device.state.lock().unwrap().warnings = 1 | 1 << 5 | 1 << 7;
    let h = XgtDriver.health(&xgt(ep, "xec")).await.unwrap();
    let texts: Vec<_> = h.diagnostics.iter().map(|d| d.text.en.as_str()).collect();
    assert_eq!(texts, ["Clock data error", "Battery low", "Unknown bit 7"]);
}

#[tokio::test]
async fn scan_times_come_in_milliseconds() {
    let scan = |h: &HealthReport| -> Vec<(String, f64)> {
        let list = h.metrics.iter();
        list.map(|m| (m.id.clone(), m.value)).collect()
    };
    let expected = [
        ("scan_time", 4.2),
        ("scan_time_min", 3.9),
        ("scan_time_max", 12.6),
    ]
    .map(|(id, ms)| (id.to_string(), ms));
    for (plc, family) in [
        (XgtPlc::xgk_cpuh(), "xgk"),
        (XgtPlc::xbc(), "xgb"),
        (XgtPlc::xec(), "xec"),
    ] {
        let (sim, ep) = tcp(plc).await;
        let ep = xgt(ep, family);
        assert_eq!(scan(&XgtDriver.health(&ep).await.unwrap()), expected);
        // A stopped CPU does not scan; the old values would mislead.
        sim.device.set_mode(RunMode::Stop);
        assert_eq!(scan(&XgtDriver.health(&ep).await.unwrap()), []);
    }
    let (_sim, ep) = tcp(XgtPlc::xgi_cpuu()).await;
    let h = XgtDriver.health(&xgt(ep, "xgi")).await.unwrap();
    assert_eq!(scan(&h), [], "no manual gives the address");
}

#[tokio::test]
async fn fingerprint_moves_only_for_the_edited_part() {
    for (plc, family) in [
        (XgtPlc::xgk_cpuh(), "xgk"),
        (XgtPlc::xgi_cpuu(), "xgi"),
        (XgtPlc::xgr_cpuh(), "xgr"),
        (XgtPlc::xbc(), "xgb"),
        (XgtPlc::xec(), "xec"),
    ] {
        let (sim, ep) = tcp(plc).await;
        let ep = xgt(ep, family);
        let first = XgtDriver.fingerprint(&ep).await.unwrap();
        assert_eq!(first.confidence, Confidence::Hint);
        assert_eq!(first.value, "40");
        assert_eq!(first.parts["mode_changes"], "12");

        // Work of the running program is not a change.
        {
            let mut s = sim.device.state.lock().unwrap();
            s.warnings = 1 << 6;
            s.m[7] = 1234;
            s.f[52] = 77;
        }
        assert_eq!(XgtDriver.fingerprint(&ep).await.unwrap(), first);

        sim.device.edit_program();
        let edited = XgtDriver.fingerprint(&ep).await.unwrap();
        assert_eq!(edited.value, "41", "{family}");
        assert_eq!(edited.parts["mode_changes"], "12");

        sim.device.set_mode(RunMode::Stop);
        let stopped = XgtDriver.fingerprint(&ep).await.unwrap();
        assert_eq!(stopped.parts["mode_changes"], "13");
    }
}

#[tokio::test]
async fn inputs_and_outputs_cross_words_and_slots() {
    for (plc, family, on, start, names, direction) in [
        (
            XgtPlc::xgk_cpuh(),
            "xgk",
            ["P0009F", "P00101"],
            "P0009E",
            ["P0009E", "P0009F", "P00100", "P00101", "P00102"],
            Direction::Other,
        ),
        (
            XgtPlc::xbc(),
            "xgb",
            ["P009F", "P0101"],
            "%p009e",
            ["P009E", "P009F", "P0100", "P0101", "P0102"],
            Direction::Other,
        ),
        (
            XgtPlc::xgi_cpuu(),
            "xgi",
            ["%IX0.15.63", "%IX1.0.1"],
            "%IX0.15.62",
            [
                "%IX0.15.62",
                "%IX0.15.63",
                "%IX1.0.0",
                "%IX1.0.1",
                "%IX1.0.2",
            ],
            Direction::Input,
        ),
        (
            XgtPlc::xec(),
            "xec",
            ["%QX0.0.63", "%QX0.1.1"],
            "QX0.0.62",
            ["%QX0.0.62", "%QX0.0.63", "%QX0.1.0", "%QX0.1.1", "%QX0.1.2"],
            Direction::Output,
        ),
    ] {
        for name in on {
            plc.set_point(name, true);
        }
        let (_sim, ep) = tcp(plc).await;
        let report = XgtDriver
            .read_io(&xgt(ep, family), &[IoRange::new(start, 5)])
            .await
            .unwrap();
        assert_eq!(report.source, IoSource::ProcessImage);
        let expected: Vec<_> = names
            .iter()
            .map(|n| IoPoint::digital(n.to_string(), direction, on.contains(n)))
            .collect();
        assert_eq!(report.points, expected, "{family}");
        // The protocol says that something is forced, but not which point.
        assert!(report.points.iter().all(|p| p.forced.is_none()));
    }
}

#[tokio::test]
async fn many_points_need_few_requests() {
    let plc = XgtPlc::xbc();
    plc.set_point("P0640", true);
    let (sim, ep) = tcp(plc).await;
    let ep = xgt(ep, "xgb");
    let ranges = [IoRange::new("P0000", 1000), IoRange::new("P0640", 24)];
    let report = XgtDriver.read_io(&ep, &ranges).await.unwrap();
    assert_eq!(report.points.len(), 1024);
    assert_eq!(
        report.points[1000],
        IoPoint::digital("P0640", Direction::Other, true)
    );
    let long = [IoRange::new("P0001", 1024)];
    let report = XgtDriver.read_io(&ep, &long).await.unwrap();
    assert_eq!(
        (report.points[0].address.as_str(), sim.requests()),
        ("P0001", 4)
    );
    let last = IoPoint::digital("P0640", Direction::Other, true);
    assert_eq!(report.points[1023], last);

    // Nothing is sent when one of the ranges makes no sense.
    let ranges = [IoRange::new("P0000", 8), IoRange::new("%IX0.0.0", 8)];
    assert!(XgtDriver.read_io(&ep, &ranges).await.is_err());
    assert_eq!(sim.requests(), 4);
}

#[tokio::test]
async fn the_program_cannot_be_read() {
    let (sim, ep) = tcp(XgtPlc::xgk_cpuh()).await;
    let r = XgtDriver
        .capture(&xgt(ep, "xgk"), &Progress::silent())
        .await;
    assert_eq!(r.unwrap_err().kind(), ErrorKind::Unsupported);
    assert_eq!(sim.requests(), 0);
    let info = XgtDriver.info();
    let has = |f| info.capabilities.iter().any(|c| c.function == f);
    assert!(!has(Function::ProgramRead));
    assert_eq!((info.default_port, info.id.as_str()), (2004, "xgt"));
}
