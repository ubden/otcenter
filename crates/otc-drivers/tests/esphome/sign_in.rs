//! Keys that fit, do not fit, or are missing.

use otc_core::{Driver, DriverError};
use otc_drivers::esphome::{EsphomeDriver, Link};
use otc_sim::esphome::*;

use super::plant::*;

/// 32 bytes, but not those of the board.
const OTHER: &str = "AQIDBAUGBwgJCgsMDQ4PEBESExQVFhcYGRobHB0eHyA=";

#[tokio::test]
async fn with_a_key_everything_is_sealed() {
    let (_sim, ep) = boiler().await;
    let link = Link::open(&ep).await.unwrap();
    assert!(link.is_sealed());
    let (_sim, ep) = open_boiler().await;
    let link = Link::open(&ep).await.unwrap();
    assert!(!link.is_sealed());
}

#[tokio::test]
async fn a_wrong_key_is_tried_once() {
    let (sim, ep) = boiler().await;
    let wrong = with_key(&ep, OTHER);
    let error = EsphomeDriver.identify(&wrong).await.unwrap_err();
    assert_eq!(error, DriverError::Auth);
    let after = sim.requests();
    for error in &run_all(&wrong).await[..4] {
        assert_eq!(*error, Some(DriverError::Auth));
    }
    assert_eq!(sim.requests(), after, "the board was asked again");
    assert_eq!(sim.device.seen(), []);

    // A person asks for another attempt.
    EsphomeDriver.try_again(&wrong).await;
    assert!(EsphomeDriver.identify(&wrong).await.is_err());
    assert!(sim.requests() > after);
    // The right key is not touched by all this.
    assert!(EsphomeDriver.identify(&ep).await.is_ok());
}

#[tokio::test]
async fn a_missing_key_is_reported_and_not_worked_around() {
    let (sim, ep) = boiler().await;
    for error in &run_all(&with_key(&ep, "")).await[..4] {
        assert_eq!(*error, Some(DriverError::Auth));
    }
    assert_eq!(sim.device.seen(), []);
}

#[tokio::test]
async fn the_driver_never_falls_back_to_an_open_connection() {
    let (sim, ep) = open_boiler().await;
    let error = EsphomeDriver.identify(&with_key(&ep, OTHER)).await;
    assert!(
        matches!(error, Err(DriverError::Precondition(_))),
        "{error:?}"
    );
    assert_eq!(sim.device.seen(), []);
}

#[tokio::test]
async fn what_is_no_key_never_reaches_the_board() {
    let (sim, ep) = boiler().await;
    for text in [
        "gizli-parola",
        "AAAA",
        &"A".repeat(43),
        &format!("{}=", "A".repeat(43)),
    ] {
        for error in &run_all(&with_key(&ep, text)).await[..4] {
            let Some(DriverError::Precondition(words)) = error else {
                panic!("{error:?}");
            };
            assert!(!words.contains(text), "{words}");
        }
    }
    assert_eq!(sim.requests(), 0);
}

#[tokio::test]
async fn the_old_password_is_reported_as_protection() {
    let mut board = Board::boiler_room(None);
    board.old_password = true;
    let (sim, ep) = start(board).await;
    assert!(EsphomeDriver.identify(&ep).await.is_ok());
    let errors = run_all(&ep).await;
    assert!(matches!(errors[1], Some(DriverError::Protected(_))));
    assert!(matches!(errors[3], Some(DriverError::Protected(_))));
    // Neither a password nor a question that needs one.
    let seen = sim.device.seen();
    assert!(seen.iter().all(|(k, _)| [1, 5, 9].contains(k)), "{seen:?}");
}

#[tokio::test]
async fn no_error_shows_the_key() {
    let (_sim, ep) = boiler().await;
    let wrong = with_key(&ep, OTHER);
    let shown = format!("{:?} {wrong:?}", run_all(&wrong).await);
    assert!(!shown.contains(&OTHER[..10]), "{shown}");
}
