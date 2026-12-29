//! The web password travels openly, so it goes only where it is asked for.

use otc_core::{Driver, DriverError, Endpoint};
use otc_drivers::tasmota::TasmotaDriver;
use otc_sim::tasmota_http::*;

use super::plant::*;
use crate::{
    common::endpoint,
    raw::{Speaker, http},
};

#[tokio::test]
async fn the_password_is_sent_only_after_the_board_asked_for_it() {
    let (sim, ep) = relay().await;
    TasmotaDriver.identify(&ep).await.unwrap();
    let status = || "Status 0".to_owned();
    assert_eq!(asked(&sim), [(status(), false), (status(), true)]);
    let last = &sim.device.seen()[1];
    assert_eq!(last.basic(), Some(("admin".into(), PASSWORD.into())));
    // Not in the address, which proxies and browsers write down.
    assert!(last.query.keys().eq(["cmnd"]), "{:?}", last.query);

    let (sim, ep) = start(Board::pump_relay(None)).await;
    assert_eq!(run_all(&ep).await, [None, None, None]);
    assert!(asked(&sim).iter().all(|(_, with_password)| !with_password));
}

#[tokio::test]
async fn a_wrong_password_is_tried_once() {
    let (sim, ep) = relay().await;
    let wrong = with_password(&ep, "gizli-ama-yanlis");
    let tried = || asked(&sim).iter().filter(|(_, p)| *p).count();
    for _ in 0..3 {
        for error in run_all(&wrong).await {
            assert_eq!(error, Some(DriverError::Auth));
        }
    }
    assert_eq!(tried(), 1);
    // A person asks for another attempt.
    TasmotaDriver.try_again(&wrong).await;
    assert!(TasmotaDriver.health(&wrong).await.is_err());
    assert_eq!(tried(), 2);
    assert!(TasmotaDriver.health(&ep).await.is_ok());
}

#[tokio::test]
async fn a_missing_password_is_reported() {
    let (sim, ep) = relay().await;
    let without = Endpoint {
        credentials: None,
        ..ep.clone()
    };
    for ep in [without, with_password(&ep, "")] {
        for error in run_all(&ep).await {
            assert_eq!(error, Some(DriverError::Auth));
        }
    }
    assert!(asked(&sim).iter().all(|(_, with_password)| !with_password));
}

#[tokio::test]
async fn others_who_ask_for_a_password_do_not_get_it() {
    for answer in [
        http(
            "401 Unauthorized\r\nWWW-Authenticate: Basic realm=\"PLC\"",
            "",
        ),
        http("401 Unauthorized", "<html>Login</html>"),
        http("401 Unauthorized", r#"{"error":"who are you"}"#),
        http("302 Found\r\nLocation: http://127.0.0.1:9/login", ""),
    ] {
        let other = Speaker::new(&answer).await;
        let ep = with_password(&endpoint(other.port), PASSWORD);
        for error in run_all(&ep).await {
            assert!(matches!(error, Some(DriverError::Protocol(_))), "{error:?}");
        }
        let heard = other.heard_text();
        assert!(
            !heard.to_lowercase().contains("authorization") && !heard.contains("password"),
            "{heard}"
        );
    }
}
