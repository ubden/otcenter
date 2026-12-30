/// Nothing but the permitted requests may reach the wire.
#[path = "fatek/allow_list.rs"]
mod allow_list;
mod common;
/// Frames byte by byte.
#[path = "fatek/frames.rs"]
mod frames;
/// Refusals, silence and answers that do not belong here.
#[path = "fatek/trouble.rs"]
mod trouble;

use common::tcp;
use otc_core::*;
use otc_drivers::fatek::FatekDriver;
use otc_sim::{
    Sim,
    fatek::{FatekPlc, FatekState},
};

/// An M series CPU needs the option; the test port stands for the one the user enters.
async fn m_series() -> (Sim<FatekPlc>, Endpoint) {
    let (sim, ep) = tcp(FatekPlc::m_series()).await;
    (sim, ep.with_option("series", "m"))
}

fn commands(sim: &Sim<FatekPlc>) -> Vec<u8> {
    let seen = std::mem::take(&mut *sim.device.seen.lock().unwrap());
    seen.into_iter().map(|(command, _)| command).collect()
}

async fn codes(ep: &Endpoint) -> Vec<(Severity, String)> {
    let report = FatekDriver.health(ep).await.unwrap();
    let found = report.diagnostics.into_iter();
    found.map(|d| (d.severity, d.code)).collect()
}

#[tokio::test]
async fn an_fbs_gets_a_name_only_when_the_user_says_it_is_one() {
    let (sim, ep) = tcp(FatekPlc::fbs_20mc()).await;
    for (option, series, model) in [
        (None, "FBs/B1", None),
        (Some("FBs"), "FBs", Some("FBs-20MC")),
        (Some("b1"), "B1", None),
    ] {
        let mut ep = ep.clone();
        if let Some(value) = option {
            ep = ep.with_option("series", value);
        }
        let id = FatekDriver.identify(&ep).await.unwrap();
        assert_eq!(id.vendor.as_deref(), Some("FATEK"));
        assert_eq!(id.model.as_deref(), model);
        assert_eq!(id.firmware.as_deref(), Some("V4.0x"));
        assert_eq!(id.extra["series"], series);
        assert_eq!(id.extra["model_code"], "0102");
        assert_eq!(id.extra["os_code"], "0043");
        assert_eq!(id.extra["program_memory_words"], "32768");
        // The protocol gives none of these.
        assert_eq!(
            (id.serial, id.order_code, id.hardware, id.name),
            Default::default()
        );
        assert_eq!(commands(&sim), [0x53, 0x48]);
    }
}

#[tokio::test]
async fn identifies_the_m_series_and_the_older_fb() {
    let (sim, ep) = m_series().await;
    let id = FatekDriver.identify(&ep).await.unwrap();
    assert_eq!((id.model, id.serial), (None, None));
    assert_eq!(id.firmware.as_deref(), Some("V1.x"));
    assert_eq!(id.extra["series"], "M");
    assert_eq!(id.extra["model_code"], "0105");
    assert_eq!(id.extra["os_code"], "0001 0203");
    assert_eq!(commands(&sim), [0x46]);

    // System V3: no document confirms the special registers, so they are not asked for.
    let (sim, ep) = tcp(FatekPlc::fbe_28()).await;
    let id = FatekDriver.identify(&ep).await.unwrap();
    assert_eq!(id.model, None);
    assert_eq!(id.firmware.as_deref(), Some("V3.0"));
    assert_eq!(id.extra["series"], "FB");
    let health = FatekDriver.health(&ep).await.unwrap();
    assert_eq!((health.condition, health.metrics.len()), (Condition::Ok, 0));
    assert_eq!(commands(&sim), [0x53, 0x40, 0x53]);
}

#[tokio::test]
async fn reports_both_modes_and_the_scan_time() {
    let fbs = tcp(FatekPlc::fbs_20mc()).await;
    for ((sim, ep), times, asked) in [
        (fbs, [50.0, 45.0, 65.0], &[0x40, 0x53, 0x48, 0x44][..]),
        (m_series().await, [3.0, 2.0, 9.0], &[0x40, 0x46]),
    ] {
        let h = FatekDriver.health(&ep).await.unwrap();
        assert_eq!((h.condition, h.mode), (Condition::Ok, RunMode::Run));
        assert_eq!(h.diagnostics, []);
        let metrics: Vec<_> = h.metrics.iter().map(|m| (m.id.as_str(), m.value)).collect();
        let ids = ["scan_time", "scan_time_min", "scan_time_max"];
        assert!(metrics.into_iter().eq(ids.into_iter().zip(times)));
        assert_eq!(commands(&sim), asked);

        sim.device.set_running(false);
        let h = FatekDriver.health(&ep).await.unwrap();
        assert_eq!((h.condition, h.mode), (Condition::Warning, RunMode::Stop));
        // The registers still hold the times of the last run.
        assert_eq!(h.metrics, []);
    }
}

#[tokio::test]
async fn every_status_bit_has_its_severity() {
    use Severity::*;
    let bits = [
        (1, Some(Warning)),
        (2, Some(Fault)),
        (3, Some(Info)),
        (4, Some(Fault)),
        (5, Some(Info)),
        (6, Some(Fault)),
        (7, None),
    ];
    let fbs = tcp(FatekPlc::fbs_20mc()).await;
    for ((sim, ep), is_m) in [(fbs, false), (m_series().await, true)] {
        for (bit, severity) in bits {
            sim.device.state.lock().unwrap().status = 1 | 1 << bit;
            // The manual of the M series contradicts itself about bit 5.
            let severity = severity.filter(|_| !(is_m && bit == 5));
            let expected: Vec<_> = severity
                .map(|s| (s, format!("STATUS1 bit {bit}")))
                .into_iter()
                .collect();
            assert_eq!(codes(&ep).await, expected);
        }
    }
}

#[tokio::test]
async fn special_registers_of_the_fbs_explain_a_stop() {
    use Severity::*;
    let (sim, ep) = tcp(FatekPlc::fbs_20mc()).await;
    for bit in 0..16 {
        sim.device.set_register(4139, 1 << bit);
        let faults = [2, 4, 7, 8, 9, 10, 11];
        let expected: Vec<_> = faults
            .contains(&bit)
            .then(|| (Fault, format!("R4139 bit {bit}")))
            .into_iter()
            .collect();
        assert_eq!(codes(&ep).await, expected, "bit {bit}");
    }
    sim.device.set_register(4139, 0);
    for running in [true, false] {
        sim.device.set_running(running);
        for cause in 0..=11u16 {
            sim.device.set_register(4049, cause);
            // While the program runs, the meaning of the register is not documented.
            let expected = match cause {
                _ if running => vec![],
                0 => vec![],
                1..=10 => vec![(Fault, format!("R4049 = {cause}"))],
                _ => vec![(Info, format!("R4049 = {cause}"))],
            };
            assert_eq!(codes(&ep).await, expected);
        }
        sim.device.set_register(4049, 0xA55A);
        assert_eq!(codes(&ep).await, [(Info, "R4049 = A55AH".to_string())]);
    }
}

#[tokio::test]
async fn one_cause_is_reported_once() {
    let (sim, ep) = tcp(FatekPlc::fbs_20mc()).await;
    sim.device.set_running(false);
    sim.device.state.lock().unwrap().status = 1 << 2;
    sim.device.set_register(4139, 1 << 2);
    sim.device.set_register(4049, 3);
    assert_eq!(
        codes(&ep).await,
        [(Severity::Fault, "STATUS1 bit 2".to_string())]
    );
    // Had one of the other two places been told before, it would still stand.
    let h = FatekDriver.health(&ep).await.unwrap();
    assert_eq!(h.unjudged, ["R4139 bit 2", "R4049 = 3"]);
}

#[tokio::test]
async fn switched_off_outputs_show_although_the_plc_says_run() {
    let (sim, ep) = tcp(FatekPlc::fbs_20mc()).await;
    sim.device.state.lock().unwrap().m[1913] = true;
    let h = FatekDriver.health(&ep).await.unwrap();
    assert_eq!((h.condition, h.mode), (Condition::Warning, RunMode::Run));
    assert_eq!(h.diagnostics[0].code, "M1913");
}

/// "PLC will be stopped (but not enter STOP mode)", says the manual about M1912.
#[tokio::test]
async fn an_emergency_stop_is_never_shown_as_run() {
    let fbs = tcp(FatekPlc::fbs_20mc()).await;
    let m = m_series().await;
    for ((sim, ep), code, set) in [
        (
            &fbs,
            "STATUS1 bit 6",
            (|s| s.status |= 1 << 6) as fn(&mut FatekState),
        ),
        (&fbs, "R4139 bit 7", |s| s.r[4139] |= 1 << 7),
        (&fbs, "M1912", |s| s.m[1912] = true),
        (&m, "STATUS1 bit 6", |s| s.status |= 1 << 6),
        (&m, "CPU_STATUS bit 7", |s| s.r[35361] |= 1 << 7),
    ] {
        for (running, mode) in [(true, RunMode::Unknown), (false, RunMode::Stop)] {
            sim.device.set_running(running);
            set(&mut sim.device.state.lock().unwrap());
            let h = FatekDriver.health(ep).await.unwrap();
            assert_eq!((h.condition, h.mode), (Condition::Fault, mode), "{code}");
            assert_eq!(h.diagnostics[0].code, code);
            assert_eq!(h.metrics, []);
        }
        let mut s = sim.device.state.lock().unwrap();
        s.status = 0;
        s.m[1912] = false;
        s.r[4139] = 0;
        if let Some(word) = s.r.get_mut(35361) {
            *word = 0;
        }
    }
}

#[tokio::test]
async fn an_unknown_system_version_makes_no_other_series() {
    let (sim, ep) = tcp(FatekPlc::fbs_20mc()).await;
    for (os, option, series) in [
        (0x10, "b1", "B1"),
        (0x30, "b1", "B1"),
        (0x10, "", "FBs/B1"),
        (0x00, "fbs", "FBs"),
        (0x31, "", "FB"),
    ] {
        sim.device.state.lock().unwrap().detail[3] = os;
        let ep = ep.clone().with_option("series", option);
        let id = FatekDriver.identify(&ep).await.unwrap();
        assert_eq!(id.extra["series"], series, "{os:02X}");
        assert_eq!(id.model, None);
    }
}

#[tokio::test]
async fn error_registers_of_the_m_series() {
    use Severity::*;
    let (sim, ep) = m_series().await;
    for bit in 0..16 {
        sim.device.set_register(35360, 1 << bit);
        let severity = match bit {
            4 | 5 | 10 => Some(Warning),
            0..=9 => Some(Fault),
            _ => None,
        };
        let expected: Vec<_> = severity
            .map(|s| (s, format!("R35360 bit {bit}")))
            .into_iter()
            .collect();
        assert_eq!(codes(&ep).await, expected);
    }
    sim.device.set_register(35360, 0);
    for bit in 0..32u32 {
        sim.device.set_register(35361, (1u32 << bit) as u16);
        sim.device.set_register(35362, ((1u32 << bit) >> 16) as u16);
        let severity = match bit {
            2 | 7 | 8 | 9 | 11 | 15 => Some(Fault),
            25..=29 => Some(Fault),
            4 => Some(Warning),
            18..=21 => Some(Info),
            _ => None,
        };
        let expected: Vec<_> = severity
            .map(|s| (s, format!("CPU_STATUS bit {bit}")))
            .into_iter()
            .collect();
        assert_eq!(codes(&ep).await, expected);
    }
}

#[tokio::test]
async fn a_plc_without_the_special_registers_still_tells_its_mode() {
    let (sim, ep) = tcp(FatekPlc::fbs_20mc()).await;
    {
        let mut s = sim.device.state.lock().unwrap();
        s.r.truncate(3840);
        s.m.truncate(1912);
    }
    let h = FatekDriver.health(&ep).await.unwrap();
    assert_eq!((h.condition, h.mode), (Condition::Ok, RunMode::Run));
    assert_eq!(h.metrics, []);
    // What only they tell is not over because they were refused.
    for code in ["R4139 bit 10", "R4049 = 1", "R4049 = 10", "M1912", "M1913"] {
        assert!(h.leaves_open(code), "{code}");
    }
    assert!(!h.leaves_open("STATUS1 bit 2"));

    let (sim, m) = m_series().await;
    sim.device.set_register(35360, 1 << 9);
    assert_eq!(codes(&m).await[0].1, "R35360 bit 9");
    sim.device.state.lock().unwrap().r.truncate(35360);
    let h = FatekDriver.health(&m).await.unwrap();
    assert_eq!(h.diagnostics, []);
    assert!(h.leaves_open("R35360 bit 9") && h.leaves_open("CPU_STATUS bit 15"));

    let named = ep.with_option("series", "fbs");
    let id = FatekDriver.identify(&named).await.unwrap();
    assert_eq!((id.model, id.extra.get("model_code")), (None, None));
    assert_eq!(id.firmware.as_deref(), Some("V4.0x"));
}

#[tokio::test]
async fn reads_inputs_and_outputs_counted_in_decimal() {
    let (sim, ep) = tcp(FatekPlc::fbs_20mc()).await;
    {
        let mut s = sim.device.state.lock().unwrap();
        for n in [0, 9, 10, 16, 255] {
            s.x[n] = true;
        }
        s.y[8] = true;
    }
    let ranges = [
        IoRange::new("X0", 20),
        IoRange::new("y6", 4),
        IoRange::new("X254", 2),
    ];
    let report = FatekDriver.read_io(&ep, &ranges).await.unwrap();
    assert_eq!(report.source, IoSource::ProcessImage);
    let names: Vec<_> = report.points.iter().map(|p| p.address.as_str()).collect();
    assert_eq!(names[7..12], ["X7", "X8", "X9", "X10", "X11"]);
    assert_eq!(names[20..], ["Y6", "Y7", "Y8", "Y9", "X254", "X255"]);
    let on = report.points.iter().filter(|p| p.value == Some(1.0));
    let on: Vec<_> = on.map(|p| p.address.as_str()).collect();
    assert_eq!(on, ["X0", "X9", "X10", "X16", "Y8", "X255"]);
    assert_eq!(
        report.points[22],
        IoPoint::digital("Y8", Direction::Output, true)
    );
    assert_eq!(report.points[0].direction, Direction::Input);
    // Command 43 would tell about disabled points, but it is not on the allow-list.
    assert!(report.points.iter().all(|p| p.forced.is_none()));
    assert_eq!(commands(&sim), [0x44; 3]);
}

#[tokio::test]
async fn a_long_range_is_read_in_parts() {
    let (sim, ep) = m_series().await;
    {
        let mut s = sim.device.state.lock().unwrap();
        for n in [255, 256, 511, 1023] {
            s.y[n] = true;
        }
    }
    let ranges = [IoRange::new("Y0", 1024)];
    let report = FatekDriver.read_io(&ep, &ranges).await.unwrap();
    assert_eq!(report.points.len(), 1024);
    let on = report.points.iter().filter(|p| p.value == Some(1.0));
    let on: Vec<_> = on.map(|p| p.address.as_str()).collect();
    assert_eq!(on, ["Y255", "Y256", "Y511", "Y1023"]);
    assert_eq!(commands(&sim), [0x44; 4]);
}

#[tokio::test]
async fn wrong_addresses_never_leave_and_missing_ones_are_named() {
    let (sim, ep) = tcp(FatekPlc::fbs_20mc()).await;
    for (start, count) in [("M0", 1), ("R0", 1), ("X0.0", 1), ("X250", 7), ("X0", 0)] {
        let r = FatekDriver
            .read_io(&ep, &[IoRange::new(start, count)])
            .await;
        assert!(matches!(r, Err(DriverError::Precondition(_))), "{start}");
    }
    assert_eq!(sim.requests(), 0);
    sim.device.state.lock().unwrap().x.truncate(100);
    let r = FatekDriver.read_io(&ep, &[IoRange::new("X96", 8)]).await;
    assert!(matches!(r, Err(DriverError::Unsupported(_))));
}

#[tokio::test]
async fn what_the_protocol_does_not_give_is_not_asked_for() {
    let (sim, ep) = tcp(FatekPlc::fbs_20mc()).await;
    let (m_sim, m_ep) = m_series().await;
    for ep in [&ep, &m_ep] {
        assert!(matches!(
            FatekDriver.fingerprint(ep).await,
            Err(DriverError::Unsupported(_))
        ));
        assert!(matches!(
            FatekDriver.capture(ep, &Progress::silent()).await,
            Err(DriverError::Unsupported(_))
        ));
    }
    assert_eq!(sim.requests(), 0);
    // One look at the password bits.
    assert_eq!(commands(&m_sim), [0x46]);
}

#[tokio::test]
async fn a_password_is_reported_and_not_worked_around() {
    // Main program, subroutine and upload; the last one only guards the download.
    for (bit, protected) in [(18, true), (19, true), (20, true), (21, false)] {
        let (sim, ep) = m_series().await;
        sim.device.set_password(bit);
        let e = FatekDriver.capture(&ep, &Progress::silent()).await;
        let kind = e.unwrap_err().kind();
        assert_eq!(kind == ErrorKind::Protected, protected, "bit {bit}");
        assert_eq!(sim.requests(), 1, "driver kept trying after a refusal");
        assert!(FatekDriver.identify(&ep).await.is_ok());
        let h = FatekDriver.health(&ep).await.unwrap();
        assert_eq!((h.condition, h.diagnostics.len()), (Condition::Ok, 1));
    }
}
