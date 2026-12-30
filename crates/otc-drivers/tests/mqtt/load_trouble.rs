//! Loads that go wrong: at the gates, at the board, on the way and after the restart.

use std::time::Duration;

use otc_core::{DriverError, Progress};
use otc_drivers::mqtt::{
    Why,
    load::{Failed, Loader, Offer, Refusal, Restarted, Running, Stopped, running},
};
use otc_sim::{Behavior, mqtt::*};

use super::{
    depot::*,
    load::{offer, ready},
    plant::*,
};

fn hasty(plant: &Plant) -> Loader {
    plant.loader().with_patience(haste())
}

/// The program of the board has not changed and nobody claims otherwise.
fn is_untouched(plant: &Plant, stopped: &Stopped) {
    assert_eq!(plant.runs().0, "1.4.0", "{stopped:?}");
    let text = stopped.text();
    assert!(text.tr.ends_with("Kartta çalışan program değişmedi."));
    assert!(
        text.en
            .ends_with("The program in the board has not changed.")
    );
}

async fn stopped(plant: &Plant, board: &Running) -> Stopped {
    let answer = offer(plant, &hasty(plant), &plant.order(), board).await;
    let stopped = answer.err().unwrap();
    is_untouched(plant, &stopped);
    stopped
}

/// The board has been told to restart, by a loader that does not wait long.
async fn restarted(plant: &Plant) -> Restarted {
    let board = running(&plant.endpoint()).await.unwrap();
    let ready = offer(plant, &hasty(plant), &plant.order(), &board).await;
    let ready = ready.map_err(|e| format!("{e:?}")).unwrap();
    ready.restart(&permit()).await.unwrap()
}

async fn finish(restarted: Restarted) -> Result<(), Failed> {
    restarted.finish(&permit(), &Progress::silent()).await
}

#[tokio::test]
async fn every_reason_of_the_contract_has_its_own_words() {
    let plant = Plant::filling().await;
    let board = running(&plant.endpoint()).await.unwrap();
    let mut texts = Vec::new();
    for (why, refusal) in [
        ("signature", Refusal::Signature),
        ("device", Refusal::Device),
        ("chip", Refusal::Chip),
        ("version", Refusal::Version),
        ("expired", Refusal::Expired),
        ("replayed", Refusal::Replayed),
        ("size", Refusal::Size),
        ("space", Refusal::Space),
        ("hash", Refusal::Hash),
        ("download", Refusal::Download),
        ("busy", Refusal::Busy),
        ("load", Refusal::Load),
        ("storage", Refusal::Storage),
        ("moonphase", Refusal::Unknown),
    ] {
        plant.node.set(|s| s.loading = LoadTrouble::Refuses(why));
        let stopped = stopped(&plant, &board).await;
        assert_eq!(stopped, Stopped::Refused(refusal), "{why}");
        let text = stopped.text();
        assert!(!text.en.contains("moonphase"));
        assert!(!texts.contains(&text.en) && !texts.contains(&text.tr));
        texts.extend([text.tr, text.en]);
    }
    assert_eq!(plant.depot.visits(), 0);
}

#[tokio::test]
async fn a_board_that_is_not_as_the_gates_saw_it_gets_no_job() {
    let mut plant = Plant::filling().await;
    let seen = running(&plant.endpoint()).await.unwrap();
    let with = |change: fn(&mut Running)| {
        let mut board = seen.clone();
        change(&mut board);
        board
    };
    for (board, why) in [
        (
            with(|b| b.mac.replace_range(15.., "99")),
            Stopped::OtherBoard,
        ),
        (with(|b| b.chip = "esp32".into()), Stopped::OtherChip),
        (with(|b| b.elf = "77".repeat(32)), Stopped::ProgramChanged),
        (with(|b| b.elf = "4e".repeat(32)), Stopped::SameProgram),
    ] {
        assert_eq!(stopped(&plant, &board).await, why);
    }

    let start = plant.state(NodeState::clone);
    let changes: [(Change, Stopped); 3] = [
        (|s| s.confirmed = false, Stopped::OnTrial),
        (|s| s.elf = String::new(), Stopped::Unreadable),
        (|s| s.trouble = NodeTrouble::Version2, Stopped::Unreadable),
    ];
    for (change, why) in changes {
        plant.node.set(change);
        pause(300).await;
        assert_eq!(stopped(&plant, &seen).await, why);
        plant.node.set(|s| *s = start.clone());
    }

    // The job is right, but a spare board with the same name has taken the place.
    let order = plant.order();
    let changes: [(Change, Stopped); 2] = [
        (|s| s.mac = "34:85:18:00:11:99", Stopped::OtherBoard),
        (|s| s.mac = "ESP_001122", Stopped::Unreadable),
    ];
    for (change, why) in changes {
        plant.node.set(change);
        pause(300).await;
        let answer = offer(&plant, &hasty(&plant), &order, &seen).await;
        assert_eq!(answer.err(), Some(why));
        plant.node.set(|s| *s = start.clone());
    }

    let mut late = plant.job();
    late.until = in_seconds(-1);
    let answer = offer(&plant, &hasty(&plant), &plant.sign(late), &seen).await;
    assert_eq!(answer.err(), Some(Stopped::TooLate));

    plant.node.unplug();
    let gone = || plant.broker.retained("otc/v1/dolum-1/status").unwrap();
    until(|| String::from_utf8(gone()).unwrap().contains("false")).await;
    assert_eq!(stopped(&plant, &seen).await, Stopped::Offline);
    assert!(published(&plant.broker).is_empty(), "nothing was ever sent");
}

#[tokio::test]
async fn a_board_that_breaks_the_contract_before_the_restart() {
    for (trouble, why) in [
        (LoadTrouble::ForeignId, Stopped::NoAnswer),
        (LoadTrouble::Stalls, Stopped::Stalled),
        (LoadTrouble::Pretends, Stopped::NotFetched),
    ] {
        let plant = Plant::filling().await;
        let board = running(&plant.endpoint()).await.unwrap();
        plant.node.set(|s| s.loading = trouble);
        assert_eq!(stopped(&plant, &board).await, why);
        assert_eq!(published(&plant.broker).len(), 1, "only the offer");
    }
    let plant = Plant::filling().await;
    let board = running(&plant.endpoint()).await.unwrap();
    plant.node.set(|s| s.trouble = NodeTrouble::Mute);
    assert_eq!(stopped(&plant, &board).await, Stopped::NoAnswer);
}

#[tokio::test]
async fn a_file_that_arrives_wrong_is_never_started() {
    for (delivery, why) in [
        (Delivery::Damaged, Refusal::Hash),
        (Delivery::Short, Refusal::Size),
        (Delivery::BreaksOff, Refusal::Download),
    ] {
        let plant = Plant::with(NodeState::filling(), file_for("esp32s3"), delivery).await;
        let board = running(&plant.endpoint()).await.unwrap();
        assert_eq!(stopped(&plant, &board).await, Stopped::Refused(why));
    }
}

#[tokio::test]
async fn a_board_that_does_not_come_back_as_it_should() {
    let short = Duration::from_millis(800);
    let long = Duration::from_secs(20);
    for (trouble, trial, why) in [
        (LoadTrouble::StaysAway, long, Failed::Silent),
        (LoadTrouble::FallsBack, long, Failed::OldProgram),
        // Nobody could confirm the new program, so the board has given it up.
        (LoadTrouble::Deaf, short, Failed::OldProgram),
        (LoadTrouble::Deaf, long, Failed::Unconfirmed),
        (
            LoadTrouble::Disowns,
            long,
            Failed::NotConfirmed(Refusal::Load),
        ),
        (
            LoadTrouble::Forgets,
            long,
            Failed::NotConfirmed(Refusal::Storage),
        ),
    ] {
        let state = NodeState::filling();
        let file = file_for("esp32s3");
        let plant = Plant::on_trial(state, file, Delivery::Whole, trial).await;
        // This one takes the job and has forgotten its number afterwards.
        let later = trouble == LoadTrouble::Forgets;
        plant
            .node
            .set(|s| s.loading = if later { LoadTrouble::None } else { trouble });
        let restarted = restarted(&plant).await;
        plant.node.set(|s| s.loading = trouble);
        assert_eq!(finish(restarted).await, Err(why), "{trouble:?}");
        assert!(!(plant.runs().0 == "1.5.0" && plant.runs().1));
    }
}

/// Somebody floods the board with wrong words, and it has no time for the right one.
#[tokio::test]
async fn a_board_that_is_busy_is_asked_again_to_confirm() {
    let plant = Plant::filling().await;
    let restarted = ready(&plant).await.restart(&permit()).await.unwrap();
    plant.node.set(|s| s.loading = LoadTrouble::Flooded);
    let relief = async {
        let confirmations = || {
            let sent = published(&plant.broker).into_iter();
            sent.filter(|(topic, _)| topic.ends_with("/cmd/confirm"))
                .count()
        };
        until(|| confirmations() >= 2).await;
        assert!(!plant.runs().1);
        plant.node.set(|s| s.loading = LoadTrouble::None);
    };
    let (done, ()) = tokio::join!(finish(restarted), relief);
    assert_eq!(done, Ok(()));
}

/// The order would be of no use to us, but to somebody who sets back the clock of the board.
#[tokio::test]
async fn after_the_time_of_the_job_the_order_is_not_even_sent() {
    let plant = Plant::filling().await;
    let board = running(&plant.endpoint()).await.unwrap();
    let mut job = plant.job();
    job.until = in_seconds(3);
    let order = plant.sign(job);
    let ready = offer(&plant, &plant.loader(), &order, &board).await;
    let ready = ready.map_err(|e| format!("{e:?}")).unwrap();
    pause(3100).await;
    let stopped = ready.restart(&permit()).await.err().unwrap();
    assert_eq!(stopped, Stopped::TooLate);
    is_untouched(&plant, &stopped);
    assert!(orders(&plant).is_empty());
}

/// What was sent to the board as `cmd/restart`.
fn orders(plant: &Plant) -> Vec<String> {
    let sent = published(&plant.broker).into_iter();
    sent.filter(|(topic, _)| topic.ends_with("/cmd/restart"))
        .map(|(_, payload)| payload)
        .collect()
}

/// Somebody else in the network answers instead of the board.
fn forge(plant: &Plant, order: &str, why: &str) {
    let order: serde_json::Value = serde_json::from_str(order).unwrap();
    let id = order["id"].as_str().unwrap();
    let reply = serde_json::json!({ "v": 1, "id": id, "state": "refused", "why": why });
    let topic = format!("otc/v1/dolum-1/reply/{id}");
    plant.broker.publish(&topic, reply.to_string(), false);
}

#[tokio::test]
async fn a_board_that_is_busy_is_asked_again_to_restart() {
    let plant = Plant::filling().await;
    let ready = ready(&plant).await;
    plant.node.set(|s| s.loading = LoadTrouble::Swamped);
    let relief = async {
        until(|| orders(&plant).len() == 1).await;
        pause(100).await;
        assert_eq!(plant.runs().0, "1.4.0");
        plant.node.set(|s| s.loading = LoadTrouble::None);
    };
    let permit = permit();
    let (restarted, ()) = tokio::join!(ready.restart(&permit), relief);
    assert_eq!(finish(restarted.unwrap()).await, Ok(()));
    let orders = orders(&plant);
    assert_eq!(orders.len(), 2);
    assert_eq!(orders[0], orders[1]);
}

/// The order is known to everybody in the network now, and the board still has the program.
#[tokio::test]
async fn a_board_that_never_took_the_order_is_not_called_unchanged() {
    for forged in [None, Some("load"), Some("expired")] {
        let plant = Plant::filling().await;
        let board = running(&plant.endpoint()).await.unwrap();
        let ready = offer(&plant, &hasty(&plant), &plant.order(), &board).await;
        plant.node.set(|s| s.loading = LoadTrouble::Swamped);
        let lie = async {
            until(|| orders(&plant).len() == 1).await;
            if let Some(why) = forged {
                forge(&plant, &orders(&plant)[0], why);
            }
        };
        let permit = permit();
        let (restarted, ()) = tokio::join!(ready.ok().unwrap().restart(&permit), lie);
        let failed = finish(restarted.unwrap()).await.unwrap_err();
        let Failed::NotTaken { minutes } = failed else {
            panic!("{failed:?}");
        };
        assert!((1..=60).contains(&minutes), "{minutes}");
        let text = failed.text();
        assert!(text.tr.contains(&format!("{minutes} dakika")));
        assert!(text.en.contains(&format!("{minutes} minutes")));

        // It is true: whoever has recorded the order can still use it.
        assert_eq!(plant.runs().0, "1.4.0");
        plant.node.set(|s| s.loading = LoadTrouble::None);
        let topic = "otc/v1/dolum-1/cmd/restart";
        plant
            .broker
            .publish(topic, orders(&plant)[0].clone(), false);
        until(|| plant.runs().0 == "1.5.0").await;
    }
}

#[tokio::test]
async fn an_order_that_is_held_back_is_not_forgotten() {
    for blinks in [false, true] {
        let plant = Plant::filling().await;
        let board = running(&plant.endpoint()).await.unwrap();
        let ready = offer(&plant, &hasty(&plant), &plant.order(), &board).await;
        plant.node.set(|s| s.trouble = NodeTrouble::Mute);
        let restarted = ready.ok().unwrap().restart(&permit()).await.unwrap();
        // Losing the connection is no restart: what waits in the board goes on waiting.
        if blinks {
            let status = "otc/v1/dolum-1/status";
            let was = plant.broker.retained(status).unwrap();
            let gone = r#"{"v":1,"online":false}"#;
            plant.broker.publish(status, gone, true);
            plant.broker.publish(status, was, true);
        }
        let failed = finish(restarted).await.unwrap_err();
        assert!(matches!(failed, Failed::NotTaken { .. }), "{failed:?}");
    }
}

/// A refusal costs its writer nothing. The board itself follows the order a moment later.
#[tokio::test]
async fn a_refusal_is_not_believed_when_the_board_restarts() {
    let plant = Plant::filling().await;
    let ready = ready(&plant).await;
    plant.node.set(|s| s.trouble = NodeTrouble::Mute);
    let lie = async {
        until(|| orders(&plant).len() == 1).await;
        pause(100).await;
        let order = orders(&plant)[0].clone();
        forge(&plant, &order, "load");
        pause(100).await;
        plant.node.set(|s| s.trouble = NodeTrouble::None);
        let topic = "otc/v1/dolum-1/cmd/restart";
        plant.broker.publish(topic, order, false);
    };
    let permit = permit();
    let (restarted, ()) = tokio::join!(ready.restart(&permit), lie);
    assert_eq!(finish(restarted.unwrap()).await, Ok(()));
}

/// But the refusal of a board that has nothing to start is the end, and nothing has changed.
#[tokio::test]
async fn a_board_that_has_lost_the_program_refuses_for_good() {
    let mut plant = Plant::filling().await;
    let ready = ready(&plant).await;
    plant.node.unplug();
    let says = |word: &str| {
        let status = plant.broker.retained("otc/v1/dolum-1/status").unwrap();
        String::from_utf8(status).unwrap().contains(word)
    };
    until(|| says(r#""online":false"#)).await;
    plant.node.plug_in();
    until(|| says(r#""online":true"#)).await;
    let stopped = ready.restart(&permit()).await.err().unwrap();
    assert_eq!(stopped, Stopped::Refused(Refusal::Load));
    is_untouched(&plant, &stopped);
    assert_eq!(orders(&plant).len(), 1);
}

#[tokio::test]
async fn a_board_that_had_nothing_to_start_runs_the_old_program() {
    let plant = Plant::filling().await;
    let board = running(&plant.endpoint()).await.unwrap();
    plant.node.set(|s| s.loading = LoadTrouble::Pretends);
    let order = plant.order();
    let deceived = Offer {
        order: &order,
        board: &board,
        no_return_accepted: false,
        fetched: &|| true,
    };
    let quiet = Progress::silent();
    let ready = plant.loader().offer(&permit(), deceived, &quiet).await;
    let restarted = ready.unwrap().restart(&permit()).await.unwrap();
    assert_eq!(finish(restarted).await, Err(Failed::OldProgram));
}

#[tokio::test]
async fn another_program_or_another_board_after_the_restart() {
    // The file holds another program than the job says.
    let mut other = next_program();
    other.elf = "77".repeat(32);
    let file = program_file("esp32s3", (0, 99), &other, 1000);
    let plant = Plant::with(NodeState::filling(), file, Delivery::Whole).await;
    let done = finish(restarted(&plant).await).await;
    assert_eq!(done, Err(Failed::OtherProgram));
    assert!(!plant.runs().1, "it was not confirmed");

    let plant = Plant::filling().await;
    let restarted = restarted(&plant).await;
    plant.node.set(|s| s.mac = "34:85:18:00:11:99");
    assert_eq!(finish(restarted).await, Err(Failed::OtherBoard));
    assert!(!plant.runs().1);
}

#[tokio::test]
async fn the_program_or_the_board_changes_between_the_offer_and_the_restart() {
    let changes: [(Change, Stopped); 2] = [
        (|s| s.elf = "77".repeat(32), Stopped::ProgramChanged),
        (|s| s.mac = "34:85:18:00:11:99", Stopped::OtherBoard),
    ];
    for (change, why) in changes {
        let plant = Plant::filling().await;
        let ready = ready(&plant).await;
        plant.node.set(change);
        pause(300).await;
        let stopped = ready.restart(&permit()).await.err();
        assert_eq!(stopped, Some(why));
        assert_eq!(published(&plant.broker).len(), 1);
    }
}

#[tokio::test]
async fn a_broker_that_is_lost_before_the_restart_stops_the_load() {
    let slow = Delivery::Pauses(Duration::from_millis(1500));
    let plant = Plant::with(NodeState::filling(), file_for("esp32s3"), slow).await;
    let board = running(&plant.endpoint()).await.unwrap();
    let cut = async {
        until(|| plant.depot.visits() == 1).await;
        plant.broker.set_behavior(Behavior::Refusing);
        plant.broker.cut_connections();
    };
    let (stopped, ()) = tokio::join!(stopped(&plant, &board), cut);
    assert!(matches!(stopped, Stopped::Broker(_)), "{stopped:?}");
    let again = self::stopped(&plant, &board).await;
    // Closed at once, which is not the same as silence.
    let closed = matches!(&again, Stopped::Broker(t) if t.why != Why::Silent);
    assert!(closed, "{again:?}");
}

#[tokio::test]
async fn a_broker_that_is_away_during_the_restart_is_waited_for() {
    let plant = Plant::filling().await;
    let restarted = ready(&plant).await.restart(&permit()).await.unwrap();
    plant.broker.set_behavior(Behavior::Refusing);
    plant.broker.cut_connections();
    let back = async {
        pause(1500).await;
        plant.broker.set_behavior(Behavior::Normal);
    };
    let (done, ()) = tokio::join!(finish(restarted), back);
    assert_eq!(done, Ok(()));
    assert_eq!(plant.runs(), ("1.5.0".into(), true, false));
}

#[tokio::test]
async fn a_broker_that_never_comes_back_leaves_it_open_what_runs() {
    let plant = Plant::filling().await;
    let restarted = restarted(&plant).await;
    plant.broker.set_behavior(Behavior::Refusing);
    plant.broker.cut_connections();
    let failed = finish(restarted).await.unwrap_err();
    assert!(matches!(failed, Failed::Broker(_)), "{failed:?}");
    let text = failed.text();
    assert!(text.tr.contains("bilinmiyor") && text.en.contains("Nobody knows"));
}

#[tokio::test]
async fn a_refused_account_is_reported_and_not_tried_again() {
    let plant = Plant::filling().await;
    let board = running(&plant.endpoint()).await.unwrap();
    let closed = broker(Rules {
        accounts: vec![("otcenter".into(), "dogru".into())],
        ..Rules::default()
    })
    .await;
    let ep = login(&endpoint(&closed, "dolum-1"), "otcenter", "yanlis");
    let loader = Loader::new(&ep, &permit()).unwrap();
    let answer = offer(&plant, &loader, &plant.order(), &board).await;
    let stopped = answer.err().unwrap();
    let refused = |s: &Stopped| matches!(s, Stopped::Broker(t) if t.why == Why::Refused);
    assert!(refused(&stopped), "{stopped:?}");
    assert!(!format!("{stopped:?} {:?}", stopped.text()).contains("yanlis"));
    assert_eq!(sign_ins(&closed), 1);
}

#[tokio::test]
async fn an_account_that_may_not_read_the_board() {
    let plant = Plant::filling().await;
    let board = running(&plant.endpoint()).await.unwrap();
    let closed = broker(Rules {
        closed: vec!["otc/v1/dolum-1/reply/+".into()],
        ..Rules::default()
    })
    .await;
    let loader = Loader::new(&endpoint(&closed, "dolum-1"), &permit()).unwrap();
    let answer = offer(&plant, &loader, &plant.order(), &board).await;
    assert!(matches!(
        answer.err(),
        Some(Stopped::Driver(DriverError::Protected(_)))
    ));
    assert!(published(&closed).is_empty());
}
