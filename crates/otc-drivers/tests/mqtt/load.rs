//! The loader and a board that keeps the contract, from the offer to the confirmation.

use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use otc_core::{Driver, DriverError, Progress};
use otc_drivers::mqtt::{
    NodeDriver, Packet,
    load::{Failed, Loader, Offer, Order, Ready, Refusal, Running, Stopped, running},
    send,
};
use otc_sim::mqtt::*;

use super::{depot::*, plant::*};

pub async fn offer(
    plant: &Plant,
    loader: &Loader,
    order: &Order,
    board: &Running,
) -> Result<Ready, Stopped> {
    let offer = Offer {
        order,
        board,
        no_return_accepted: false,
        fetched: &|| plant.depot.fetched(),
    };
    loader.offer(&permit(), offer, &Progress::silent()).await
}

/// Everything right up to the restart.
pub async fn ready(plant: &Plant) -> Ready {
    let board = running(&plant.endpoint()).await.unwrap();
    let ready = offer(plant, &plant.loader(), &plant.order(), &board).await;
    ready.map_err(|e| format!("{e:?}")).unwrap()
}

/// What our side has published: topic, content and the retained flag.
fn commands(broker: &MqttBroker) -> Vec<(String, Vec<u8>, bool)> {
    let seen = ours(broker).into_iter();
    seen.filter_map(|s| match s {
        Seen::Publish {
            topic,
            payload,
            qos,
            retain,
            ..
        } => {
            assert_eq!(qos, 1);
            Some((topic, payload, retain))
        }
        _ => None,
    })
    .collect()
}

fn topics(broker: &MqttBroker) -> Vec<String> {
    commands(broker).into_iter().map(|c| c.0).collect()
}

#[tokio::test]
async fn a_program_is_loaded_step_by_step() {
    let plant = Plant::filling().await;
    let ep = plant.endpoint();
    let board = running(&ep).await.unwrap();
    assert_eq!((&*board.chip, board.revision), ("esp32s3", Some(2)));
    assert_eq!(board.mac, "34:85:18:00:11:22");
    assert_eq!((&*board.elf, board.confirmed), (&*"3f".repeat(32), true));

    let ready = ready(&plant).await;
    assert_eq!(topics(&plant.broker), ["otc/v1/dolum-1/cmd/load"]);
    assert_eq!(plant.runs(), ("1.4.0".into(), true, false));

    let restarted = ready.restart(&permit()).await.unwrap();
    restarted
        .finish(&permit(), &Progress::silent())
        .await
        .unwrap();
    assert_eq!(plant.runs(), ("1.5.0".into(), true, false));
    let print = NodeDriver.fingerprint(&ep).await.unwrap();
    assert_eq!(print.value, "4e".repeat(32));

    let sent = commands(&plant.broker);
    let place = |what: &str| format!("otc/v1/dolum-1/cmd/{what}");
    let all: Vec<_> = sent.iter().map(|c| c.0.clone()).collect();
    assert_eq!(all, ["load", "restart", "confirm"].map(place));
    for (topic, payload, retain) in sent {
        assert!(!retain && plant.broker.retained(&topic).is_none());
        // What the loader may send is closed to the monitor.
        let packet = Packet::Publish {
            topic,
            payload,
            qos: 1,
            retain: false,
        };
        let refused = send(&ep, packet).await;
        assert!(matches!(refused, Err(DriverError::Blocked(_))));
    }
    assert_eq!(commands(&plant.broker).len(), 3);
}

#[tokio::test]
async fn an_esp8266_needs_one_more_yes_and_no_confirmation() {
    let plant = Plant::new(NodeState::small()).await;
    let board = running(&plant.endpoint()).await.unwrap();
    let (loader, order) = (plant.loader(), plant.order());
    let refused = offer(&plant, &loader, &order, &board).await;
    assert_eq!(refused.err(), Some(Stopped::NoReturn));
    assert!(topics(&plant.broker).is_empty());

    let agreed = Offer {
        order: &order,
        board: &board,
        no_return_accepted: true,
        fetched: &|| plant.depot.fetched(),
    };
    let ready = loader.offer(&permit(), agreed, &Progress::silent()).await;
    let restarted = ready.unwrap().restart(&permit()).await.unwrap();
    let done = restarted.finish(&permit(), &Progress::silent()).await;
    assert_eq!(done, Ok(()));
    assert_eq!(plant.runs(), ("1.5.0".into(), true, false));
    let all = ["otc/v1/dolum-1/cmd/load", "otc/v1/dolum-1/cmd/restart"];
    assert_eq!(topics(&plant.broker), all);
}

#[tokio::test]
async fn whoever_lets_go_before_the_restart_has_changed_nothing() {
    let plant = Plant::filling().await;
    drop(ready(&plant).await);
    pause(300).await;
    assert_eq!(topics(&plant.broker), ["otc/v1/dolum-1/cmd/load"]);
    assert_eq!(plant.runs(), ("1.4.0".into(), true, false));
}

#[tokio::test]
async fn a_job_of_one_board_is_refused_by_another_and_an_old_one_by_its_own() {
    let plant = Plant::filling().await;
    let trust = plant.state(|s| s.trust.clone());
    let other = NodeState {
        trust,
        mac: "34:85:18:00:11:99",
        ..NodeState::filling()
    };
    let other = node(&plant.broker, "dolum-2", other).await;
    let restarted = ready(&plant).await.restart(&permit()).await.unwrap();
    let done = restarted.finish(&permit(), &Progress::silent()).await;
    assert_eq!(done, Ok(()));

    // The signed message itself, handed on by somebody who listened.
    let (_, message, _) = commands(&plant.broker).swap_remove(0);
    let refused = |board: &str, why: &str| {
        let place = format!("otc/v1/{board}/reply/");
        let word = format!(r#""why":"{why}""#);
        plant.broker.seen().iter().any(|s| {
            matches!(s, Seen::Publish { topic, payload, .. } if topic.starts_with(&place)
                && String::from_utf8_lossy(payload).contains(&word))
        })
    };
    for (board, why) in [("dolum-2", "device"), ("dolum-1", "replayed")] {
        let place = format!("otc/v1/{board}/cmd/load");
        plant.broker.publish(&place, message.clone(), false);
        until(|| refused(board, why)).await;
    }
    assert_eq!(other.state.lock().unwrap().taken, 0);
    assert_eq!(plant.depot.visits(), 1);

    // Our own loader does not even send a job to a board it was not made for.
    let ep = endpoint(&plant.broker, "dolum-2");
    let board = running(&ep).await.unwrap();
    let loader = Loader::new(&ep, &permit()).unwrap();
    let before = topics(&plant.broker).len();
    let blocked = offer(&plant, &loader, &plant.order(), &board).await;
    assert!(matches!(
        blocked.err(),
        Some(Stopped::Driver(DriverError::Blocked(_)))
    ));
    assert_eq!(topics(&plant.broker).len(), before);
}

#[tokio::test]
async fn two_loaders_at_the_same_time() {
    let state = NodeState::filling();
    let slow = Delivery::Pauses(Duration::from_millis(1500));
    let plant = Plant::with(state, file_for("esp32s3"), slow).await;
    let board = running(&plant.endpoint()).await.unwrap();
    let (loader, order) = (plant.loader(), plant.order());
    let mut later = plant.job();
    later.n = 43;
    let first = offer(&plant, &loader, &order, &board);
    let second = async {
        until(|| plant.depot.visits() == 1).await;
        offer(&plant, &loader, &plant.sign(later.clone()), &board).await
    };
    let (first, second) = tokio::join!(first, second);
    assert_eq!(second.err(), Some(Stopped::Refused(Refusal::Busy)));
    let first = first.map_err(|e| format!("{e:?}")).unwrap();

    // A load that waits for its restart gives way to a newer one.
    let shelf = Depot::start(plant.file.clone(), Delivery::Whole).await;
    plant.node.set(|s| {
        s.trust.as_mut().unwrap().certificate = shelf.certificate.clone();
    });
    later.url = shelf.url();
    let second = offer(&plant, &loader, &plant.sign(later), &board).await;
    let second = second.map_err(|e| format!("{e:?}")).unwrap();
    let lost = first.restart(&permit()).await;
    assert_eq!(lost.err(), Some(Stopped::Refused(Refusal::Load)));
    assert_eq!(plant.runs(), ("1.4.0".into(), true, false));
    let restarted = second.restart(&permit()).await.unwrap();
    let done = restarted.finish(&permit(), &Progress::silent()).await;
    assert_eq!(done, Ok(()));
}

#[tokio::test]
async fn a_permit_of_another_load_opens_nothing() {
    let plant = Plant::filling().await;
    let board = running(&plant.endpoint()).await.unwrap();
    let (loader, order) = (plant.loader(), plant.order());
    let fetched = || plant.depot.fetched();
    let with = |fetched| Offer {
        order: &order,
        board: &board,
        no_return_accepted: false,
        fetched,
    };
    let (other, quiet) = (permit_of("job-2"), Progress::silent());
    let blocked = |e: Option<Stopped>| matches!(e, Some(Stopped::Driver(DriverError::Blocked(_))));
    assert!(blocked(
        loader.offer(&other, with(&fetched), &quiet).await.err()
    ));
    assert!(topics(&plant.broker).is_empty());
    assert!(blocked(ready(&plant).await.restart(&other).await.err()));
    assert_eq!(topics(&plant.broker), ["otc/v1/dolum-1/cmd/load"]);
}

#[tokio::test]
async fn progress_is_shown_in_bytes() {
    let state = NodeState::filling();
    let slow = Delivery::Pauses(Duration::from_millis(2500));
    let plant = Plant::with(state, file_for("esp32s3"), slow).await;
    let steps = Arc::new(Mutex::new(Vec::new()));
    let noted = steps.clone();
    let progress = Progress::new(move |done, total, _| noted.lock().unwrap().push((done, total)));
    let board = running(&plant.endpoint()).await.unwrap();
    let order = plant.order();
    let what = Offer {
        order: &order,
        board: &board,
        no_return_accepted: false,
        fetched: &|| plant.depot.fetched(),
    };
    let ready = plant.loader().offer(&permit(), what, &progress).await;
    assert!(ready.is_ok());
    let steps = steps.lock().unwrap().clone();
    let size = plant.file.len() as u32;
    assert!(steps.len() >= 3 && steps.is_sorted(), "{steps:?}");
    assert!(steps.iter().all(|(_, total)| *total == size));
    assert_eq!(steps.last(), Some(&(size, size)));
}

#[test]
fn a_failure_after_the_restart_never_says_that_nothing_changed() {
    let after = [
        Failed::Driver(DriverError::Blocked("x".into())),
        Failed::OldProgram,
        Failed::OtherProgram,
        Failed::OtherBoard,
        Failed::Unconfirmed,
        Failed::NotConfirmed(Refusal::Load),
        Failed::Silent,
    ];
    for failed in after {
        let text = failed.text();
        assert!(!text.tr.contains("değişmedi"), "{failed:?}");
        assert!(!text.en.contains("has not changed"), "{failed:?}");
    }
}
