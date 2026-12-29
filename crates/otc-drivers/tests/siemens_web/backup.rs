//! The backup file, and that the CPU gets back to RUN whatever happens.

use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use otc_core::{ArtifactClass, Capture, Driver, DriverError, DriverResult, Endpoint, Progress};
use otc_drivers::siemens_web::SiemensWebDriver;
use otc_sim::siemens_web::Family;

use super::plant::*;

async fn stopped(family: Family, version: u8) -> Line {
    let line = start(cpu(family, version)).await;
    line.change(|s| s.mode = "stop".into());
    line
}

async fn capture(ep: &Endpoint) -> DriverResult<Capture> {
    SiemensWebDriver.capture(ep, &Progress::silent()).await
}

#[tokio::test]
async fn takes_the_file_byte_for_byte() {
    for (family, version) in [
        (Family::S71500, 30),
        (Family::S71500, 31),
        (Family::S71500, 41),
        (Family::S71500, 42),
        (Family::G2, 41),
        (Family::G2, 42),
    ] {
        let line = stopped(family, version).await;
        let backup = capture(&line.ep).await.unwrap();
        let [file] = &backup.artifacts[..] else {
            panic!("{} files", backup.artifacts.len());
        };
        assert_eq!(file.path, "cpu.s7pbkp");
        assert_eq!(file.class, ArtifactClass::DeviceImage);
        assert!(file.bytes == line.state().image);
        assert_eq!(backup.included, [ArtifactClass::DeviceImage]);
        assert_eq!(backup.missing.len(), 3);
        assert!(backup.restorable);
        assert_eq!(line.count("Plc.CreateBackup"), 1);
        assert_eq!(line.count("Api.CloseTicket"), 1);
        line.assert_tidy();
        assert_eq!(line.state().mode, "stop");
        assert!(line.state().go_to_run());
    }
}

#[tokio::test]
async fn the_ticket_needs_no_token_and_is_used_once() {
    let line = stopped(Family::S71500, 42).await;
    capture(&line.ep).await.unwrap();
    let seen = line.seen();
    let tickets: Vec<_> = seen.iter().filter(|s| s.path == "/api/ticket").collect();
    assert_eq!(tickets.len(), 1);
    assert_eq!(tickets[0].method, "GET");
    assert_eq!(tickets[0].query["id"].len(), 28);
    assert_eq!(
        (tickets[0].header("x-auth-token"), &tickets[0].body[..]),
        ("", &[][..])
    );
}

#[tokio::test]
async fn a_running_cpu_is_not_touched() {
    for (family, version) in [
        (Family::S71500, 30),
        (Family::S71500, 41),
        // The CPU itself would allow it.
        (Family::S71500, 42),
        (Family::G2, 42),
    ] {
        for mode in ["run", "startup", "hold", "stop_fwupdate", "unknown"] {
            let line = start(cpu(family, version)).await;
            line.change(|s| s.mode = mode.into());
            let error = capture(&line.ep).await.unwrap_err();
            assert!(
                matches!(&error, DriverError::Precondition(why) if why.contains("not in STOP")),
                "{error:?}"
            );
            assert_eq!(line.count("Plc.CreateBackup"), 0);
            assert_eq!(line.state().mode, mode);
            line.assert_tidy();
        }
    }
}

#[tokio::test]
async fn cpus_without_this_backup_say_so() {
    for (family, version) in [
        (Family::S71500, 28),
        (Family::S71500, 29),
        (Family::G2, 10),
        (Family::S71200, 45),
        // Offers it, but nobody has looked at how a pair behaves.
        (Family::Redundant, 42),
    ] {
        let line = stopped(family, version).await;
        let error = capture(&line.ep).await.unwrap_err();
        assert!(matches!(error, DriverError::Unsupported(_)), "{error:?}");
        assert_eq!(line.count("Plc.CreateBackup"), 0);
        line.assert_tidy();
    }
}

#[tokio::test]
async fn a_switch_that_is_turned_in_between_is_respected() {
    for (version, code) in [(41, 1004), (42, 1006), (41, 1000), (41, 1001), (41, 4)] {
        let line = stopped(Family::S71500, version).await;
        line.change(|s| {
            s.failing.insert("Plc.CreateBackup".into(), vec![code]);
        });
        let error = capture(&line.ep).await.unwrap_err();
        assert!(matches!(error, DriverError::Precondition(_)), "{error:?}");
        assert_eq!(line.count("Plc.CreateBackup"), 1);
        line.assert_tidy();
    }
}

#[tokio::test]
async fn half_a_file_is_no_backup() {
    let line = stopped(Family::S71500, 42).await;
    line.trouble(Trouble::Cut);
    let error = capture(&line.ep).await.unwrap_err();
    assert!(matches!(error, DriverError::Protocol(_)), "{error:?}");
    assert_eq!(line.count("Api.CloseTicket"), 1);
    line.assert_tidy();
    assert!(line.state().go_to_run());
}

#[tokio::test]
async fn the_cpu_has_to_confirm_the_file() {
    let ticket = |id: &str, state: &str, bytes: u32| {
        format!(
            r#"{{"max_tickets":4,"tickets":[{{"id":"{id}","date_created":"2026-01-15T08:00:00Z",
            "provider":"Plc.CreateBackup","state":"{state}","data":{{"bytes_processed":{bytes}}}}}]}}"#
        )
    };
    const OWN: &str = "NDU2Nzg5MDEyMzQ1Njc4OTAxMjM0";
    let line = stopped(Family::S71500, 42).await;
    // The simulator knows its ticket by another name, so it answers 404 to this one.
    line.change(|s| {
        s.raw
            .insert("Plc.CreateBackup".into(), format!("\"{OWN}\""));
    });
    assert!(capture(&line.ep).await.is_err());
    line.change(|s| s.raw.clear());

    for answer in [
        ticket("another", "completed", 600_000),
        r#"{"max_tickets":4,"tickets":[]}"#.into(),
    ] {
        line.change(|s| {
            s.raw.insert("Api.BrowseTickets".into(), answer);
        });
        let error = capture(&line.ep).await.unwrap_err();
        assert!(matches!(error, DriverError::Protocol(_)), "{error:?}");
        line.assert_tidy();
    }
}

#[tokio::test]
async fn a_busy_ticket_is_closed_later() {
    let line = stopped(Family::S71500, 42).await;
    line.change(|s| {
        s.failing.insert("Api.CloseTicket".into(), vec![3, 1, 3]);
    });
    let ep = hurried(&line.ep, 600);
    assert_eq!(capture(&ep).await.unwrap().missing.len(), 3);
    assert_eq!(line.count("Api.CloseTicket"), 4);
    line.assert_tidy();
}

#[tokio::test]
async fn a_ticket_that_stays_open_is_reported() {
    let line = stopped(Family::S71500, 42).await;
    line.change(|s| {
        s.failing.insert("Api.CloseTicket".into(), vec![3; 1000]);
    });
    // A minute with the usual limit of three seconds, 4 s with this one.
    let ep = hurried(&line.ep, 200);
    let backup = capture(&ep).await.unwrap();
    assert!(backup.missing[0].en.contains("could not be closed"));
    assert!(backup.missing[0].tr.contains("RUN"));
}

#[tokio::test]
async fn a_slow_download_keeps_its_session() {
    let line = stopped(Family::S71500, 42).await;
    // 75 parts. With this limit the session has to be used after 4 s.
    line.trouble(Trouble::Slow(Duration::from_millis(60)));
    let ep = hurried(&line.ep, 200);
    let started = Instant::now();
    let steps = Arc::new(Mutex::new(vec![]));
    let heard = steps.clone();
    let progress = Progress::new(move |done, total, _| heard.lock().unwrap().push((done, total)));
    let backup = SiemensWebDriver.capture(&ep, &progress).await.unwrap();
    assert!(backup.artifacts[0].bytes == line.state().image);
    assert!(started.elapsed() > Duration::from_secs(4));
    // At least once on the way and once at the end.
    assert!(line.count("Api.BrowseTickets") > 1);
    assert_eq!(line.count("Api.CloseTicket"), 1);
    let steps = steps.lock().unwrap();
    assert!(steps.is_sorted() && steps.len() > 2, "{steps:?}");
    assert_eq!(steps.last(), Some(&(100, 100)));
    line.assert_tidy();
}

#[tokio::test]
async fn the_cpu_may_take_its_time_for_the_ticket() {
    let line = stopped(Family::S71500, 42).await;
    line.trouble(Trouble::Late(Duration::from_millis(1000)));
    let ep = hurried(&line.ep, 200);
    assert!(capture(&ep).await.is_ok());
    line.assert_tidy();

    line.trouble(Trouble::Late(Duration::from_millis(4500)));
    let error = capture(&ep).await.unwrap_err();
    let warns = |why: &str| why.contains("may refuse to go to RUN");
    let is_told = matches!(&error, DriverError::Precondition(why) if warns(why));
    assert!(is_told, "{error:?}");
    assert_eq!(line.state().open_sessions(), 0);
}

#[tokio::test]
async fn who_cancels_does_not_keep_the_cpu_in_stop() {
    let line = stopped(Family::S71500, 42).await;
    line.trouble(Trouble::Slow(Duration::from_secs(30)));
    let ep = line.ep.clone();
    let job = tokio::spawn(async move { capture(&ep).await });
    while !line.seen().iter().any(|s| s.path == "/api/ticket") {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert!(!line.state().go_to_run(), "a ticket is open");
    job.abort();
    let _ = job.await;
    for _ in 0..200 {
        if line.count("Api.Logout") == 1 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(line.count("Api.CloseTicket"), 1);
    line.assert_tidy();
    assert!(line.state().go_to_run());
}
