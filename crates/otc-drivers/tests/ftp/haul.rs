//! The data files of a panel, one by one.

use std::time::Instant;

use super::*;
use otc_drivers::ftp::{Again, Haul, Why};

const LIMIT: u64 = 1 << 20;

fn at(haul: &Haul, path: &str) -> usize {
    let files = haul.files();
    let found = files.iter().position(|f| f.path == path);
    found.unwrap_or_else(|| panic!("{path} is not in {files:?}"))
}

#[tokio::test]
async fn files_come_byte_for_byte_and_recipes_are_known_where_their_names_tell() {
    let (sim, ep) = panel("weintek").await;
    let mut haul = Haul::open(&ep, UNHURRIED).await.unwrap();
    let files = haul.files();
    let recipes: Vec<_> = files.iter().filter(|f| f.is_recipe).collect();
    assert_eq!(recipes.len(), 2);
    assert_eq!(files.len(), 4);
    for (i, file) in files.iter().enumerate() {
        let bytes = haul.fetch(i, LIMIT, false).await.unwrap().unwrap();
        let there = sim.device.state().files[&format!("/{}", file.path)].clone();
        assert_eq!(bytes, there.bytes);
        assert_eq!(file.size, Some(bytes.len() as u64));
        assert!(!file.date.is_empty());
    }
    assert!(haul.has_seen_place_of("recipe/old.rcp"));
    assert!(
        !haul.has_seen_place_of("usb1/x.csv"),
        "no folder of this driver"
    );
    assert_eq!(haul.close().await, []);
    let state = sim.device.state();
    assert_eq!((state.sessions, state.open), (1, 0));
}

#[tokio::test]
async fn names_that_differ_only_in_their_letters_are_two_files() {
    let (sim, ep) = panel("dop100").await;
    sim.device.edit_file("/RECIPE/A.csv", b"1");
    sim.device.edit_file("/RECIPE/a.csv", b"2");
    let mut haul = Haul::open(&ep, UNHURRIED).await.unwrap();
    let (big, small) = (at(&haul, "RECIPE/A.csv"), at(&haul, "RECIPE/a.csv"));
    assert_eq!(haul.fetch(big, LIMIT, false).await.unwrap().unwrap(), b"1");
    assert_eq!(
        haul.fetch(small, LIMIT, false).await.unwrap().unwrap(),
        b"2"
    );
    assert_eq!(haul.close().await, [(Why::Unknown, "/holiday.mp4".into())]);
}

#[tokio::test]
async fn a_file_that_is_written_meanwhile_is_noticed() {
    let (sim, ep) = panel("dop100").await;
    let path = "/ALARM/20261228.csv";
    sim.device.state().growing.insert(path.into());
    let mut haul = Haul::open(&ep, UNHURRIED).await.unwrap();
    let i = at(&haul, "ALARM/20261228.csv");
    assert_eq!(haul.fetch(i, LIMIT, false).await.unwrap(), None);
    // At the end of a log this is what happens all the time.
    let bytes = haul.fetch(i, LIMIT, true).await.unwrap().unwrap();
    assert_eq!(bytes, b"1,2\r\n\x55");
    assert_eq!(haul.look_again(&[i]).await.unwrap()[&i], Again::Changed);
    sim.device.state().growing.clear();
    // The list was taken before the last line was written.
    assert_eq!(haul.look_again(&[i]).await.unwrap()[&i], Again::Changed);
    assert_eq!(haul.look_again(&[i]).await.unwrap()[&i], Again::Same);
    assert!(haul.fetch(i, LIMIT, false).await.unwrap().is_some());
    let gaps = haul.close().await;
    assert!(gaps.iter().all(|(why, _)| *why == Why::Unknown), "{gaps:?}");
}

#[tokio::test]
async fn a_file_that_vanishes_is_no_fault() {
    for kind in ["dop100", "got2000"] {
        let (sim, ep) = panel(kind).await;
        let folder = if kind == "got2000" { "A:/" } else { "/" };
        let path = format!("{folder}old.csv");
        sim.device.edit_file(&path, b"1");
        sim.device.state().vanishing.insert(path);
        let mut haul = Haul::open(&ep, UNHURRIED).await.unwrap();
        let name = if kind == "got2000" {
            "A/old.csv"
        } else {
            "old.csv"
        };
        let i = at(&haul, name);
        assert_eq!(haul.fetch(i, LIMIT, true).await.unwrap(), None);
        assert_eq!(haul.look_again(&[i]).await.unwrap()[&i], Again::Gone);
        let gaps = haul.close().await;
        assert!(gaps.iter().all(|(why, _)| *why != Why::Refused), "{gaps:?}");
    }
}

#[tokio::test]
async fn what_stays_out_is_told_with_its_reason() {
    let (sim, ep) = panel("dop100").await;
    {
        let mut state = sim.device.state();
        state.closed.insert("/HMI-000".into());
        let line = "-rw-r--r--   1 root     root     0 Dec 28 12:00 a:b.csv";
        state.extra_lines.push(("/".into(), line.into()));
        state.extra_lines.push(("/".into(), "what is this?".into()));
    }
    let mut haul = Haul::open(&ep, UNHURRIED).await.unwrap();
    let i = at(&haul, "ALARM/20261228.csv");
    assert_eq!(haul.fetch(i, 3, true).await.unwrap(), None);
    // A line that nobody understands could be the file that seems to be missing.
    assert!(!haul.has_seen_place_of("ALARM/x.csv"));
    let gaps = haul.close().await;
    let whys: Vec<_> = gaps.iter().map(|(why, _)| *why).collect();
    use Why::*;
    assert_eq!(
        whys,
        [Refused, Unknown, Unknown, Unread, TooLarge],
        "{gaps:?}"
    );

    // Without its card the panel shows nothing at all, which is not an empty card.
    sim.device.state().closed.insert("/".into());
    let r = Haul::open(&ep, UNHURRIED).await.map(|_| ());
    assert!(matches!(r, Err(DriverError::Precondition(_))), "{r:?}");
    assert_eq!(sim.device.state().open, 0);
}

#[tokio::test]
async fn a_list_without_end_does_not_fill_the_memory() {
    let (sim, ep) = panel("dop100").await;
    {
        let mut state = sim.device.state();
        for folder in 0..6 {
            let folder = format!("/{folder}");
            for n in 0..30_000 {
                let line = format!("-rw-r--r-- 1 7 Dec 28 12:00 {n}.csv");
                state.extra_lines.push((folder.clone(), line));
            }
            state.folders.insert(folder);
        }
    }
    let haul = Haul::open(&ep, UNHURRIED).await.unwrap();
    assert!(haul.files().len() < 130_000, "{}", haul.files().len());
    // What was not looked at is not gone.
    assert!(!haul.has_seen_place_of("5/x.csv") || !haul.has_seen_place_of("0/x.csv"));
    let gaps = haul.close().await;
    assert!(
        gaps.iter().any(|(why, _)| *why == Why::TooLarge),
        "{gaps:?}"
    );
}

/// A few bytes, again and again, and never a pause that is long enough for a time-out.
const DRIP: Drip = Drip::of(1, Duration::from_millis(40));

fn drip(sim: &FtpSim, path: &str, how: Drip) {
    sim.device.edit_file(path, &[b'7'; 6000]);
    sim.device.state().dripping.insert(path.into(), how);
}

fn quick(time: u64, patience: u64) -> Limits {
    Limits {
        time: Duration::from_millis(time),
        patience: Duration::from_millis(patience),
    }
}

#[tokio::test]
async fn a_file_that_drips_is_given_up_and_the_others_come() {
    // Some servers say that the transfer broke off, others leave, and an old one has one place.
    for (takes_offence, places) in [(false, 3), (true, 3), (true, 1)] {
        let (sim, ep) = panel("dop100").await;
        drip(&sim, "/ALARM/00.csv", DRIP);
        {
            let mut state = sim.device.state();
            (state.takes_offence, state.places) = (takes_offence, places);
        }
        let mut haul = Haul::open(&ep, quick(60_000, 700)).await.unwrap();
        let (slow, good) = (at(&haul, "ALARM/00.csv"), at(&haul, "ALARM/20261228.csv"));
        let began = Instant::now();
        assert_eq!(haul.fetch(slow, LIMIT, true).await.unwrap(), None);
        let took = began.elapsed();
        assert!(took < Duration::from_secs(11), "{took:?}");
        assert_eq!((haul.slow(), haul.is_late()), (1, false));
        let bytes = haul.fetch(good, LIMIT, true).await.unwrap().unwrap();
        assert_eq!(bytes, b"1,2\r\n");
        let look = haul.look_again(&[slow, good]).await.unwrap();
        assert_eq!((look[&slow], look[&good]), (Again::Same, Again::Same));
        let gaps = haul.close().await;
        assert!(
            gaps.contains(&(Why::Slow, "/ALARM/00.csv".into())),
            "{gaps:?}"
        );
        let sessions = if takes_offence { 2 } else { 1 };
        let state = sim.device.state();
        assert_eq!((state.sessions, state.open), (sessions, 0));
        assert_eq!(state.sign_ins, sessions, "the password is known to be good");
        assert_eq!(state.harm, [""; 0]);
    }
}

#[tokio::test]
async fn a_file_that_begins_fast_and_then_drips_is_given_up_too() {
    let (sim, ep) = panel("dop100").await;
    let path = "/ALARM/00.csv";
    let how = Drip {
        at_once: 900_000,
        ..DRIP
    };
    drip(&sim, path, how);
    // On average this would be fast for a quarter of an hour.
    sim.device.edit_file(path, &[b'7'; 906_000]);
    let mut haul = Haul::open(&ep, quick(60_000, 700)).await.unwrap();
    let i = at(&haul, "ALARM/00.csv");
    let began = Instant::now();
    assert_eq!(haul.fetch(i, LIMIT, true).await.unwrap(), None);
    assert!(began.elapsed() < Duration::from_secs(12));
    assert_eq!(haul.slow(), 1);
    haul.close().await;
}

#[tokio::test]
async fn a_slow_panel_that_goes_on_is_waited_for() {
    let (sim, ep) = panel("dop100").await;
    let path = "/ALARM/00.csv";
    drip(&sim, path, Drip::of(200, Duration::from_millis(40)));
    // Takes longer than the patience, which also lets a busy computer stand still for a moment.
    sim.device.edit_file(path, &[b'7'; 12_000]);
    let mut haul = Haul::open(&ep, quick(60_000, 1500)).await.unwrap();
    let i = at(&haul, "ALARM/00.csv");
    let began = Instant::now();
    let bytes = haul.fetch(i, LIMIT, true).await.unwrap().unwrap();
    assert_eq!(bytes.len(), 12_000);
    assert!(began.elapsed() > Duration::from_millis(1500));
    haul.close().await;
}

#[tokio::test]
async fn the_end_of_the_time_ends_a_file_that_is_on_its_way() {
    let (sim, ep) = panel("dop100").await;
    drip(&sim, "/ALARM/00.csv", DRIP);
    let began = Instant::now();
    let mut haul = Haul::open(&ep, quick(3000, 60_000)).await.unwrap();
    let (slow, good) = (at(&haul, "ALARM/00.csv"), at(&haul, "ALARM/20261228.csv"));
    // It had most of the time for itself, so the next time would end the same way.
    assert_eq!(haul.fetch(slow, LIMIT, true).await.unwrap(), None);
    let took = began.elapsed();
    let round = Duration::from_millis(2500)..Duration::from_secs(14);
    assert!(round.contains(&took), "{took:?}");
    assert!(haul.is_late());
    assert_eq!(haul.fetch(good, LIMIT, true).await.unwrap(), None);
    // The last look at the folders is still possible.
    assert_eq!(haul.look_again(&[good]).await.unwrap()[&good], Again::Same);
    let gaps = haul.close().await;
    let gap = |why, name: &str| gaps.contains(&(why, name.into()));
    assert!(gap(Why::Slow, "/ALARM/00.csv"), "{gaps:?}");
    assert!(gap(Why::Late, "/ALARM/20261228.csv"), "{gaps:?}");
    assert!(!seen(&sim).contains(&"RETR 20261228.csv".to_owned()));

    // One that began late has had no real chance yet.
    let mut haul = Haul::open(&ep, quick(3000, 60_000)).await.unwrap();
    tokio::time::sleep(Duration::from_millis(2200)).await;
    assert_eq!(haul.fetch(slow, LIMIT, true).await.unwrap(), None);
    let gaps = haul.close().await;
    assert!(
        gaps.contains(&(Why::Late, "/ALARM/00.csv".into())),
        "{gaps:?}"
    );
    assert_eq!(sim.device.state().open, 0);
}

#[tokio::test]
async fn a_list_that_drips_does_not_hold_the_round() {
    let (sim, ep) = panel("dop100").await;
    sim.device.state().dripping.insert("/ALARM".into(), DRIP);
    let began = Instant::now();
    let r = Haul::open(&ep, quick(60_000, 700)).await.map(|_| ());
    let Err(DriverError::Io(text)) = r else {
        panic!("{r:?}");
    };
    assert!(text.contains("/ALARM"), "{text}");
    // And with more patience the end of the time comes first.
    let r = Haul::open(&ep, quick(1500, 60_000)).await.map(|_| ());
    assert_eq!(r, Err(DriverError::Timeout));
    assert!(began.elapsed() < Duration::from_secs(8));
}

#[tokio::test]
async fn a_refused_password_is_sent_once() {
    let (sim, mut ep) = panel("weintek").await;
    ep.credentials.as_mut().unwrap().password = "wrong for the haul".into();
    for _ in 0..3 {
        let r = Haul::open(&ep, UNHURRIED).await.map(|_| ());
        assert_eq!(r, Err(DriverError::Auth));
    }
    assert_eq!(sim.device.state().sign_ins, 1);
    HMI.try_again(&ep).await;
    assert_eq!(
        Haul::open(&ep, UNHURRIED).await.map(|_| ()),
        Err(DriverError::Auth)
    );
    assert_eq!(sim.device.state().sign_ins, 2);
}

#[test]
fn settings_are_checked_without_the_panel() {
    let ep = endpoint(21);
    assert!(Haul::check(&ep).is_err(), "the panel is not chosen");
    let ep = ep.with_option("panel", "got2000");
    assert!(Haul::check(&ep).is_ok());
    assert!(Haul::check(&ep.with_option("folder", "D:/")).is_err());
}
