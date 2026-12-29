//! Certificates, broken answers and devices that are something else.

use std::time::{Duration, Instant};

use otc_core::{Condition, Driver, DriverError, DriverResult, IoRange, Progress};
use otc_drivers::siemens_web::SiemensWebDriver;
use otc_sim::{Behavior, siemens_web::Family};

use super::plant::*;

#[tokio::test]
async fn only_the_expected_certificate_gets_the_password() {
    let line = start(cpu(Family::S71500, 42)).await;
    let other = line.ep.clone().with_option("tls_sha256", "ab".repeat(32));
    // Nobody this computer trusts has signed the certificate.
    let first = line.ep.clone().with_option("tls_sha256", "");
    for ep in [other, first] {
        let error = SiemensWebDriver.health(&ep).await.unwrap_err();
        let shows = |why: &str| why.contains(&line.sha256) && why.contains("TIA Portal");
        assert!(
            matches!(&error, DriverError::Precondition(why) if shows(why)),
            "{error:?}"
        );
    }
    assert_eq!(line.sim.requests(), 0);
    assert_eq!(look(&line).await.condition, Condition::Ok);
}

#[tokio::test]
async fn a_port_without_encryption_is_not_used_instead() {
    let line = start(cpu(Family::S71500, 42)).await;
    let plain = line.ep.clone().with_port(line.sim.addr.port());
    let error = SiemensWebDriver.health(&hurried(&plain, 500)).await;
    assert!(error.is_err());
    assert!(line.seen().is_empty());
}

#[tokio::test]
async fn silence_ends_with_the_time_limit() {
    let line = start(cpu(Family::S71500, 42)).await;
    line.sim.set_behavior(Behavior::Silent);
    let ep = hurried(&line.ep, 400);
    let started = Instant::now();
    let error = SiemensWebDriver.health(&ep).await.unwrap_err();
    assert_eq!(error, DriverError::Timeout);
    assert!(started.elapsed() < Duration::from_secs(2));
    assert_eq!(line.sim.requests(), 1);
}

#[tokio::test]
async fn a_cut_answer_is_an_error() {
    let line = start(cpu(Family::S71500, 42)).await;
    line.sim.set_behavior(Behavior::Truncated);
    let error = SiemensWebDriver.health(&line.ep).await.unwrap_err();
    assert!(matches!(error, DriverError::Protocol(_)), "{error:?}");
    let error = SiemensWebDriver.identify(&line.ep).await.unwrap_err();
    assert!(matches!(error, DriverError::Protocol(_)), "{error:?}");
}

#[tokio::test]
async fn a_refusing_or_missing_device_is_no_protected_one() {
    let line = start(cpu(Family::S71500, 42)).await;
    line.sim.set_behavior(Behavior::Refusing);
    let error = SiemensWebDriver.health(&line.ep).await.unwrap_err();
    assert!(!matches!(error, DriverError::Protected(_)), "{error:?}");
    // Nobody listens here: the port was free a moment ago.
    let free = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = free.local_addr().unwrap().port();
    drop(free);
    let ep = line.ep.clone().with_port(port);
    let error = SiemensWebDriver.health(&ep).await.unwrap_err();
    assert!(error.is_transient(), "{error:?}");
}

#[tokio::test]
async fn an_answer_of_another_form_is_an_error_and_not_quoted() {
    let line = start(cpu(Family::S71500, 42)).await;
    for (method, answer) in [
        ("Api.Browse", "\"SECRET\""),
        ("Api.Login", r#"{"SECRET":1}"#),
        ("Api.Login", r#"{"token":"SECRET\r\nX: y"}"#),
        ("Api.Login", r#"{"token":""}"#),
        ("Api.GetPermissions", "SECRET"),
        ("Plc.ReadOperatingMode", r#"{"mode":"SECRET"}"#),
        ("Plc.ReadOperatingMode", "null"),
    ] {
        line.change(|s| {
            s.raw.insert(method.into(), answer.into());
        });
        let error = SiemensWebDriver.health(&line.ep).await.unwrap_err();
        let is_quiet = |why: &str| !why.contains("SECRET");
        assert!(
            matches!(&error, DriverError::Protocol(why) if is_quiet(why)),
            "{method}: {error:?}"
        );
        line.change(|s| s.raw.clear());
    }
    let sessions = line.state().open_sessions();
    assert_eq!(sessions, 0);
}

#[tokio::test]
async fn who_turns_down_every_request_gets_no_password() {
    for status in [401, 403, 404, 500] {
        let line = start(cpu(Family::S71500, 42)).await;
        line.change(|s| s.turning_down = Some(("Api.Browse".into(), status)));
        let error = SiemensWebDriver.health(&line.ep).await.unwrap_err();
        let fits = match status {
            401 | 403 => matches!(&error, DriverError::Protected(why) if !why.contains("account")),
            _ => matches!(error, DriverError::Protocol(_)),
        };
        assert!(fits, "{status}: {error:?}");
        assert_eq!(line.called(), ["Api.Browse"]);
    }
}

#[tokio::test]
async fn a_language_of_the_device_cannot_slip_into_a_request() {
    let line = start(cpu(Family::S71500, 42)).await;
    line.change(|s| s.languages = vec![("en\",\"x\":\"".into(), true)]);
    let error = SiemensWebDriver.health(&line.ep).await.unwrap_err();
    assert!(matches!(error, DriverError::Blocked(_)), "{error:?}");
    assert_eq!(line.count("Alarms.Browse"), 0);
    line.assert_tidy();
}

#[tokio::test]
async fn inputs_and_outputs_are_not_offered() {
    let line = start(cpu(Family::S71500, 42)).await;
    let ranges = [IoRange::new("I0.0", 8)];
    let error = SiemensWebDriver.read_io(&line.ep, &ranges).await;
    assert!(matches!(error, Err(DriverError::Unsupported(_))));
    assert_eq!(line.connections(), 0);
}

#[tokio::test]
async fn an_address_that_is_none_never_leaves_this_computer() {
    let line = start(cpu(Family::S71500, 42)).await;
    let mut ep = line.ep.clone();
    ep.host = "127.0.0.1/api/ticket?id=1#".into();
    let failures: [DriverResult<()>; 2] = [
        SiemensWebDriver.health(&ep).await.map(|_| ()),
        SiemensWebDriver
            .capture(&ep, &Progress::silent())
            .await
            .map(|_| ()),
    ];
    for error in failures {
        assert!(matches!(error, Err(DriverError::Precondition(_))));
    }
    assert_eq!(line.connections(), 0);
}
