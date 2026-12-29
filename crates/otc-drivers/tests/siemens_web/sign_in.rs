//! Accounts and sessions: one wrong attempt, then waiting, and never a session left behind.

use std::time::Duration;

use otc_core::{Condition, Driver, DriverError, DriverResult, Endpoint, Progress};
use otc_drivers::siemens_web::SiemensWebDriver;
use otc_sim::siemens_web::Family;

use super::plant::*;

fn assert_protected<T: std::fmt::Debug>(result: DriverResult<T>, words: &str) {
    let error = result.unwrap_err();
    let fits = matches!(&error, DriverError::Protected(why) if why.contains(words));
    assert!(fits, "{error:?}");
}

async fn health(ep: &Endpoint) -> DriverResult<Condition> {
    Ok(SiemensWebDriver.health(ep).await?.condition)
}

#[tokio::test]
async fn a_wrong_password_is_sent_once() {
    let line = start(cpu(Family::S71500, 42)).await;
    line.change(|s| s.mode = "stop".into());
    let wrong = with_account(&line.ep, USER, "wrong");
    assert_protected(health(&wrong).await, "turned the sign-in down");
    assert_protected(health(&wrong).await, "turned the sign-in down");
    assert_protected(SiemensWebDriver.identify(&wrong).await, "not repeated");
    assert_protected(SiemensWebDriver.fingerprint(&wrong).await, "not repeated");
    let backup = SiemensWebDriver.capture(&wrong, &Progress::silent()).await;
    assert_protected(backup.map(|_| ()), "not repeated");
    assert_eq!(line.count("Api.Login"), 1);
    assert_eq!(line.state().failed_sign_ins, 1);

    // The corrected password is tried at once.
    assert_eq!(health(&line.ep).await, Ok(Condition::Warning));

    // A person asks for another attempt.
    SiemensWebDriver.try_again(&wrong).await;
    assert_protected(health(&wrong).await, "turned the sign-in down");
    assert_protected(health(&wrong).await, "turned the sign-in down");
    assert_eq!(line.state().failed_sign_ins, 2);
    line.assert_tidy();
}

#[tokio::test]
async fn a_sign_in_that_is_denied_in_another_way_is_not_repeated_either() {
    for status in [None, Some(401), Some(403)] {
        let line = start(cpu(Family::S71500, 42)).await;
        line.change(|s| match status {
            Some(status) => s.turning_down = Some(("Api.Login".into(), status)),
            None => {
                s.failing.insert("Api.Login".into(), vec![2; 9]);
            }
        });
        assert_protected(health(&line.ep).await, "turned the sign-in down");
        assert_protected(health(&line.ep).await, "turned the sign-in down");
        assert_eq!(line.count("Api.Login"), 1, "{status:?}");
        line.assert_tidy();
    }
}

#[tokio::test]
async fn two_jobs_at_once_send_a_wrong_password_once() {
    let line = start(cpu(Family::S71500, 42)).await;
    let wrong = with_account(&line.ep, USER, "wrong");
    let (one, two) = tokio::join!(health(&wrong), health(&wrong));
    assert!(one.is_err() && two.is_err());
    assert_eq!(line.state().failed_sign_ins, 1);
}

#[tokio::test]
async fn an_expired_password_is_reported_and_left_alone() {
    let line = start(cpu(Family::S71500, 42)).await;
    line.change(|s| s.users[0].has_expired = true);
    assert_protected(health(&line.ep).await, "expired");
    assert!(health(&line.ep).await.is_err());
    assert_eq!(line.count("Api.Login"), 1);
    assert_eq!(line.count("Api.ChangePassword"), 0);
}

#[tokio::test]
async fn without_an_account_nothing_is_tried() {
    let line = start(cpu(Family::S71500, 42)).await;
    // Not even where the CPU would let everybody in.
    line.change(|s| s.is_open = true);
    let nobody = without_account(&line.ep);
    assert_eq!(health(&nobody).await, Err(DriverError::Auth));
    let trace = SiemensWebDriver.fingerprint(&nobody).await;
    assert_eq!(trace, Err(DriverError::Auth));
    assert_eq!(line.called(), ["Api.Browse", "Api.Browse"]);
}

#[tokio::test]
async fn a_missing_right_is_named_and_not_worked_around() {
    let state = cpu(Family::S71500, 42)
        .with_user("nothing", "n", &[])
        .with_user("backup", "b", &["backup_plc"])
        .with_user("look", "l", &["read_diagnostics"]);
    let line = start(state).await;
    line.change(|s| s.mode = "stop".into());
    let (nothing, backup, look) = (
        with_account(&line.ep, "nothing", "n"),
        with_account(&line.ep, "backup", "b"),
        with_account(&line.ep, "look", "l"),
    );
    assert_protected(health(&nothing).await, "no rights");
    assert_protected(health(&backup).await, "read_diagnostics");
    let trace = SiemensWebDriver.fingerprint(&backup).await;
    assert_protected(trace, "read_diagnostics");
    let sign_ins = line.state().sign_ins;
    assert_eq!(sign_ins, 3, "a new session would not give more rights");

    let image = SiemensWebDriver.capture(&look, &Progress::silent()).await;
    assert_protected(image.map(|_| ()), "backup_plc");
    assert_eq!(line.count("Plc.CreateBackup"), 0);
    line.assert_tidy();
}

#[tokio::test]
async fn a_caller_who_goes_away_leaves_no_session_behind() {
    let line = start(cpu(Family::S71500, 42)).await;
    let ep = line.ep.clone();
    let caller = tokio::spawn(async move { SiemensWebDriver.health(&ep).await });
    while line.state().sign_ins == 0 {
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    caller.abort();
    let _ = caller.await;
    for _ in 0..200 {
        if line.count("Api.Logout") == 1 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    line.assert_tidy();
}

#[tokio::test]
async fn an_old_cpu_does_not_get_its_diagnostic_buffer_filled_with_sign_ins() {
    let line = start(cpu(Family::S71500, 30)).await;
    for _ in 0..5 {
        assert_eq!(health(&line.ep).await, Ok(Condition::Ok));
    }
    assert_eq!(line.state().sign_ins, 1);
    assert_eq!(line.count("Api.Browse"), 1);
    assert_eq!(line.sim.requests(), 7);

    // After the CPU has started again, the old session is worth nothing.
    line.change(|s| s.restart());
    assert_eq!(health(&line.ep).await, Ok(Condition::Ok));
    assert_eq!(line.state().sign_ins, 2);
    assert_eq!(line.state().open_sessions(), 1);

    // Nobody looks any more.
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(91)).await;
    tokio::time::resume();
    for _ in 0..200 {
        if line.state().open_sessions() == 0 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    // The first one belonged to the session from before the restart.
    assert_eq!(line.count("Api.Logout"), 2);
    line.assert_tidy();
}

#[tokio::test]
async fn a_removed_device_gets_its_session_back_at_once() {
    for (version, before) in [(30, 1), (42, 0)] {
        let line = start(cpu(Family::S71500, version)).await;
        assert_eq!(health(&line.ep).await, Ok(Condition::Ok));
        assert_eq!(line.state().open_sessions(), before);
        assert_eq!(SiemensWebDriver.leave(&line.ep).await, Ok(()));
        line.assert_tidy();
        assert_eq!(line.count("Api.Logout"), 1);
        // There is nothing left to give back.
        let requests = line.sim.requests();
        assert_eq!(SiemensWebDriver.leave(&line.ep).await, Ok(()));
        assert_eq!(line.sim.requests(), requests);
    }
}

#[tokio::test]
async fn an_old_session_without_the_right_is_not_renewed_forever() {
    let line = start(cpu(Family::S71500, 30)).await;
    assert_eq!(health(&line.ep).await, Ok(Condition::Ok));
    line.change(|s| s.users[0].rights = vec!["read_value".into()]);
    assert_protected(health(&line.ep).await, "read_diagnostics");
    assert_eq!(line.state().sign_ins, 2);
    line.assert_tidy();
}

#[tokio::test]
async fn a_busy_cpu_is_asked_once_more() {
    for code in [1, 3] {
        let line = start(cpu(Family::S71500, 42)).await;
        let fail = |times| {
            line.change(|s| {
                let codes = vec![code; times];
                s.failing.insert("Plc.ReadOperatingMode".into(), codes);
            });
        };
        fail(1);
        assert_eq!(health(&line.ep).await, Ok(Condition::Ok));
        assert_eq!(line.count("Plc.ReadOperatingMode"), 2);
        assert_eq!(line.count("Api.GetPermissions"), 1);
        fail(2);
        assert!(health(&line.ep).await.is_err());
        assert_eq!(line.count("Plc.ReadOperatingMode"), 4);
        line.assert_tidy();
    }
}

#[tokio::test]
async fn a_cpu_without_a_free_session_is_left_alone() {
    let line = start(cpu(Family::S71500, 42)).await;
    line.change(|s| {
        s.failing.insert("Api.Login".into(), vec![4]);
    });
    let error = health(&line.ep).await.unwrap_err();
    assert!(matches!(error, DriverError::Precondition(_)), "{error:?}");
    assert_eq!(line.count("Api.Login"), 1);
    // This says nothing about the password.
    assert_eq!(health(&line.ep).await, Ok(Condition::Ok));
}
