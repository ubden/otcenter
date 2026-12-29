//! Basic for the first generation, digest for the later ones.

use otc_core::{Driver, DriverError, Endpoint};
use otc_drivers::shelly::ShellyDriver;
use otc_sim::shelly::*;

use super::plant::*;
use crate::{
    common::endpoint,
    raw::{Speaker, http},
};

#[tokio::test]
async fn the_right_password_opens_both_generations() {
    for (sim, ep) in [fan().await, lamp().await] {
        assert_eq!(run_all(&ep).await, [None, None, None, None]);
        assert!(sign_ins(&sim) > 0);
    }
}

#[tokio::test]
async fn the_later_generations_never_see_the_password() {
    let (sim, ep) = fan().await;
    assert_eq!(run_all(&ep).await[0], None);
    let shown = format!("{:?}", sim.device.seen());
    assert!(
        shown.contains("Digest") && !shown.contains("gizli"),
        "{shown}"
    );
}

#[tokio::test]
async fn a_wrong_password_is_tried_once() {
    for (sim, ep) in [fan().await, lamp().await] {
        let wrong = with_account(&ep, "", "gizli-ama-yanlis");
        for _ in 0..2 {
            for error in run_all(&wrong).await {
                assert_eq!(error, Some(DriverError::Auth));
            }
        }
        assert_eq!(sign_ins(&sim), 1);
        // Who it is, a device tells without a password.
        assert!(ShellyDriver.identify(&wrong).await.is_ok());

        // A person asks for another attempt.
        ShellyDriver.try_again(&wrong).await;
        assert!(ShellyDriver.health(&wrong).await.is_err());
        assert_eq!(sign_ins(&sim), 2);
        assert!(ShellyDriver.health(&ep).await.is_ok());
    }
}

#[tokio::test]
async fn a_missing_password_is_reported() {
    for (sim, ep) in [fan().await, lamp().await] {
        let without = Endpoint {
            credentials: None,
            ..ep.clone()
        };
        for ep in [without, with_account(&ep, "admin", "")] {
            assert!(ShellyDriver.identify(&ep).await.is_ok());
            for error in run_all(&ep).await {
                assert_eq!(error, Some(DriverError::Auth));
            }
        }
        assert_eq!(sign_ins(&sim), 0);
    }
}

#[tokio::test]
async fn a_device_without_a_password_does_not_get_ours() {
    for device in [Device::fan_relay, Device::old_lamp] {
        let (sim, ep) = start(device(None)).await;
        assert_eq!(run_all(&ep).await, [None, None, None, None]);
        assert_eq!(sign_ins(&sim), 0);
    }
}

#[tokio::test]
async fn the_first_generation_can_have_another_user_name() {
    let (sim, ep) = lamp().await;
    sim.device.with(|d| d.user = "bakim".into());
    assert!(
        ShellyDriver
            .health(&with_account(&ep, " bakim ", PASSWORD))
            .await
            .is_ok()
    );
    let error = ShellyDriver.health(&ep).await.unwrap_err();
    assert_eq!(error, DriverError::Auth);
}

#[tokio::test]
async fn several_jobs_at_once_do_not_disturb_each_other() {
    let (_sim, ep) = fan().await;
    let (a, b, c) = tokio::join!(
        ShellyDriver.health(&ep),
        ShellyDriver.read_io(&ep, &[]),
        ShellyDriver.fingerprint(&ep),
    );
    assert!(a.is_ok() && b.is_ok() && c.is_ok());
}

#[tokio::test]
async fn a_device_that_takes_no_sign_ins_for_now_says_nothing_about_the_password() {
    let (sim, ep) = fan().await;
    for trouble in [Trouble::Busy, Trouble::Forgetful] {
        sim.device.with(|d| d.trouble = trouble);
        for error in run_all(&ep).await {
            assert!(
                matches!(error, Some(DriverError::Precondition(_))),
                "{error:?}"
            );
        }
    }
    sim.device.with(|d| d.trouble = Trouble::None);
    assert!(ShellyDriver.health(&ep).await.is_ok());
}

#[tokio::test]
async fn weak_or_unknown_ways_to_sign_in_are_not_used() {
    let (sim, ep) = fan().await;
    for trouble in [Trouble::OldDigest, Trouble::OnlyHttps] {
        sim.device.with(|d| d.trouble = trouble);
        for error in run_all(&ep).await {
            assert!(
                matches!(error, Some(DriverError::Unsupported(_))),
                "{error:?}"
            );
        }
    }
    assert_eq!(sign_ins(&sim), 0);
}

#[tokio::test]
async fn others_who_ask_for_a_password_do_not_get_it() {
    let basic = "401 Unauthorized\r\nWWW-Authenticate: Basic realm=\"PLC\"";
    let other = Speaker::new(&http(basic, "")).await;
    let ep = with_account(&endpoint(other.port), "", PASSWORD);
    for error in run_all(&ep).await {
        assert!(matches!(error, Some(DriverError::Protocol(_))), "{error:?}");
    }
    assert!(!other.heard_text().to_lowercase().contains("authorization"));
}

/// The first generation gets to see the password itself, so it has to ask for just that.
#[tokio::test]
async fn the_readable_password_is_sent_only_when_asked_for_in_that_way() {
    for header in [
        "",
        "\r\nWWW-Authenticate: Digest realm=\"x\", nonce=\"y\"",
        "\r\nWWW-Authenticate: Bearer",
        "\r\nWWW-Authenticate: Bas",
    ] {
        let (sim, ep) = lamp().await;
        let raw = http(&format!("401 Unauthorized{header}"), "");
        sim.device.with(|d| d.raw.insert("/status".into(), raw));
        let error = ShellyDriver.health(&ep).await.unwrap_err();
        assert!(matches!(error, DriverError::Protocol(_)), "{error:?}");
        assert_eq!(sign_ins(&sim), 0, "{header}");
    }
}
