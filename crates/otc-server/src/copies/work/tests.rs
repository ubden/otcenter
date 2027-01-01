use std::fs;

use otc_core::ArtifactClass;
use otc_store::{
    CopyKind, CopyTargetInput, DeviceInput, NewFile, NewVersion, Reason, Stream, count_copied,
    create_area, create_device, save_copy_target, set_setting, versions,
};

use super::*;
use crate::{CardAccess, Config, LoadPace};

static NEVER: AtomicBool = AtomicBool::new(false);

/// An installation without a server, and a folder for its second copy.
struct Bench {
    dir: tempfile::TempDir,
    app: App,
    device: String,
    target: String,
}

impl Bench {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("disk")).unwrap();
        let config = Config {
            dir: dir.path().join("data"),
            loads: LoadPace::default(),
        };
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let app = runtime.block_on(App::open_with(config, CardAccess::default()));
        let app = app.map_err(|e| e.to_string()).unwrap();
        let input = CopyTargetInput {
            name: "Disk".into(),
            kind: CopyKind::Disk,
            path: dir.path().join("disk").display().to_string(),
            username: String::new(),
            password: None,
            images: false,
            screens: false,
            daily_at: 0,
            enabled: true,
        };
        let storage = dir.path().join("data/backups");
        let made = app.db.run_blocking(|c| {
            app.vault.new_recovery_code(c, &app.dir)?;
            set_setting(c, "storage", &storage.to_string_lossy())?;
            let device = DeviceInput {
                area_id: create_area(c, None, "Fabrika")?.id,
                model_id: "m".into(),
                name: "Dolum PLC".into(),
                asset_tag: String::new(),
                note: String::new(),
                driver: None,
                host: String::new(),
                port: None,
                options: Default::default(),
                username: String::new(),
                poll_seconds: 15,
                program: None,
            };
            let target = save_copy_target(c, &app.vault, None, &input)?;
            Ok((create_device(c, &device)?.id, target.id))
        });
        let (device, target) = made.unwrap();
        Self {
            dir,
            app,
            device,
            target,
        }
    }

    /// Records a version with one file and returns where that file lies.
    fn version(&self, content: &str) -> String {
        let archive = self
            .app
            .archive_in(&storage(&self.app).unwrap().to_string_lossy());
        let sha256 = archive.blobs.put(content.as_bytes()).unwrap();
        let path = otc_store::object_path(&sha256);
        let new = NewVersion {
            device_id: self.device.clone(),
            stream: Stream::Device,
            reason: Reason::Manual,
            actor: String::new(),
            note: String::new(),
            identity: None,
            missing: vec![],
            restorable: false,
            by_text: false,
            reader: 1,
            files: vec![NewFile {
                path: "main.awl".into(),
                class: ArtifactClass::SourceExport,
                format: "test".into(),
                size: content.len() as u64,
                sha256,
                texts: Some(vec![("main.st".into(), content.into())]),
                protected: false,
            }],
        };
        archive.record(&self.app.db, new).unwrap().unwrap();
        path
    }

    fn work(
        &self,
        what: impl FnOnce(&mut Run, &mut CopyWork) -> Result<(), Trouble>,
    ) -> (Result<(), &'static str>, CopyWork) {
        let target = self.target();
        let (mut run, mut work) = (Run::new(&self.app, target, &NEVER), CopyWork::default());
        let ended = what(&mut run, &mut work).and(run.flush());
        (ended.map_err(|t| t.code), work)
    }

    fn copy(&self, full: bool) -> (Result<(), &'static str>, CopyWork) {
        self.work(|run, work| copy(run, work, full))
    }

    fn target(&self) -> CopyTarget {
        let count = |c: &mut _| {
            let mut t = copy_target(c, &self.target)?;
            count_copied(c, &mut t)?;
            Ok(t)
        };
        self.app.db.run_blocking(count).unwrap()
    }

    fn sql(&self, change: &str) {
        let change = |c: &mut otc_store::Connection| Ok(c.execute_batch(change)?);
        self.app.db.run_blocking(change).unwrap();
    }

    /// Switches the target off and on again, as a person does.
    fn switch_on(&self) {
        let t = self.target();
        for enabled in [false, true] {
            let input = CopyTargetInput {
                name: t.name.clone(),
                kind: t.kind,
                path: t.path.clone(),
                username: String::new(),
                password: None,
                images: t.images,
                screens: t.screens,
                daily_at: t.daily_at,
                enabled,
            };
            let save = |c: &mut _| save_copy_target(c, &self.app.vault, Some(&t.id), &input);
            self.app.db.run_blocking(save).unwrap();
        }
    }

    fn about(&self) -> About {
        serde_json::from_slice(&fs::read(self.there(About::FILE)).unwrap()).unwrap()
    }

    fn here(&self, path: &str) -> PathBuf {
        self.dir.path().join("data/backups").join(path)
    }

    fn there(&self, path: &str) -> PathBuf {
        let id = installation(&self.app).unwrap();
        self.dir.path().join("disk/OTCenter").join(id).join(path)
    }
}

fn copy_folder(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let (path, to) = {
            let entry = entry.unwrap();
            (entry.path(), to.join(entry.file_name()))
        };
        match path.is_dir() {
            true => copy_folder(&path, &to),
            false => _ = fs::copy(&path, &to).unwrap(),
        }
    }
}

#[test]
fn a_disk_that_takes_turns_gets_what_it_has_missed() {
    let b = Bench::new();
    let one = b.version("one");
    assert_eq!(b.copy(true).0, Ok(()));
    let (disk, other) = (b.dir.path().join("disk"), b.dir.path().join("other"));
    copy_folder(&disk, &other);
    let two = b.version("two");
    assert_eq!(b.copy(false).0, Ok(()));
    assert!(b.there(&two).is_file());

    let swap = || {
        let away = b.dir.path().join("away");
        fs::rename(&disk, &away).unwrap();
        fs::rename(&other, &disk).unwrap();
        fs::rename(&away, &other).unwrap();
    };
    swap();
    assert!(b.there(&one).is_file() && !b.there(&two).exists());
    let three = b.version("three");
    // Not the daily look, only the copy after a new version.
    assert_eq!(b.copy(false).0, Ok(()));
    assert!(b.there(&two).is_file() && b.there(&three).is_file());
    assert_eq!(b.target().versions_open, 0);

    // A look at older files does not call it damage.
    swap();
    assert!(!b.there(&three).exists());
    let (ended, work) = b.work(check);
    assert_eq!((ended, work.damaged), (Ok(()), 0));
    let t = b.target();
    assert!(t.waits && t.versions_open > 0);
}

/// All files of a folder with their content.
fn content(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut list = vec![];
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        match path.is_dir() {
            true => list.extend(content(&path)),
            false => list.push((path.clone(), fs::read(&path).unwrap())),
        }
    }
    list.sort();
    list
}

#[test]
fn an_old_computer_that_comes_back_writes_nothing() {
    let b = Bench::new();
    b.version("one");
    assert_eq!(b.copy(true).0, Ok(()));
    let ours = b.about();
    assert!(!ours.instance.is_empty() && ours.since > 0);

    // A restored installation has taken the folder over meanwhile.
    let theirs = About {
        instance: "other".into(),
        computer: "PANO-PC".into(),
        since: now_ms() + 10,
        ..ours.clone()
    };
    let disk = b.dir.path().join("disk");
    let write = |about: &About| {
        fs::write(b.there(About::FILE), serde_json::to_vec(about).unwrap()).unwrap();
        content(&disk)
    };
    let before = write(&theirs);
    b.version("two");
    for full in [true, false] {
        assert_eq!(b.copy(full).0, Err(trouble::OTHER_WRITER));
    }
    assert_eq!(b.work(check).0, Err(trouble::OTHER_WRITER));
    assert!(content(&disk) == before, "it has written something");
    let target = b.target();
    let told = Run::new(&b.app, target, &NEVER).open().err().unwrap();
    assert!(told.text.starts_with("PANO-PC, 20"), "{}", told.text);

    // Somebody says that this computer is the right one, whatever the clock of the other says.
    b.switch_on();
    assert_eq!(b.copy(false).0, Ok(()));
    let about = b.about();
    assert_eq!(about.instance, ours.instance);
    assert_ne!(about.computer, "PANO-PC");
    // That was said once and does not hold for what comes later.
    write(&About {
        at: now_ms() + 10,
        ..theirs
    });
    assert_eq!(b.copy(true).0, Err(trouble::OTHER_WRITER));
}

#[test]
fn the_word_of_a_person_holds_for_one_computer() {
    let b = Bench::new();
    b.version("one");
    assert_eq!(b.copy(true).0, Ok(()));
    b.switch_on();
    // Cut off long before the database.
    assert_eq!(b.work(|run, _| run.open().map(drop)).0, Ok(()));
    let theirs = About {
        instance: "other".into(),
        since: now_ms() + 10,
        ..b.about()
    };
    fs::write(b.there(About::FILE), serde_json::to_vec(&theirs).unwrap()).unwrap();
    assert_eq!(b.copy(true).0, Err(trouble::OTHER_WRITER));
}

#[test]
fn both_disks_that_take_turns_are_taken_over() {
    let b = Bench::new();
    b.version("one");
    assert_eq!(b.copy(true).0, Ok(()));
    let (disk, other) = (b.dir.path().join("disk"), b.dir.path().join("other"));
    copy_folder(&disk, &other);
    // The installation comes back from one of them: another one runs now.
    std::thread::sleep(Duration::from_millis(5));
    b.sql("UPDATE setting SET value = '\"restored\"' WHERE key = 'instance'");
    b.switch_on();
    assert_eq!(b.copy(true).0, Ok(()));
    assert_eq!(b.about().instance, "restored");
    assert!(!b.target().takes_over);
    fs::rename(&disk, b.dir.path().join("away")).unwrap();
    fs::rename(&other, &disk).unwrap();
    assert_ne!(b.about().instance, "restored");
    assert_eq!(b.copy(true).0, Ok(()), "nobody wrote there since");
    assert_eq!(b.about().instance, "restored");
}

#[test]
fn a_copy_from_before_the_writer_was_told_goes_on() {
    let b = Bench::new();
    b.version("one");
    assert_eq!(b.copy(true).0, Ok(()));
    let old = About {
        instance: String::new(),
        since: 0,
        database: String::new(),
        ..b.about()
    };
    fs::write(b.there(About::FILE), serde_json::to_vec(&old).unwrap()).unwrap();
    assert_eq!(b.copy(false).0, Ok(()));
    assert!(!b.about().instance.is_empty() && b.about().since > 0);
}

#[test]
fn a_target_that_is_taken_over_during_a_copy_keeps_its_database() {
    let b = Bench::new();
    b.version("one");
    assert_eq!(b.copy(true).0, Ok(()));
    let (ended, _) = b.work(|run, _| {
        let (shelf, _) = run.open()?;
        let theirs = About {
            instance: "other".into(),
            ..b.about()
        };
        theirs.write(&shelf)?;
        send_database(run, &shelf, &Snapshot::take(run.app)?, now_ms())
    });
    assert_eq!(ended, Err(trouble::OTHER_WRITER));
    assert_eq!(b.about().instance, "other");
}

#[test]
fn a_copy_that_starts_over_is_an_attempt_as_well() {
    let b = Bench::new();
    b.version("one");
    assert_eq!(b.copy(true).0, Ok(()));
    fs::remove_dir_all(b.there("")).unwrap();
    assert_eq!(b.work(|run, _| run.open().map(drop)).0, Ok(()));
    let t = b.target();
    assert_eq!((t.files, t.done_at), (0, None));
    assert!(t.is_late(now_ms() + DAY_MS), "it goes on for a day");
}

#[test]
fn a_repository_there_can_always_be_cloned() {
    let b = Bench::new();
    b.version("one");
    assert_eq!(b.copy(true).0, Ok(()));
    let repo = b.there(&history::folder(&b.device));
    let branch = repo.join("refs/heads/device");
    let good = fs::read(&branch).unwrap();
    fs::remove_file(repo.join("HEAD")).unwrap();
    // As a disk leaves them after a power cut. The last one has 12 bytes that end in a letter.
    let damaged: [&[u8]; 4] = [
        b"",
        &[0; 41],
        &[0xFF; 41],
        "0123456789a\u{e4}\u{e4}".as_bytes(),
    ];
    for bytes in damaged {
        fs::write(&branch, bytes).unwrap();
        assert_eq!(b.copy(true).0, Ok(()));
        assert_eq!(fs::read(&branch).unwrap(), good);
    }
    assert!(repo.join("HEAD").is_file());
    let names = || fs::read_dir(branch.parent().unwrap()).unwrap().count();
    assert_eq!(names(), 1, "they are no line of versions");
    // Another line keeps its end under another name.
    fs::write(&branch, "a".repeat(40)).unwrap();
    assert_eq!(b.copy(true).0, Ok(()));
    assert_eq!(names(), 2);
}

#[test]
fn a_loss_is_not_forgotten_with_the_next_copy() {
    let b = Bench::new();
    let path = b.version("one");
    assert_eq!(b.copy(true).0, Ok(()));
    fs::remove_file(b.here(&path)).unwrap();
    fs::write(b.there(&path), b"two").unwrap();
    let (ended, work) = b.copy(true);
    assert_eq!((ended, work.lost), (Ok(()), 1));
    b.version("more");
    let (ended, work) = b.copy(false);
    assert_eq!((ended, work.lost), (Ok(()), 1));
    let t = b.target();
    assert_eq!((t.lost, t.versions, t.versions_open), (1, 1, 1));
}

#[test]
fn a_check_that_finds_a_loss_says_so_at_once() {
    let b = Bench::new();
    let path = b.version("one");
    assert_eq!(b.copy(true).0, Ok(()));
    fs::write(b.here(&path), b"abc").unwrap();
    fs::write(b.there(&path), b"two").unwrap();
    // A check reads a part, so it takes some.
    for _ in 0..20 {
        assert_eq!(b.work(check).0, Ok(()));
    }
    let t = b.target();
    assert_eq!((t.damaged, t.repaired, t.lost), (1, 0, 1));
    assert_eq!(t.versions_open, 1);
    assert!(b.there("damaged").read_dir().unwrap().count() == 1);
}

#[cfg(windows)]
#[test]
fn a_file_that_cannot_be_read_holds_up_no_other() {
    use std::os::windows::fs::OpenOptionsExt;

    let b = Bench::new();
    let (one, two) = (b.version("one"), b.version("two"));
    let mut alone = fs::OpenOptions::new();
    let alone = alone.read(true).share_mode(0);
    let held = alone.open(b.here(&one)).unwrap();
    let (ended, work) = b.copy(true);
    assert_eq!((ended, work.lost), (Err(trouble::SOURCE_HELD), 0));
    assert!(b.there(&two).is_file() && !b.there(&one).exists());
    assert!(b.there("database").read_dir().unwrap().count() == 1);
    assert_eq!(b.target().done_at, None, "not a good copy");
    drop(held);
    assert_eq!(b.copy(false).0, Ok(()));
    assert!(b.there(&one).is_file() && b.target().done_at.is_some());

    // What a check has found counts, although it did not end well.
    fs::write(b.there(&two), b"abc").unwrap();
    let _held = alone.open(b.here(&one)).unwrap();
    let mut codes = vec![];
    for _ in 0..20 {
        codes.push(b.work(check).0);
    }
    assert!(codes.contains(&Err(trouble::SOURCE_HELD)));
    assert_eq!((b.target().damaged, b.target().repaired), (1, 1));

    // What cannot be sent has not replaced anything.
    fs::write(b.there(&one), b"abc").unwrap();
    b.sql(&format!(
        "UPDATE copy_file SET checked_at = 1 WHERE path = '{one}'"
    ));
    let (ended, work) = b.work(check);
    assert_eq!(ended, Err(trouble::SOURCE_HELD));
    assert_eq!((work.damaged, work.repaired), (1, 0));
    assert!(!b.there(&one).exists());
}

#[cfg(windows)]
#[test]
fn a_file_there_that_cannot_be_read_does_not_end_the_check() {
    use std::os::windows::fs::OpenOptionsExt;

    let b = Bench::new();
    let (one, two) = (b.version("one"), b.version("two"));
    assert_eq!(b.copy(true).0, Ok(()));
    b.sql("UPDATE copy_file SET checked_at = 2");
    let old = |path: &str| {
        let list = b.app.db.run_blocking(|c| oldest_copy_files(c, &b.target));
        let list = list.unwrap();
        list.iter().find(|(f, _)| f.path == path).unwrap().1 == 2
    };
    b.sql(&format!(
        "UPDATE copy_file SET checked_at = 1 WHERE path = '{one}'"
    ));
    let mut alone = fs::OpenOptions::new();
    let held = alone.read(true).share_mode(0).open(b.there(&one)).unwrap();
    let target = b.target();
    let mut run = Run::new(&b.app, target, &NEVER);
    let ended = check(&mut run, &mut CopyWork::default()).unwrap_err();
    run.flush().unwrap();
    assert_eq!(ended.code, trouble::LOCKED);
    assert!(ended.text.contains(&one), "{}", ended.text);
    // It took no part of what is read in one go, and all others are too old to wait.
    assert!(!old(&two), "the file behind it was read");
    assert_eq!(b.target().checked_at, None);
    drop(held);
    assert_eq!(b.work(check).0, Ok(()));
    assert!(b.target().checked_at.is_some());
}

#[test]
fn a_check_reads_a_part_and_what_has_waited_too_long() {
    let b = Bench::new();
    for i in 0..24 {
        b.version(&format!("content {i:02}"));
    }
    assert_eq!(b.copy(true).0, Ok(()));
    let files = b.target().files;
    let now = now_ms();
    b.sql(&format!(
        "UPDATE copy_file SET checked_at = {}",
        now - 2 * DAY_MS
    ));
    let (ended, work) = b.work(check);
    assert_eq!(ended, Ok(()));
    assert!(
        work.files > 0 && work.files < files,
        "{} of {files}",
        work.files
    );
    b.sql(&format!(
        "UPDATE copy_file SET checked_at = {}",
        now - OLD_MS - 1000
    ));
    let (ended, work) = b.work(check);
    assert_eq!((ended, work.files), (Ok(()), files));
}

/// A session whose recording has this content now, and had this hash and length when it ended.
fn recording(b: &Bench, id: &str, content: &[u8], sha256: Option<&str>, size: usize) -> PathBuf {
    let sha256 = sha256.map_or("NULL".into(), |s| format!("'{s}'"));
    b.sql(&format!(
        "UPDATE copy_target SET screens = 1;
         INSERT INTO screen_session (id, device_id, user, control, reason, started_at, ended_at, recording, recording_sha256)
         SELECT '{id}', id, 'ayse', 1, '', 1, 2, {size}, {sha256} FROM device"
    ));
    let path = b.app.dir.join(format!("screens/{id}.vnc"));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, content).unwrap();
    path
}

#[test]
fn a_damaged_recording_does_not_replace_a_sound_one() {
    let b = Bench::new();
    b.version("one");
    let file = b.dir.path().join("file");
    fs::write(&file, b"what the panel showed").unwrap();
    let (size, sha256) = measure(&file, &Run::new(&b.app, b.target(), &NEVER).silent()).unwrap();
    let new = recording(
        &b,
        "new",
        b"what the panel showed",
        Some(&sha256),
        size as usize,
    );
    let old = recording(&b, "old", b"what the panel showed", None, size as usize);
    assert_eq!(b.copy(true).0, Ok(()));
    for name in ["new", "old"] {
        let there = fs::read(b.there(&format!("screens/{name}.vnc"))).unwrap();
        assert_eq!(there, b"what the panel showed");
    }
    // Encrypted by somebody. The target was removed and added again, so nothing is known of it.
    fs::write(&new, b"what the panel SHOWED").unwrap();
    fs::write(&old, b"something else").unwrap();
    b.sql("DELETE FROM copy_file");
    let (ended, work) = b.copy(true);
    assert_eq!((ended, work.lost), (Ok(()), 0));
    for name in ["new", "old"] {
        let there = fs::read(b.there(&format!("screens/{name}.vnc"))).unwrap();
        assert_eq!(there, b"what the panel showed", "{name}");
    }
    let known = |path: &str| {
        let get = |c: &mut _| copy_file(c, &b.target, path);
        b.app.db.run_blocking(get).unwrap().map(|f| f.size)
    };
    assert_eq!(known("screens/new.vnc"), Some(size), "its hash is right");
    assert_eq!(known("screens/old.vnc"), None);
}

#[test]
fn a_copy_without_the_recovery_file_is_not_a_good_one() {
    let b = Bench::new();
    b.version("one");
    let key = b.app.dir.join(RECOVERY_FILE);
    let sealed = fs::read(&key).unwrap();
    fs::write(&key, b"encrypted by somebody").unwrap();
    assert_eq!(b.copy(true).0, Err(trouble::NO_KEY));
    assert_eq!(b.target().done_at, None);
    fs::write(&key, &sealed).unwrap();
    assert_eq!(b.copy(true).0, Ok(()));
    // The one that is there already stays, and stays good.
    fs::remove_file(&key).unwrap();
    assert_eq!(b.copy(true).0, Ok(()));
    assert_eq!(fs::read(b.there(RECOVERY_FILE)).unwrap(), sealed);
}

#[test]
fn a_damaged_recovery_file_stays_here() {
    let b = Bench::new();
    b.version("one");
    let (key, there) = (b.app.dir.join(RECOVERY_FILE), b.there(RECOVERY_FILE));
    let keys = || {
        let names = fs::read_dir(there.parent().unwrap()).unwrap();
        let names = names.map(|n| n.unwrap().file_name().into_string().unwrap());
        let mut names: Vec<_> = names.filter(|n| n.ends_with(".key")).collect();
        names.sort();
        names
    };
    assert_eq!(b.copy(true).0, Ok(()));
    let sealed = fs::read(&key).unwrap();
    // The length is still right.
    fs::write(&key, [0; 72]).unwrap();
    assert_eq!(b.copy(true).0, Err(trouble::NO_KEY));
    assert_eq!(fs::read(&there).unwrap(), sealed);
    assert_eq!(keys(), [RECOVERY_FILE]);

    // A new code puts it right. The earlier file may be the one that somebody has the code of.
    let new = |c: &mut otc_store::Connection| b.app.vault.new_recovery_code(c, &b.app.dir);
    b.app.db.run_blocking(new).unwrap();
    assert_eq!(b.copy(true).0, Ok(()));
    assert_eq!(fs::read(&there).unwrap(), fs::read(&key).unwrap());
    let earlier = earlier_key(&sealed);
    assert_eq!(keys(), [&*earlier, RECOVERY_FILE]);
    assert_eq!(fs::read(b.there(&earlier)).unwrap(), sealed);
}

#[test]
fn an_installation_without_the_hash_of_its_recovery_file_learns_it() {
    let b = Bench::new();
    b.version("one");
    b.sql("DELETE FROM setting WHERE key = 'recovery_sha256'");
    let sealed = fs::read(b.app.dir.join(RECOVERY_FILE)).unwrap();
    let is_sound = || {
        let is_sound = |c: &mut _| is_recovery_sound(c, &sealed);
        b.app.db.run_blocking(is_sound).unwrap()
    };
    fs::create_dir_all(b.there("")).unwrap();
    fs::write(b.there(RECOVERY_FILE), [7; 72]).unwrap();
    assert_eq!(b.copy(true).0, Ok(()));
    assert_eq!(is_sound(), None, "they were not alike");
    assert_eq!(fs::read(b.there(&earlier_key(&[7; 72]))).unwrap(), [7; 72]);
    assert_eq!(b.copy(true).0, Ok(()));
    assert_eq!(is_sound(), Some(true));
}

#[test]
fn a_wrong_clock_does_not_push_out_the_database_of_today() {
    let b = Bench::new();
    b.version("one");
    assert_eq!(b.copy(true).0, Ok(()));
    let today = b.about().database;
    let is_there = |day: &str| b.there(&format!("database/{day}.db")).is_file();
    assert!(is_there(&today));
    for day in 1..DATABASES {
        fs::write(b.there(&format!("database/2020-01-{day:02}.db")), b"x").unwrap();
    }
    fs::write(b.there("database/2099-01-01.db"), b"x").unwrap();
    assert_eq!(b.copy(true).0, Ok(()));
    assert!(is_there(&today) && is_there("2020-01-01"));
    assert!(!is_there("2099-01-01"), "it would be the newest one");
    assert_eq!(b.there("database").read_dir().unwrap().count(), DATABASES);
    assert_eq!(b.about().database, today);
}

#[cfg(windows)]
#[test]
fn a_database_that_cannot_be_deleted_does_not_hide_the_one_of_today() {
    use std::os::windows::fs::OpenOptionsExt;

    let b = Bench::new();
    b.version("one");
    assert_eq!(b.copy(true).0, Ok(()));
    let ours = b.about();
    for day in 1..=DATABASES {
        fs::write(b.there(&format!("database/2020-01-{day:02}.db")), b"x").unwrap();
    }
    let yesterday = About {
        database: "2020-01-14".into(),
        ..ours.clone()
    };
    fs::write(
        b.there(About::FILE),
        serde_json::to_vec(&yesterday).unwrap(),
    )
    .unwrap();
    // Somebody looks at it with another program, which lets others read only.
    let mut held = fs::OpenOptions::new();
    let held = held.read(true).share_mode(1);
    let _held = held.open(b.there("database/2020-01-01.db")).unwrap();
    assert_eq!(b.copy(true).0, Err(trouble::LOCKED));
    assert_eq!(b.about().database, ours.database);
}

#[test]
fn the_oldest_databases_go_first() {
    let days = |month: &str, days: std::ops::RangeInclusive<u32>| {
        days.map(|d| format!("{month}-{d:02}")).collect::<Vec<_>>()
    };
    let normal = days("2026-12", 1..=15);
    assert!(outdated(normal[1..].to_vec(), "2026-12-15").is_empty());
    assert_eq!(outdated(normal.clone(), "2026-12-15"), ["2026-12-01"]);
    // Set back to the past: what is there goes in its usual order, and never the one of today.
    let back = [days("2010-01", 1..=1), normal].concat();
    let gone = outdated(back, "2010-01-01");
    assert_eq!(gone, ["2026-12-01", "2026-12-02"]);
}

#[test]
fn names_from_a_database_stay_in_their_folder() {
    let b = Bench::new();
    let storage = storage(&b.app).unwrap();
    let home = |path: &str| home(&b.app, &storage, path);
    let good = home("images/0a1/9f.img.json").unwrap();
    assert!(good.starts_with(&storage));
    assert!(home("screens/1.vnc").unwrap().starts_with(&b.app.dir));
    for bad in [
        "images/../../x.img",
        "images/C:/Windows/x.img",
        r"images/..\..\x.img",
        "images//x.img",
        "images/x.img:stream",
        "screens/./x.vnc",
        "/etc/x.vnc",
        "",
    ] {
        assert!(home(bad).is_err(), "{bad}");
    }
}

#[test]
fn a_new_version_during_the_copy_is_not_called_copied() {
    let b = Bench::new();
    b.version("one");
    let (ended, _) = b.work(|run, work| {
        copy(run, work, true)?;
        // Stored after the snapshot, with a time from before it.
        b.version("two");
        let early = "UPDATE version SET at = at - 60000";
        Ok(b.app.db.run_blocking(|c| Ok(c.execute_batch(early)?))?)
    });
    assert_eq!(ended, Ok(()));
    let t = b.target();
    assert!(t.waits && t.versions_open == 1);
    assert_eq!(b.copy(false).0, Ok(()));
    assert!(!b.target().waits);
    let list = b.app.db.run_blocking(|c| versions(c, &b.device));
    assert_eq!(list.unwrap().len(), 2);
}
