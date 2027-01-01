//! The backup file goes back in two halves, and whatever breaks, it is said what is left.

use std::time::Duration;

use otc_core::{
    Artifact, ArtifactClass, Capture, Condition, Driver, DriverError, DriverResult, Endpoint,
    Identity, MaintenancePermit, PermitGates, Progress, Proof, Writer,
};
use otc_drivers::siemens_web::{SiemensWebDriver, SiemensWebWriter};
use otc_sim::siemens_web::{Accident, Family, State};
use tokio::{task::JoinHandle, time::sleep};

use super::plant::*;

const WRITER: &str = "devreye-alma";
const RESTORE: &str = "Plc.RestoreBackup";

fn permit() -> MaintenancePermit {
    MaintenancePermit::issue(PermitGates {
        job_id: "j".into(),
        device_id: "d".into(),
        typed_name_matches: true,
        safety_acknowledged: true,
        current_state_saved: true,
        identity_matches: true,
        no_safety_program: true,
    })
    .unwrap()
}

fn backup(bytes: Vec<u8>) -> Capture {
    Capture {
        identity: Identity::default(),
        artifacts: vec![Artifact::new(
            "cpu.s7pbkp",
            ArtifactClass::DeviceImage,
            bytes,
        )],
        included: vec![ArtifactClass::DeviceImage],
        missing: vec![],
        restorable: true,
    }
}

async fn write(ep: &Endpoint, backup: &Capture) -> DriverResult<()> {
    let progress = Progress::silent();
    SiemensWebWriter
        .restore(ep, backup, &permit(), &progress)
        .await
}

/// A CPU in STOP whose program is another one than in the backup, and the account that may
/// write. Its time limits are short, so that nobody has to wait for minutes.
async fn changed(family: Family, version: u8) -> (Line, Endpoint, Capture) {
    let rights = ["read_diagnostics", "backup_plc", "restore_plc"];
    let mut cpu = cpu(family, version).with_user(WRITER, PASSWORD, &rights);
    let old = cpu.pack();
    cpu.edit_limit();
    cpu.mode = "stop".into();
    let line = start(cpu).await;
    let ep = with_account(&hurried(&line.ep, 250), WRITER, PASSWORD);
    (line, ep, backup(old))
}

const NEW: &[u8] = b"limit := 1;";

fn holds_new(line: &Line) -> bool {
    line.state().block("FB10") == Some(NEW)
}

fn holds_old(line: &Line) -> bool {
    line.state().block("FB10") == Some(b"FB10")
}

/// Uploads that the CPU has seen as a whole.
fn uploads(line: &Line) -> usize {
    let is_upload = |s: &&otc_sim::http::Seen| s.method == "POST" && s.path == "/api/ticket";
    line.seen().iter().filter(is_upload).count()
}

/// The promise of a writer about these errors.
fn says_nothing_written(e: &DriverError) -> bool {
    matches!(
        e,
        DriverError::Precondition(_)
            | DriverError::Blocked(_)
            | DriverError::Unsupported(_)
            | DriverError::Protected(_)
            | DriverError::Unreachable(_)
            | DriverError::Auth
    )
}

/// Does something as soon as the CPU was erased.
fn once_erased(line: &Line, then: impl FnOnce(&Line) + Send + 'static) -> JoinHandle<()> {
    let line = line.clone();
    tokio::spawn(async move {
        while line.state().formats == 0 {
            sleep(Duration::from_millis(5)).await;
        }
        then(&line);
    })
}

#[tokio::test]
async fn the_older_program_comes_back() {
    for (family, version) in [
        (Family::S71500, 30),
        (Family::S71500, 41),
        (Family::S71500, 42),
        (Family::G2, 41),
        (Family::G2, 42),
    ] {
        let (line, ep, old) = changed(family, version).await;
        assert!(holds_new(&line));
        write(&ep, &old).await.unwrap();
        assert!(holds_old(&line), "{family:?} {version}");
        let state = line.state();
        assert_eq!((state.formats, state.activations), (1, 1));
        // Nobody has started or stopped the machine.
        assert_eq!(state.mode, "stop");
        drop(state);
        assert_eq!((line.count(RESTORE), uploads(&line)), (2, 2));
        line.assert_tidy();
    }
}

#[tokio::test]
async fn the_checksums_are_the_ones_of_the_backup() {
    let (line, ep, old) = changed(Family::S71500, 42).await;
    assert_eq!(SiemensWebWriter.proof(), Proof::Checksum);
    let changed = SiemensWebDriver.fingerprint(&line.ep).await.unwrap();
    write(&ep, &old).await.unwrap();
    let restored = SiemensWebDriver.fingerprint(&line.ep).await.unwrap();
    assert_ne!(changed, restored);
    let fresh = start(cpu(Family::S71500, 42)).await;
    let day_of_backup = SiemensWebDriver.fingerprint(&fresh.ep).await.unwrap();
    assert_eq!(restored, day_of_backup);
}

#[tokio::test]
async fn nothing_is_touched_when_something_is_missing() {
    type Change = fn(&mut State);
    let run: Change = |s| s.mode = "run".into();
    let no_right: Change = |s| s.users.iter_mut().for_each(|u| u.rights.truncate(2));
    let locked: Change = |s| s.is_write_protected = true;
    for (family, version, change, words) in [
        (Family::S71500, 42, run, "not in STOP"),
        (Family::S71500, 42, no_right, "restore_plc"),
        (Family::S71500, 42, locked, "write-protected"),
        (Family::S71500, 42, |s| fails(s, 3), "busy"),
        (Family::S71500, 42, |s| fails(s, 4), "no free"),
        (Family::S71500, 42, |s| fails(s, 1000), "making a backup"),
        (Family::S71500, 42, |s| fails(s, 1001), "put back"),
        (Family::S71500, 42, |s| fails(s, 1003), "IPv4"),
        (Family::S71500, 42, |s| fails(s, 1004), "only in STOP"),
        (Family::S71500, 42, |s| fails(s, 1005), "password"),
        (Family::S71500, 29, |_| {}, "V3.0"),
        (Family::S71200, 45, |_| {}, "V3.0"),
        (Family::Redundant, 42, |_| {}, "redundant"),
    ] as [(Family, u8, Change, &str); 13]
    {
        let (line, ep, old) = changed(family, version).await;
        line.change(|s| change(s));
        let error = write(&ep, &old).await.unwrap_err();
        assert!(error.to_string().contains(words), "{words}: {error}");
        assert!(says_nothing_written(&error), "{error:?}");
        assert!(holds_new(&line));
        assert_eq!((line.state().formats, uploads(&line)), (0, 0));
        line.assert_tidy();
    }
}

fn fails(s: &mut State, code: i64) {
    s.failing.insert(RESTORE.into(), vec![code]);
}

#[tokio::test]
async fn a_failsafe_cpu_an_ipv6_address_and_a_wrong_password_end_early() {
    let rights = ["read_diagnostics", "backup_plc", "restore_plc"];
    let state = cpu(Family::S71500, 42).failsafe();
    let mut state = state.with_user(WRITER, PASSWORD, &rights);
    let old = backup(state.pack());
    state.mode = "stop".into();
    let line = start(state).await;
    let ep = with_account(&line.ep, WRITER, PASSWORD);
    let error = write(&ep, &old).await.unwrap_err();
    assert!(matches!(error, DriverError::Unsupported(_)), "{error:?}");

    for host in ["::1", "[fe80::1]"] {
        let ep = Endpoint {
            host: host.into(),
            ..ep.clone()
        };
        let error = write(&ep, &old).await.unwrap_err();
        assert!(error.to_string().contains("IPv4"), "{error}");
    }

    let (line, ep, old) = changed(Family::S71500, 42).await;
    let wrong = with_account(&ep, WRITER, "yanlış");
    let error = write(&wrong, &old).await.unwrap_err();
    assert!(says_nothing_written(&error), "{error:?}");
    assert_eq!((line.count(RESTORE), line.state().formats), (0, 0));
}

#[tokio::test]
async fn a_file_that_the_cpu_does_not_know_is_refused_before_anything_is_erased() {
    let (line, ep, mut old) = changed(Family::S71500, 42).await;
    old.artifacts[0].bytes[1000] ^= 1;
    let error = write(&ep, &old).await.unwrap_err();
    assert!(error.to_string().contains("failed_invalid"), "{error}");
    assert!(says_nothing_written(&error), "{error:?}");
    assert!(holds_new(&line));
    line.assert_tidy();

    for bytes in [vec![], b"x".to_vec()] {
        let is_empty = bytes.is_empty();
        let before = uploads(&line);
        let error = write(&ep, &backup(bytes)).await.unwrap_err();
        assert!(says_nothing_written(&error), "{error:?}");
        assert_eq!(uploads(&line) > before, !is_empty);
    }
    let mut other = old;
    other.artifacts[0].path = "OB1.mc7".into();
    let error = write(&ep, &other).await.unwrap_err();
    assert!(error.to_string().contains("no backup of a CPU"), "{error}");
}

#[tokio::test]
async fn a_first_upload_that_gets_lost_changes_nothing() {
    for trouble in [Trouble::LostUploads(1), Trouble::BrokenUploads(1)] {
        let (line, ep, old) = changed(Family::S71500, 42).await;
        line.trouble(trouble);
        let error = write(&ep, &old).await.unwrap_err();
        assert!(says_nothing_written(&error), "{trouble:?}: {error:?}");
        assert!(holds_new(&line));
        assert_eq!(line.state().formats, 0);
        line.assert_tidy();
        // The next attempt is not kept out by what was left.
        write(&ep, &old).await.unwrap();
        assert!(holds_old(&line));
    }
}

#[tokio::test]
async fn the_cpu_may_break_the_first_upload_off() {
    let (line, ep, old) = changed(Family::S71500, 42).await;
    line.trouble(Trouble::HeadOnly);
    write(&ep, &old).await.unwrap();
    assert!(holds_old(&line));
    assert_eq!((line.state().formats, uploads(&line)), (1, 1));
    line.assert_tidy();
}

#[tokio::test]
async fn an_empty_cpu_is_not_given_up_at_the_first_trouble() {
    for trouble in [Trouble::LostUploads(2), Trouble::BrokenUploads(2)] {
        let (line, ep, old) = changed(Family::S71500, 42).await;
        let then = once_erased(&line, move |line| line.trouble(trouble));
        write(&ep, &old).await.unwrap();
        then.await.unwrap();
        assert!(holds_old(&line), "{trouble:?}");
        assert_eq!(line.state().formats, 1);
        line.assert_tidy();
    }
}

#[tokio::test]
async fn what_was_cut_off_goes_on_later() {
    let (line, ep, old) = changed(Family::S71500, 42).await;
    let then = once_erased(&line, |line| line.trouble(Trouble::LostUploads(99)));
    let error = write(&ep, &old).await.unwrap_err();
    then.await.unwrap();
    // Nobody may read this as "nothing happened".
    assert!(!says_nothing_written(&error), "{error:?}");
    assert!(error.to_string().contains("no program now"), "{error}");
    assert!(line.state().waits_for_project);

    // The look of the monitoring says it as well, even without an account.
    for ep in [line.ep.clone(), without_account(&line.ep)] {
        let report = SiemensWebDriver.health(&ep).await.unwrap();
        assert_eq!(report.condition, Condition::Fault);
        assert_eq!(codes(&report), ["restore_open"]);
    }
    assert!(SiemensWebWriter.is_waiting(&ep).await.unwrap());

    line.trouble(Trouble::None);
    write(&ep, &old).await.unwrap();
    assert!(holds_old(&line));
    {
        let state = line.state();
        assert_eq!((state.formats, state.activations), (1, 1));
    }
    assert!(!SiemensWebWriter.is_waiting(&ep).await.unwrap());
    line.assert_tidy();
}

#[tokio::test]
async fn a_password_never_goes_to_another_certificate() {
    let (line, ep, old) = changed(Family::S71500, 42).await;
    let then = once_erased(&line, |line| drop(line.renew_certificate()));
    let error = write(&ep, &old).await.unwrap_err();
    then.await.unwrap();
    assert!(!says_nothing_written(&error), "{error:?}");
    let text = error.to_string();
    assert!(text.contains("another certificate"), "{text}");
    let sha256 = text.split("SHA-256 is ").nth(1).unwrap();
    let sha256 = sha256.split('.').next().unwrap();
    let sign_ins = line.count("Api.Login");
    assert_eq!((sign_ins, line.state().formats), (1, 1));

    // A person has compared it and entered it.
    let ep = ep.with_option("tls_sha256", sha256);
    write(&ep, &old).await.unwrap();
    assert!(holds_old(&line));
}

#[tokio::test]
async fn a_cpu_that_stays_silent_is_never_called_restored() {
    // After the first restart, and after the second.
    for at in [0, 1] {
        let (line, ep, old) = changed(Family::S71500, 42).await;
        let hour = Duration::from_secs(3600);
        if at == 0 {
            line.change(|s| s.restart_takes = hour);
        }
        let then = once_erased(&line, move |line| line.change(|s| s.restart_takes = hour));
        let error = write(&ep, &old).await.unwrap_err();
        then.await.unwrap();
        assert!(!says_nothing_written(&error), "{error:?}");
        assert!(error.to_string().contains("not answer"), "{error}");
        assert_eq!(line.state().activations, at);
    }
}

/// Whoever reads the message must not look for a wrong address, or load a CPU that is whole.
#[tokio::test]
async fn a_network_that_goes_away_first_leaves_open_whether_the_cpu_was_erased() {
    let (line, ep, old) = changed(Family::S71500, 42).await;
    line.trouble(Trouble::GoneWithUpload);
    let error = write(&ep, &old).await.unwrap_err();
    assert!(!says_nothing_written(&error), "{error:?}");
    let text = error.to_string();
    assert!(
        text.contains("not known whether the CPU was erased"),
        "{text}"
    );
    assert!(holds_new(&line));
    assert_eq!(line.state().formats, 0);
}

#[tokio::test]
async fn a_network_that_goes_away_later_leaves_open_whether_the_program_is_there() {
    let (line, ep, old) = changed(Family::S71500, 42).await;
    let then = once_erased(&line, |line| line.trouble(Trouble::GoneWithUpload));
    let error = write(&ep, &old).await.unwrap_err();
    then.await.unwrap();
    assert!(!says_nothing_written(&error), "{error:?}");
    let text = error.to_string();
    assert!(
        text.contains("not known whether it has the program"),
        "{text}"
    );
    assert_eq!(line.state().formats, 1);
}

#[tokio::test]
async fn an_error_of_the_second_half_says_that_there_is_no_program() {
    let (line, ep, old) = changed(Family::S71500, 42).await;
    let then = once_erased(&line, |line| {
        line.change(|s| s.accident = Accident::Fails("failed_invalid"));
    });
    // One refusal is followed by another attempt.
    write(&ep, &old).await.unwrap();
    then.await.unwrap();
    assert!(holds_old(&line));

    // The password of the account is not the one of before: it is not tried again and again.
    let (line, ep, old) = changed(Family::S71500, 42).await;
    let then = once_erased(&line, |line| {
        line.change(|s| s.users[0].password = "başka".into());
    });
    let error = write(&ep, &old).await.unwrap_err();
    then.await.unwrap();
    assert!(error.to_string().contains("no program now"), "{error}");
    assert_eq!(line.count("Api.Login"), 2);
}
