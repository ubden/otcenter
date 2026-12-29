//! Rare sign-ins, none after a refusal, and no password for an open editor.

use std::time::Duration;

use otc_core::{Driver, DriverError, Progress};
use otc_drivers::node_red::{NodeRedDriver, sign_out};
use otc_sim::node_red::*;

use super::plant::*;

const SIGN_IN: &str = "POST /auth/token";

#[tokio::test]
async fn one_token_serves_all_jobs() {
    let (sim, ep) = line().await;
    let driver = NodeRedDriver;
    for _ in 0..12 {
        driver.health(&ep).await.unwrap();
    }
    driver.capture(&ep, &Progress::silent()).await.unwrap();
    // At the same time as well.
    let (a, b) = tokio::join!(driver.identify(&ep), driver.fingerprint(&ep));
    assert!(a.is_ok() && b.is_ok());
    assert_eq!(count(&sim, SIGN_IN), 1);
}

#[tokio::test]
async fn jobs_that_start_together_sign_in_once() {
    let (sim, ep) = line().await;
    let driver = NodeRedDriver;
    let (a, b, c) = tokio::join!(
        driver.health(&ep),
        driver.identify(&ep),
        driver.fingerprint(&ep)
    );
    assert!(a.is_ok() && b.is_ok() && c.is_ok());
    assert_eq!(count(&sim, SIGN_IN), 1);
}

#[tokio::test]
async fn a_wrong_password_is_sent_once() {
    for limit in [Limit::New, Limit::Old] {
        let (sim, ep) = line().await;
        sim.device.with(|r| r.limit = limit);
        let wrong = with_password(ep.clone(), "yanlis");
        for _ in 0..8 {
            let got = NodeRedDriver.health(&wrong).await;
            assert_eq!(got, Err(DriverError::Auth));
        }
        assert_eq!(count(&sim, SIGN_IN), 1);
        // Corrected credentials are another account and are tried at once.
        NodeRedDriver.health(&ep).await.unwrap();
        assert_eq!(count(&sim, SIGN_IN), 2);
        // The old ones only when a person asks for it.
        NodeRedDriver.try_again(&wrong).await;
        NodeRedDriver.health(&wrong).await.unwrap_err();
        assert_eq!(count(&sim, SIGN_IN), 3);
    }
}

/// The fifth wrong password would lock the name for the operator as well.
#[tokio::test]
async fn asking_again_and_again_does_not_lock_the_operator_out() {
    let lost: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 80\r\n\r\n{\"acc";
    for (limit, raw) in [
        (Limit::Old, None),
        (Limit::New, None),
        // The answer never arrives in full, so nobody knows that the password is wrong.
        (Limit::Old, Some(lost)),
    ] {
        let (sim, ep) = line().await;
        sim.device.with(|r| {
            r.limit = limit;
            r.raw
                .extend(raw.map(|raw| (SIGN_IN.to_owned(), raw.to_vec())));
        });
        let wrong = with_password(ep.clone(), "yanlis");
        for _ in 0..8 {
            NodeRedDriver.try_again(&wrong).await;
            NodeRedDriver.health(&wrong).await.unwrap_err();
        }
        assert_eq!(count(&sim, SIGN_IN), 4, "{limit:?}");
        sim.device.with(|r| r.raw.clear());
        assert!(NodeRedDriver.health(&ep).await.is_ok(), "{limit:?}");
    }
}

#[tokio::test]
async fn trying_again_keeps_a_token_that_works() {
    let (sim, ep) = line().await;
    for _ in 0..12 {
        NodeRedDriver.try_again(&ep).await;
        NodeRedDriver.health(&ep).await.unwrap();
    }
    assert_eq!(count(&sim, SIGN_IN), 1);
    assert_eq!(sim.device.with(|r| r.live_tokens()), 1);
}

/// Node-RED does not refuse an ended token when guests may do something: it answers as if
/// there were none.
#[tokio::test]
async fn an_ended_token_is_noticed_behind_the_rights_of_guests() {
    let (sim, ep) = line().await;
    sim.device
        .with(|r| r.strangers = Some(vec!["settings.read".into()]));
    let before = NodeRedDriver.fingerprint(&ep).await.unwrap();
    sim.device
        .with(|r| r.wait(Duration::from_secs(8 * 24 * 3600)));
    assert_eq!(NodeRedDriver.fingerprint(&ep).await, Ok(before));
    assert_eq!(count(&sim, SIGN_IN), 2);
}

#[tokio::test]
async fn a_locked_account_is_left_alone() {
    for limit in [Limit::New, Limit::Old] {
        let (sim, ep) = line().await;
        sim.device.with(|r| r.limit = limit);
        // Six different wrong passwords, as if a person had tried.
        for n in 0..6 {
            let wrong = with_password(ep.clone(), &format!("try{n}"));
            NodeRedDriver.health(&wrong).await.unwrap_err();
        }
        let tries = count(&sim, SIGN_IN);
        for _ in 0..3 {
            let got = NodeRedDriver.health(&ep).await;
            assert!(matches!(&got, Err(DriverError::Protected(why)) if why.contains("locked")));
        }
        assert_eq!(count(&sim, SIGN_IN), tries + 1, "{limit:?}");
    }
}

#[tokio::test]
async fn an_ended_token_is_replaced_and_short_ones_do_not_flood() {
    let (sim, ep) = line().await;
    NodeRedDriver.health(&ep).await.unwrap();
    sim.device
        .with(|r| r.wait(Duration::from_secs(8 * 24 * 3600)));
    NodeRedDriver.health(&ep).await.unwrap();
    assert_eq!(count(&sim, SIGN_IN), 2);

    let (sim, ep) = line().await;
    sim.device.with(|r| r.token_life = 1);
    let mut refused = 0;
    for _ in 0..14 {
        sim.device.with(|r| r.wait(Duration::from_secs(2)));
        refused += usize::from(NodeRedDriver.identify(&ep).await.is_err());
    }
    assert_eq!((count(&sim, SIGN_IN), refused), (10, 4));
}

#[tokio::test]
async fn an_open_editor_never_sees_the_password() {
    let (sim, ep) = start(Runtime::default()).await;
    NodeRedDriver.health(&ep).await.unwrap();
    NodeRedDriver
        .capture(&ep, &Progress::silent())
        .await
        .unwrap();
    assert_eq!(count(&sim, SIGN_IN), 0);
    // Somebody removes the sign-in while the driver still holds a token.
    let (sim, ep) = line().await;
    NodeRedDriver.identify(&ep).await.unwrap();
    sim.device.with(|r| r.door = Door::Open);
    let before = sim.device.seen().len();
    NodeRedDriver.identify(&ep).await.unwrap();
    for seen in &sim.device.seen()[before..] {
        assert!(!seen.headers.contains_key("authorization"));
    }
}

#[tokio::test]
async fn where_guests_may_read_no_account_is_needed() {
    let (sim, ep) = line().await;
    sim.device.with(|r| r.strangers = Some(vec!["read".into()]));
    let guest = without_account(&ep);
    let report = NodeRedDriver.health(&guest).await.unwrap();
    assert_eq!(codes(&report), [""; 0]);
    NodeRedDriver.fingerprint(&guest).await.unwrap();
    let capture = NodeRedDriver.capture(&guest, &Progress::silent()).await;
    assert_eq!(capture.unwrap().artifacts.len(), 2);
    assert_eq!(count(&sim, SIGN_IN), 0);
}

#[tokio::test]
async fn what_cannot_be_entered_is_reported_and_not_worked_around() {
    let (sim, ep) = line().await;
    let got = NodeRedDriver.identify(&without_account(&ep)).await;
    assert_eq!(got, Err(DriverError::Auth));
    for door in [Door::Service, Door::FixedTokens] {
        sim.device.with(|r| r.door = door);
        let got = NodeRedDriver.identify(&ep).await;
        assert!(matches!(got, Err(DriverError::Protected(_))), "{door:?}");
    }
    assert_eq!(count(&sim, SIGN_IN), 0);
}

#[tokio::test]
async fn an_account_with_too_few_rights_is_protected() {
    let (sim, ep) = line().await;
    // May not ask for "read", which looks like a wrong password from outside.
    sim.device
        .with(|r| r.users[0].permissions = vec!["flows.read".into()]);
    assert_eq!(NodeRedDriver.identify(&ep).await, Err(DriverError::Auth));

    // Strangers may see the settings but not the program.
    let (sim, ep) = line().await;
    sim.device
        .with(|r| r.strangers = Some(vec!["settings.read".into()]));
    let guest = without_account(&ep);
    assert!(NodeRedDriver.identify(&guest).await.is_ok());
    let got = NodeRedDriver.fingerprint(&guest).await;
    assert!(matches!(&got, Err(DriverError::Protected(why)) if why.contains("/flows")));
    let got = NodeRedDriver.health(&guest).await;
    assert!(matches!(got, Err(DriverError::Protected(_))));
}

#[tokio::test]
async fn signing_out_ends_the_token() {
    let (sim, ep) = line().await;
    sign_out(&ep).await.unwrap();
    assert_eq!(sim.requests(), 0);
    NodeRedDriver.identify(&ep).await.unwrap();
    assert_eq!(sim.device.with(|r| r.live_tokens()), 1);
    sign_out(&ep).await.unwrap();
    assert_eq!(sim.device.with(|r| r.live_tokens()), 0);
    // The runtime has forgotten it, or has no accounts any more: nothing is left to end.
    NodeRedDriver.identify(&ep).await.unwrap();
    sim.device
        .with(|r| r.wait(Duration::from_secs(8 * 24 * 3600)));
    assert_eq!(sign_out(&ep).await, Ok(()));
    NodeRedDriver.identify(&ep).await.unwrap();
    sim.device.with(|r| r.door = Door::Open);
    assert_eq!(sign_out(&ep).await, Ok(()));
}
