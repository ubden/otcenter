//! Host key, passwords and keys.

use otc_core::{Condition, Driver, DriverError, Severity};
use otc_drivers::raspberry::{RaspberryDriver, forget_refusal};
use otc_sim::raspberry::{RaspberryModel, Received};
use russh::keys::{
    PrivateKey,
    ssh_key::{LineEnding, private::Ed25519Keypair},
};

use crate::{PASSWORD, sign_with, start};

#[tokio::test]
async fn an_unconfirmed_computer_gets_no_password() {
    let (sim, mut ep) = start(RaspberryModel::Pi4).await;
    let print = sim.device.host_key();
    assert!(print.starts_with("SHA256:") && print.len() == 50);
    ep.options.clear();

    let Err(DriverError::Precondition(why)) = RaspberryDriver.identify(&ep).await else {
        panic!("connected without a confirmed key");
    };
    assert!(why.contains(&print));
    let report = RaspberryDriver.health(&ep).await.unwrap();
    assert_eq!(report.condition, Condition::Warning);
    assert_eq!(report.diagnostics[0].code, "ssh.host_key_unknown");
    assert!(report.diagnostics[0].text.tr.contains(&print));
    assert!(report.diagnostics[0].text.en.contains(&print));
    assert_eq!(sim.device.state().received, []);

    // What the message named is what has to be entered.
    let ep = ep.with_option("host_key", print);
    assert!(RaspberryDriver.identify(&ep).await.is_ok());
}

#[tokio::test]
async fn a_changed_key_is_an_error_of_its_own() {
    let (sim, ep) = start(RaspberryModel::Pi4).await;
    let known = sim.device.host_key();
    sim.device.state().host_seed = 2;
    let seen = sim.device.host_key();
    assert_ne!(known, seen);

    let Err(DriverError::Protected(why)) = RaspberryDriver.identify(&ep).await else {
        panic!("connected to another computer");
    };
    assert!(why.contains("changed") && why.contains(&known) && why.contains(&seen));
    let report = RaspberryDriver.health(&ep).await.unwrap();
    assert_eq!(report.diagnostics[0].code, "ssh.host_key_changed");
    // Nobody looked behind the door.
    assert!(report.leaves_open("linux.disk./") && report.leaves_open("pi.undervoltage"));
    assert_eq!(report.diagnostics[0].severity, Severity::Fault);
    assert_eq!(sim.device.state().received, []);

    // It was no refusal: with the old key back everything goes on.
    sim.device.state().host_seed = 1;
    assert!(RaspberryDriver.identify(&ep).await.is_ok());
}

#[tokio::test]
async fn a_refused_password_is_tried_once() {
    let (sim, ep) = start(RaspberryModel::Pi4).await;
    let wrong = sign_with(ep.clone(), "not-the-password");
    for _ in 0..3 {
        assert_eq!(
            RaspberryDriver.identify(&wrong).await,
            Err(DriverError::Auth)
        );
        assert_eq!(RaspberryDriver.health(&wrong).await, Err(DriverError::Auth));
        assert!(RaspberryDriver.read_io(&wrong, &[]).await.is_err());
    }
    assert_eq!(sim.device.sign_ins(), 1);

    // Only a person who asks for it starts another attempt.
    forget_refusal(&wrong).await.unwrap();
    assert!(RaspberryDriver.identify(&wrong).await.is_err());
    assert_eq!(sim.device.sign_ins(), 2);
    // Other credentials are another matter.
    assert!(RaspberryDriver.identify(&ep).await.is_ok());
    assert_eq!(sim.device.sign_ins(), 3);
}

#[tokio::test]
async fn at_the_same_time_a_wrong_password_is_still_tried_once() {
    let (sim, ep) = start(RaspberryModel::Pi4).await;
    let wrong = sign_with(ep, "not-the-password-either");
    let d = RaspberryDriver;
    let _ = tokio::join!(d.identify(&wrong), d.health(&wrong), d.read_io(&wrong, &[]));
    assert_eq!(sim.device.sign_ins(), 1);
}

#[tokio::test]
async fn a_refusal_without_another_way_counts_as_one() {
    let (sim, ep) = start(RaspberryModel::Pi4).await;
    sim.device.state().one_attempt = true;
    let wrong = sign_with(ep, "wrong-for-the-last-time");
    for _ in 0..3 {
        assert_eq!(
            RaspberryDriver.identify(&wrong).await,
            Err(DriverError::Auth)
        );
    }
    assert_eq!(sim.device.sign_ins(), 1);
}

#[tokio::test]
async fn without_credentials_nothing_is_tried() {
    let (sim, mut ep) = start(RaspberryModel::Pi4).await;
    ep.credentials = None;
    assert_eq!(RaspberryDriver.identify(&ep).await, Err(DriverError::Auth));
    let ep = sign_with(ep, "");
    assert_eq!(RaspberryDriver.identify(&ep).await, Err(DriverError::Auth));
    assert_eq!(sim.device.state().received, []);
}

#[tokio::test]
async fn a_key_signs_in_and_another_does_not() {
    let (sim, ep) = start(RaspberryModel::Pi4).await;
    let pair = |seed| Ed25519Keypair::from_seed(&[seed; 32]);
    let text = |seed| {
        let key = PrivateKey::from(pair(seed));
        key.to_openssh(LineEnding::LF).unwrap().to_string()
    };
    {
        let mut state = sim.device.state();
        state.key = Some(pair(9).public.0);
        state.password = None;
    }
    let right = sign_with(ep.clone(), &text(9));
    assert!(RaspberryDriver.identify(&right).await.is_ok());
    let wrong = sign_with(ep.clone(), &text(10));
    assert_eq!(
        RaspberryDriver.identify(&wrong).await,
        Err(DriverError::Auth)
    );

    // A password where only keys are taken: told, and not repeated.
    let before = sim.device.sign_ins();
    for _ in 0..2 {
        let Err(DriverError::Protected(why)) = RaspberryDriver.identify(&ep).await else {
            panic!("signed in with a password");
        };
        assert!(why.contains("key"));
    }
    assert!(sim.device.sign_ins() <= before + 1);
}

#[tokio::test]
async fn secrets_stay_out_of_errors_and_debug_output() {
    let (sim, ep) = start(RaspberryModel::Pi4).await;
    let secret = "very-secret-words";
    let wrong = sign_with(ep.clone(), secret);
    let error = RaspberryDriver.identify(&wrong).await.unwrap_err();
    assert!(!format!("{error} {error:?} {wrong:?}").contains(secret));
    let broken = format!("-----BEGIN OPENSSH PRIVATE KEY-----\n{secret}\n");
    let error = RaspberryDriver
        .identify(&sign_with(ep.clone(), &broken))
        .await
        .unwrap_err();
    assert!(matches!(error, DriverError::Precondition(_)));
    assert!(!format!("{error} {error:?}").contains(secret));
    let id = RaspberryDriver.identify(&ep).await.unwrap();
    assert!(!format!("{id:?}").contains(PASSWORD));
    assert!(
        sim.device
            .state()
            .received
            .iter()
            .any(|r| matches!(r, Received::SignIn { accepted: true, .. }))
    );
}
