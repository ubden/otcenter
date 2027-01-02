//! The backup file, and that the CPU gets back to RUN whatever happens.

use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicU32, Ordering},
    },
    time::{Duration, Instant},
};

use otc_core::{
    ArtifactClass, Capture, Driver, DriverError, DriverResult, Endpoint, Progress, UNATTENDED,
};
use otc_drivers::siemens_web::SiemensWebDriver;
use otc_sim::siemens_web::Family;

use super::plant::*;

async fn stopped(family: Family, version: u8) -> Line {
    let line = start(cpu(family, version)).await;
    line.change(|s| s.mode = "stop".into());
    line
}

/// The same connection after a person has allowed a backup in RUN.
fn allowed(ep: &Endpoint) -> Endpoint {
    let mut ep = ep.clone();
    ep.options.insert("backup_in_run".into(), "on".into());
    ep
}

fn by_schedule(mut ep: Endpoint) -> Endpoint {
    ep.options.insert(UNATTENDED.into(), "on".into());
    ep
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
async fn a_running_cpu_gives_its_backup_once_a_person_has_allowed_it() {
    for ep in [allowed, |ep: &Endpoint| by_schedule(allowed(ep))] {
        let line = start(cpu(Family::S71500, 42)).await;
        let backup = capture(&ep(&line.ep)).await.unwrap();
        assert!(backup.artifacts[0].bytes == line.state().image);
        // Says that it was made in RUN.
        assert_eq!(backup.missing.len(), 4);
        assert_eq!(line.state().mode, "run");
        assert_eq!(line.count("Api.CloseTicket"), 1);
        line.assert_tidy();
    }
}

#[tokio::test]
async fn what_the_manual_does_not_promise_stays_with_stop() {
    for (family, version, mode) in [
        (Family::S71500, 30, "run"),
        (Family::S71500, 41, "run"),
        // The manual and the news of TIA Portal say different things.
        (Family::G2, 42, "run"),
        (Family::S71500, 42, "startup"),
        (Family::S71500, 42, "hold"),
        (Family::S71500, 42, "stop_fwupdate"),
    ] {
        let line = start(cpu(family, version)).await;
        line.change(|s| s.mode = mode.into());
        let error = capture(&allowed(&line.ep)).await.unwrap_err();
        assert!(matches!(error, DriverError::Precondition(_)), "{error:?}");
        assert_eq!(
            line.count("Plc.CreateBackup"),
            0,
            "{family:?} {version} {mode}"
        );
        line.assert_tidy();
    }
}

#[tokio::test]
async fn the_schedule_never_keeps_a_cpu_in_stop() {
    let line = stopped(Family::S71500, 42).await;
    let error = capture(&by_schedule(allowed(&line.ep))).await.unwrap_err();
    let fits = matches!(&error, DriverError::Precondition(why) if why.contains("in RUN again"));
    assert!(fits, "{error:?}");
    assert_eq!(line.count("Plc.CreateBackup"), 0);
    // A person who has put it there may.
    capture(&allowed(&line.ep)).await.unwrap();
    line.assert_tidy();

    // It stopped between the look and the ticket: the ticket is closed at once.
    let line = start(cpu(Family::S71500, 42)).await;
    line.change(|s| s.mode_before_backup = Some("stop".into()));
    for ep in [allowed(&line.ep), by_schedule(allowed(&line.ep))] {
        line.change(|s| {
            s.mode = "run".into();
            s.mode_before_backup = Some("stop".into());
        });
        let error = capture(&ep).await.unwrap_err();
        assert!(matches!(error, DriverError::Precondition(_)), "{error:?}");
        assert!(!line.seen().iter().any(|s| s.path == "/api/ticket"));
        assert_eq!(line.state().mode, "stop");
        assert!(line.state().go_to_run());
        line.assert_tidy();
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
async fn no_backup_is_made_in_run_when_the_switch_was_faster() {
    for (version, tickets) in [(41, 0), (42, 1)] {
        let line = stopped(Family::S71500, version).await;
        line.change(|s| s.mode_before_backup = Some("run".into()));
        let error = capture(&line.ep).await.unwrap_err();
        let fits = matches!(&error, DriverError::Precondition(why) if why.contains("in STOP"));
        assert!(fits, "{error:?}");
        assert_eq!(line.count("Plc.CreateBackup"), 1);
        assert_eq!(line.count("Api.CloseTicket"), tickets);
        assert!(!line.seen().iter().any(|s| s.path == "/api/ticket"));
        assert_eq!(line.state().mode, "run");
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
async fn a_file_that_is_shorter_than_the_cpu_says_is_no_backup() {
    let line = stopped(Family::S71500, 42).await;
    let all = line.state().image.len();
    for lost in [1, all] {
        line.change(|s| s.lost_bytes = lost);
        let error = capture(&line.ep).await.unwrap_err();
        let fits = matches!(&error, DriverError::Protocol(why) if why.contains("not complete"));
        assert!(fits, "{error:?}");
        line.assert_tidy();
    }
}

#[tokio::test]
async fn a_ticket_that_is_never_done_ends_the_backup() {
    let line = stopped(Family::S71500, 42).await;
    for (state, least) in [("active", 3), ("failed", 0), ("something_new", 0)] {
        line.change(|s| s.after_download = state);
        let started = Instant::now();
        let error = capture(&hurried(&line.ep, 200)).await.unwrap_err();
        let fits = matches!(&error, DriverError::Protocol(why) if why.contains("not confirm"));
        assert!(fits, "{error:?}");
        assert!((least..6).contains(&started.elapsed().as_secs()), "{state}");
        line.assert_tidy();
        assert!(line.state().go_to_run());
        line.change(|s| s.mode = "stop".into());
    }
}

#[tokio::test]
async fn a_busy_cpu_does_not_cost_a_complete_file() {
    let line = stopped(Family::S71500, 42).await;
    line.change(|s| {
        s.failing.insert("Api.BrowseTickets".into(), vec![3, 1, 3]);
    });
    assert!(capture(&hurried(&line.ep, 600)).await.is_ok());
    assert_eq!(line.count("Api.BrowseTickets"), 4);
    line.assert_tidy();
}

#[tokio::test]
async fn a_download_that_only_trickles_is_given_up() {
    let line = stopped(Family::S71500, 42).await;
    line.change(|s| s.image = vec![7; 8 << 20]);
    line.trouble(Trouble::Slow(Duration::from_millis(10)));
    let ep = line.ep.clone();
    let parts = Arc::new(AtomicU32::new(0));
    let heard = parts.clone();
    let progress = Progress::new(move |_, _, _| _ = heard.fetch_add(1, Ordering::Relaxed));
    let job = tokio::spawn(async move { SiemensWebDriver.capture(&ep, &progress).await });
    while !line.seen().iter().any(|s| s.path == "/api/ticket") {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    // An hour in steps of 50 s. Something always arrives before the silence is too long, however
    // slow this computer is.
    for _ in 0..72 {
        let before = parts.load(Ordering::Relaxed);
        while parts.load(Ordering::Relaxed) == before && !job.is_finished() {
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
        tokio::time::pause();
        tokio::time::advance(Duration::from_secs(50)).await;
        tokio::time::resume();
    }
    let error = job.await.unwrap().unwrap_err();
    let fits = matches!(&error, DriverError::Precondition(why) if why.contains("an hour"));
    assert!(fits, "{error:?}");
    assert_eq!(line.count("Api.CloseTicket"), 1);
    line.assert_tidy();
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
    for is_busy in [true, false] {
        let line = stopped(Family::S71500, 42).await;
        line.change(|s| {
            let close = "Api.CloseTicket".to_owned();
            if is_busy {
                s.failing.insert(close, vec![3; 1000]);
            } else {
                // Only `true` means closed.
                s.raw.insert(close, "false".into());
            }
        });
        // A minute with the usual limit of three seconds, 4 s with this one.
        let ep = hurried(&line.ep, 200);
        let backup = capture(&ep).await.unwrap();
        assert!(backup.missing[0].en.contains("could not be closed"));
        assert!(backup.missing[0].tr.contains("RUN"));
        assert_eq!(line.state().open_tickets(), 1);
    }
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
