use otc_drivers::ftp::{SCHNEIDER as MODICON, WEINTEK};

use super::*;

fn paths(capture: &Capture) -> Vec<&str> {
    let mut paths: Vec<_> = capture.artifacts.iter().map(|a| a.path.as_str()).collect();
    paths.sort_unstable();
    paths
}

/// Everything that arrived is what the device holds.
fn same_bytes(capture: &Capture, sim: &FtpSim) {
    let state = sim.device.state();
    for a in &capture.artifacts {
        let on_device = [format!("/{}", a.path), a.path.replacen("A/", "A:/", 1)];
        let file = on_device.iter().find_map(|path| state.files.get(path));
        assert!(file.unwrap().bytes == a.bytes, "{}", a.path);
    }
}

fn is_missing(capture: &Capture, words: &str) -> bool {
    capture.missing.iter().any(|t| t.en.contains(words))
}

#[tokio::test]
async fn a_modicon_gives_its_application_and_never_its_keys() {
    let (sim, ep) = modicon().await;
    let backup = capture(&SCHNEIDER, &ep).await.unwrap();
    assert_eq!(
        paths(&backup),
        [
            "sys/OS/Version.ini",
            "usr/App/Application.app",
            "usr/App/Application.crc",
            "usr/App/Application.map",
            "usr/App/Archive.prj",
            "usr/App/settings.conf",
            "usr/Cfg/Machine.cfg",
            "usr/Log/line 1/shift.log",
            "usr/Rcp/bread.rcp",
            "usr/Syslog/PlcLog.txt",
        ]
    );
    same_bytes(&backup, &sim);
    assert!(!backup.restorable);
    let class = |name: &str| {
        let found = backup.artifacts.iter().find(|a| a.path.ends_with(name));
        found.unwrap().class
    };
    assert_eq!(class("Application.app"), ArtifactClass::CompiledApplication);
    assert_eq!(class("Archive.prj"), ArtifactClass::EditableSource);
    assert_eq!(class("bread.rcp"), ArtifactClass::Recipes);
    assert_eq!(class("shift.log"), ArtifactClass::History);
    assert_eq!(backup.included.len(), 5);
    assert_eq!(
        backup.identity.extra["version_ini"],
        "[Version]\nFw=5.1.9.34"
    );
    assert!(
        is_missing(&backup, "Application.err"),
        "{:?}",
        backup.missing
    );
    assert!(!is_missing(&backup, "source project"));
    assert!(seen(&sim).iter().all(|line| !line.contains("pki")));
    assert_eq!(sim.device.state().sessions, 1);
}

#[tokio::test]
async fn a_missing_source_project_is_said() {
    let (sim, ep) = plain_modicon().await;
    sim.device.state().files.remove("/usr/App/Archive.prj");
    let backup = capture(&SCHNEIDER, &ep).await.unwrap();
    assert!(is_missing(
        &backup,
        "The source project is not in the device"
    ));
    assert!(
        backup
            .missing
            .iter()
            .any(|t| t.tr.contains("Kaynak proje cihazda yok"))
    );
    assert!(!backup.included.contains(&ArtifactClass::EditableSource));
    // An M262 has no Version.ini, and nobody hides that the folder was not found.
    assert!(is_missing(&backup, "/sys/OS (550"), "{:?}", backup.missing);

    sim.device.state().files.remove("/usr/App/Application.crc");
    let backup = capture(&SCHNEIDER, &ep).await.unwrap();
    assert!(is_missing(
        &backup,
        "Without it the application cannot be restored"
    ));

    sim.device.state().files.remove("/usr/App/Application.app");
    let r = capture(&SCHNEIDER, &ep).await;
    assert!(matches!(r, Err(DriverError::Unsupported(_))), "{r:?}");
}

#[tokio::test]
async fn an_omron_gives_the_backup_that_lies_on_its_card() {
    let (sim, ep) = start(FtpDevice::nj501()).await;
    let backup = capture(&QUICK_OMRON, &ep).await.unwrap();
    assert_eq!(
        paths(&backup),
        [
            "MEMCARD1/AutoloadCommand.ini",
            "MEMCARD1/NJBackup.dat",
            "MEMCARD1/RestoreCommand.ini",
        ]
    );
    same_bytes(&backup, &sim);
    assert_eq!(backup.included, [ArtifactClass::DeviceImage]);
    assert!(!backup.restorable);
    assert!(is_missing(&backup, "Dec 20 22:00"), "its age is shown");
    assert!(is_missing(&backup, "safety units"));
    assert!(is_missing(&backup, "may be protected"));
    assert_eq!(
        count(&sim, "LIST"),
        3,
        "before, after the wait and at the end"
    );

    let ep = ep.with_option("folder", "/MEMCARD1/old");
    let backup = capture(&QUICK_OMRON, &ep).await.unwrap();
    assert_eq!(paths(&backup), ["MEMCARD1/old/NJBackup.dat"]);

    let rename = |from: &str, to: &str| {
        let mut state = sim.device.state();
        let file = state.files.remove(from).unwrap();
        state.files.insert(to.into(), file);
    };
    let mut old = "/MEMCARD1/old/NJBackup.dat";
    for new in ["/MEMCARD1/old/NXBackup.dat", "/MEMCARD1/old/Backup.dat"] {
        rename(old, new);
        let backup = capture(&QUICK_OMRON, &ep).await.unwrap();
        assert_eq!(paths(&backup), [&new[1..]]);
        old = new;
    }
}

#[tokio::test]
async fn a_backup_that_is_being_written_is_not_taken() {
    let (sim, ep) = start(FtpDevice::nj501()).await;
    let growing = "/MEMCARD1/NJBackup.dat".to_owned();
    sim.device.state().growing.insert(growing);
    let r = capture(&QUICK_OMRON, &ep).await;
    assert!(
        matches!(&r, Err(DriverError::Precondition(text)) if text.contains("being written")),
        "{r:?}"
    );
    assert_eq!(count(&sim, "RETR"), 0);
    assert_eq!(count(&sim, "QUIT"), 1);
}

#[tokio::test]
async fn a_card_without_a_backup_is_no_fault_and_starts_none() {
    let (sim, ep) = start(FtpDevice::nj501()).await;
    sim.device.state().files.clear();
    let r = capture(&QUICK_OMRON, &ep).await;
    assert!(
        matches!(&r, Err(DriverError::Precondition(text)) if text.contains("no card")),
        "{r:?}"
    );
    let r = QUICK_OMRON.fingerprint(&ep).await;
    assert!(matches!(r, Err(DriverError::Unsupported(_))), "{r:?}");
    assert_eq!(sim.device.state().harm, [""; 0]);
}

#[tokio::test]
async fn panels_give_data_and_say_that_the_project_is_missing() {
    for (kind, wanted) in [
        (
            "got2000",
            &["A/alarm/LOG00001.CSV", "A/snapshot/snap0001.bmp"][..],
        ),
        (
            "weintek",
            &[
                "datalog/temperature/20261228.dtl",
                "eventlog/EL_20261228.evt",
                "recipe/recipe.rcp",
                "recipe/recipe_a.rcp",
            ],
        ),
        ("dop100", &["ALARM/20261228.csv", "HMI-000/screen.bmp"]),
    ] {
        let (sim, ep) = panel(kind).await;
        let backup = capture(&HMI, &ep).await.unwrap();
        assert_eq!(paths(&backup), wanted);
        same_bytes(&backup, &sim);
        assert!(!backup.restorable);
        assert!(is_missing(&backup, "The project of the panel"), "{kind}");
        assert_eq!(is_missing(&backup, "last minute"), kind == "weintek");
        let r = HMI.fingerprint(&ep).await;
        assert!(matches!(r, Err(DriverError::Unsupported(_))), "{r:?}");
    }
    let (_sim, ep) = panel("got2000").await;
    let ep = ep.with_option("folder", "A:/snapshot");
    let backup = capture(&HMI, &ep).await.unwrap();
    assert_eq!(paths(&backup), ["A/snapshot/snap0001.bmp"]);
}

#[tokio::test]
async fn the_fingerprint_moves_only_for_the_edited_part() {
    let (sim, ep) = modicon().await;
    let first = SCHNEIDER.fingerprint(&ep).await.unwrap();
    assert_eq!(first.confidence, Confidence::Hint);
    assert_eq!(first, SCHNEIDER.fingerprint(&ep).await.unwrap());

    // Neither a log nor a recipe belongs to the program.
    sim.device.edit_file("/usr/Log/line 1/shift.log", b"new");
    sim.device.edit_file("/usr/Rcp/bread.rcp", b"t=200");
    assert_eq!(first, SCHNEIDER.fingerprint(&ep).await.unwrap());

    // Same size, same minute: only the content tells.
    let crc = "/usr/App/Application.crc";
    sim.device.state().files.get_mut(crc).unwrap().bytes[0] ^= 1;
    let second = SCHNEIDER.fingerprint(&ep).await.unwrap();
    assert_eq!(moved(&first, &second), ["Application.crc"]);
    assert_ne!(first.value, second.value);

    let len = sim.device.state().files["/usr/App/Application.app"]
        .bytes
        .len();
    sim.device
        .edit_file("/usr/App/Application.app", &vec![7; len]);
    let third = SCHNEIDER.fingerprint(&ep).await.unwrap();
    assert_eq!(moved(&second, &third), ["Application.app"]);

    let (sim, ep) = start(FtpDevice::nj501()).await;
    let first = QUICK_OMRON.fingerprint(&ep).await.unwrap();
    sim.device.edit_file("/MEMCARD1/photo.jpg", b"x");
    assert_eq!(first, QUICK_OMRON.fingerprint(&ep).await.unwrap());
    sim.device.edit_file("/MEMCARD1/NJBackup.dat", b"x");
    let second = QUICK_OMRON.fingerprint(&ep).await.unwrap();
    assert_eq!(moved(&first, &second), ["NJBackup.dat"]);
    assert_eq!(
        count(&sim, "RETR"),
        0,
        "a backup is not read to look for changes"
    );
}

fn moved<'a>(old: &Fingerprint, new: &'a Fingerprint) -> Vec<&'a str> {
    let changed = new
        .parts
        .iter()
        .filter(|(k, v)| old.parts.get(*k) != Some(v));
    changed.map(|(k, _)| k.as_str()).collect()
}

#[tokio::test]
async fn every_form_of_list_leads_to_the_same_files() {
    let (sim, ep) = modicon().await;
    let first = capture(&SCHNEIDER, &ep).await.unwrap();
    sim.device.state().list_form = ListForm::Dos;
    let second = capture(&SCHNEIDER, &ep).await.unwrap();
    assert_eq!(paths(&first), paths(&second));

    // Without sizes and kinds in the list, each file is asked for its size. A folder has
    // none, so it stays out, and that is said.
    sim.device.state().list_form = ListForm::Other;
    let third = capture(&SCHNEIDER, &ep).await.unwrap();
    same_bytes(&third, &sim);
    assert!(paths(&third).contains(&"usr/App/Application.app"));
    assert!(is_missing(&third, "/usr/Log/line 1"), "{:?}", third.missing);

    // No size, no way to know that a file is complete.
    sim.device.state().knows_size = false;
    let r = capture(&SCHNEIDER, &ep).await;
    assert!(matches!(r, Err(DriverError::Unsupported(_))), "{r:?}");
    assert_eq!(sim.device.state().harm, [""; 0]);
}

#[tokio::test]
async fn a_single_odd_line_is_reported_and_the_rest_is_read() {
    let (sim, ep) = modicon().await;
    let odd = ("/usr/App".to_owned(), "?? Archive2.prj".to_owned());
    sim.device.state().extra_lines.push(odd);
    let backup = capture(&SCHNEIDER, &ep).await.unwrap();
    assert!(is_missing(&backup, "?? Archive2.prj"));
    assert!(paths(&backup).contains(&"usr/App/Application.app"));
}

#[tokio::test]
async fn a_backup_has_limits() {
    const FEW: FtpDriver = FtpDriver(&[Profile {
        most_files: 4,
        ..MODICON
    }]);
    let (_sim, ep) = modicon().await;
    let backup = capture(&FEW, &ep).await.unwrap();
    assert_eq!(backup.artifacts.len(), 4);
    assert!(
        paths(&backup).contains(&"usr/App/Application.app"),
        "the program comes first"
    );
    assert!(is_missing(&backup, "too large"));

    const SMALL: FtpDriver = FtpDriver(&[Profile {
        most_bytes: 200,
        ..WEINTEK
    }]);
    let (sim, ep) = start(FtpDevice::weintek()).await;
    let backup = capture(&SMALL, &ep).await.unwrap();
    assert!(!paths(&backup).contains(&"datalog/temperature/20261228.dtl"));
    assert!(is_missing(&backup, "20261228.dtl"));
    assert!(
        !seen(&sim).contains(&"RETR 20261228.dtl".to_owned()),
        "not even begun"
    );

    const SHORT: FtpDriver = FtpDriver(&[Profile {
        longest: Duration::ZERO,
        ..WEINTEK
    }]);
    let r = capture(&SHORT, &ep).await;
    assert!(matches!(r, Err(DriverError::Io(_))), "{r:?}");
    assert_eq!(
        seen(&sim).last().unwrap(),
        "QUIT",
        "the place is given back"
    );
}
