//! What is known about second copies, and how a restored installation takes its place.

use otc_core::ArtifactClass;
use otc_store::*;

struct Plant {
    dir: tempfile::TempDir,
    db: Db,
    vault: Vault,
    archive: Archive,
    device: String,
}

fn input() -> CopyTargetInput {
    CopyTargetInput {
        name: "NAS".into(),
        kind: CopyKind::Folder,
        path: r"\\nas\yedek".into(),
        username: "yedek".into(),
        password: Some("gizli-parola".into()),
        images: false,
        screens: false,
        daily_at: 180,
        enabled: true,
    }
}

fn plant() -> Plant {
    let dir = tempfile::tempdir().unwrap();
    let db = Db::open(&dir.path().join("otcenter.db")).unwrap();
    let vault = Vault::open(dir.path()).unwrap();
    let device = db.run_blocking(|c| {
        let area = create_area(c, None, "Fabrika")?;
        let input = DeviceInput {
            area_id: area.id,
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
        Ok(create_device(c, &input)?.id)
    });
    Plant {
        archive: Archive::new(&dir.path().join("backups")),
        device: device.unwrap(),
        dir,
        db,
        vault,
    }
}

impl Plant {
    fn record(&self, stream: Stream, content: &str) -> Version {
        let file = NewFile {
            path: "main.awl".into(),
            class: ArtifactClass::SourceExport,
            format: "test".into(),
            size: content.len() as u64,
            sha256: self.archive.blobs.put(content.as_bytes()).unwrap(),
            texts: Some(vec![("main.ladder".into(), content.into())]),
            protected: false,
        };
        let new = NewVersion {
            device_id: self.device.clone(),
            stream,
            reason: Reason::Manual,
            actor: "ayse".into(),
            note: String::new(),
            identity: None,
            missing: vec![],
            restorable: false,
            by_text: false,
            reader: 1,
            files: vec![file],
        };
        self.archive.record(&self.db, new).unwrap().unwrap()
    }

    fn add(&self) -> CopyTarget {
        self.db
            .run_blocking(|c| save_copy_target(c, &self.vault, None, &input()))
            .unwrap()
    }

    fn target(&self, id: &str) -> CopyTarget {
        self.db.run_blocking(|c| copy_target(c, id)).unwrap()
    }

    fn secrets(&self) -> i64 {
        self.db
            .run_blocking(|c| Ok(c.query_row("SELECT count(*) FROM secret", [], |r| r.get(0))?))
            .unwrap()
    }
}

#[test]
fn the_password_of_a_target_stays_in_the_vault() {
    let p = plant();
    let t = p.add();
    assert!(t.has_password && !serde_json::to_string(&t).unwrap().contains("gizli"));
    let change = |password: Option<&str>| {
        let next = CopyTargetInput {
            password: password.map(String::from),
            ..input()
        };
        p.db.run_blocking(|c| save_copy_target(c, &p.vault, Some(&t.id), &next))
            .unwrap()
    };
    assert_eq!(change(None).secret_id, t.secret_id, "kept");
    let next = change(Some("baska"));
    assert_ne!(next.secret_id, t.secret_id);
    assert_eq!(p.secrets(), 1, "the old one is gone");
    assert!(!change(Some("")).has_password);
    assert_eq!(p.secrets(), 0);
    change(Some("yine"));
    p.db.run_blocking(|c| delete_copy_target(c, &t.id)).unwrap();
    assert_eq!(p.secrets(), 0);
}

#[test]
fn a_version_counts_once_all_of_it_has_arrived() {
    let p = plant();
    let t = p.add();
    assert_eq!(t.state, CopyState::New);
    let (one, two) = (p.record(Stream::Device, "A"), p.record(Stream::Device, "B"));
    let copied = || p.db.run_blocking(|c| copied(c, &p.device)).unwrap();
    assert_eq!(copied().len(), 2);
    assert!(copied().iter().all(|v| v.targets.is_empty()));

    let items = || {
        p.db.run_blocking(|c| copy_items(c, Some(&t.id), true, true))
            .unwrap()
    };
    let list = items();
    assert_eq!(list.len(), 2);
    let file = |i: &CopyItem| CopyFile {
        path: i.path.clone(),
        size: i.size,
        sha256: i.sha256.clone().unwrap(),
    };
    let first = list
        .iter()
        .find(|i| i.path == object_path(&blob_of(&p, &one)))
        .unwrap();
    p.db.run_blocking(|c| note_copy_files(c, &t.id, &[file(first)]))
        .unwrap();
    assert_eq!(items().len(), 1, "only what is missing");
    let has = |v: &Version| {
        copied()
            .iter()
            .any(|c| c.id == v.id && !c.targets.is_empty())
    };
    assert!(!has(&one), "its history is not there");
    let heads = p.db.run_blocking(|c| copy_heads(c, &t.id)).unwrap();
    assert_eq!((heads.len(), &heads[0].commit_id), (1, &two.commit_id));
    p.db.run_blocking(|c| note_copy_heads(c, &t.id, &heads))
        .unwrap();
    assert!(has(&one) && !has(&two));
    let counts = || {
        let mut seen = p.target(&t.id);
        p.db.run_blocking(|c| count_copied(c, &mut seen)).unwrap();
        (seen.versions, seen.versions_open)
    };
    assert_eq!(counts(), (1, 1));

    let rest: Vec<_> = items().iter().map(file).collect();
    p.db.run_blocking(|c| note_copy_files(c, &t.id, &rest))
        .unwrap();
    assert!(has(&two));
    assert_eq!(counts(), (2, 0));
    let done = || {
        p.db.run_blocking(|c| note_copy_done(c, &t.id, now_ms() + 2000, true))
            .unwrap()
    };
    assert!(!done(), "there was no alarm");
    assert_eq!(p.target(&t.id).state, CopyState::Ok);
    assert_eq!((p.target(&t.id).files, p.target(&t.id).bytes), (2, 2));

    // Its time is from before the copy, but it was stored while the copy was made.
    p.record(Stream::Project, "A");
    assert_eq!(p.target(&t.id).state, CopyState::Waiting);
    let heads = p.db.run_blocking(|c| copy_heads(c, &t.id)).unwrap();
    p.db.run_blocking(|c| note_copy_heads(c, &t.id, &heads))
        .unwrap();
    assert_eq!(p.target(&t.id).state, CopyState::Ok);

    // A look that broke off counts what it found, and is still due.
    p.db.run_blocking(|c| note_copy_check(c, &t.id, false, 2, 1))
        .unwrap();
    let seen = p.target(&t.id);
    assert_eq!((seen.checked_at, seen.damaged, seen.repaired), (None, 2, 1));
    let lost = |n| p.db.run_blocking(|c| note_copy_lost(c, &t.id, n)).unwrap();
    assert_eq!((lost(3), lost(0)), (0, 3));

    // A failure keeps the last good copy; the alarm is raised once and ends with the next copy.
    p.db.run_blocking(|c| {
        note_copy_attempt(c, &t.id)?;
        note_copy_failed(c, &t.id, ("copy_unreachable", "gone"), false, 7)?;
        assert!(raise_copy_alarm(c, &t.id)?);
        assert!(!raise_copy_alarm(c, &t.id)?);
        Ok(())
    })
    .unwrap();
    let failed = p.target(&t.id);
    assert_eq!((failed.state, failed.failures), (CopyState::Failing, 1));
    assert!(failed.done_at.is_some() && !failed.is_late(now_ms()));
    assert!(failed.is_late(now_ms() + COPY_ALARM_MS));
    assert!(done(), "the alarm ends");

    // Another folder begins from nothing.
    let moved = CopyTargetInput {
        path: r"\\nas\other".into(),
        ..input()
    };
    let moved =
        p.db.run_blocking(|c| save_copy_target(c, &p.vault, Some(&t.id), &moved))
            .unwrap();
    assert_eq!((moved.files, moved.done_at), (0, None));
    assert!(!has(&one));
}

#[test]
fn copies_that_never_end_are_late_as_well() {
    let p = plant();
    let t = p.add();
    let run = |work: &dyn Fn(&Connection) -> StoreResult<()>| p.db.run_blocking(|c| work(c));
    let is_late = |after| p.target(&t.id).is_late(now_ms() + after);
    let week = 7 * COPY_ALARM_MS;
    assert!(!is_late(week), "it was switched off and has not tried yet");
    // Cut off each time: nothing but the beginning is noted.
    run(&|c| note_copy_attempt(c, &t.id)).unwrap();
    let first = p.target(&t.id).trying_since;
    std::thread::sleep(std::time::Duration::from_millis(5));
    run(&|c| note_copy_attempt(c, &t.id)).unwrap();
    assert_eq!(p.target(&t.id).trying_since, first, "the first one counts");
    assert!(!is_late(COPY_ALARM_MS - 1000) && is_late(COPY_ALARM_MS));
    assert_eq!(p.target(&t.id).error_code, None);
    run(&|c| note_copy_done(c, &t.id, now_ms(), true).map(drop)).unwrap();
    assert!(!is_late(week), "nothing was tried after it");

    // Times from a clock that was ahead say nothing.
    let ahead = now_ms() + 365 * COPY_ALARM_MS;
    let set = "UPDATE copy_target SET done_at = ?1, trying_since = ?1";
    run(&|c| Ok(c.execute(set, [ahead]).map(drop)?)).unwrap();
    assert!(!is_late(0));
    run(&|c| note_copy_attempt(c, &t.id)).unwrap();
    assert!(is_late(COPY_ALARM_MS));
}

#[test]
fn a_good_copy_says_nothing_about_a_check() {
    let p = plant();
    let t = p.add();
    p.db.run_blocking(|c| {
        note_check_failed(c, &t.id, ("copy_denied", "objects/1"), 7)?;
        note_copy_done(c, &t.id, now_ms(), true)
    })
    .unwrap();
    let seen = p.target(&t.id);
    assert_eq!(seen.check_error_code.as_deref(), Some("copy_denied"));
    assert_eq!((seen.check_failures, seen.check_wait_until), (1, 7));
    assert_eq!((seen.error_code, seen.failures), (None, 0));
    p.db.run_blocking(|c| note_copy_check(c, &t.id, true, 0, 0))
        .unwrap();
    let seen = p.target(&t.id);
    assert!(seen.check_error_code.is_none() && seen.checked_at.is_some());
    assert_eq!((seen.check_failures, seen.check_wait_until), (0, 0));
}

#[test]
fn whoever_switches_a_target_on_takes_it_over() {
    let p = plant();
    let t = p.add();
    assert!(t.takes_over && t.switched_on > 0, "a new one is on");
    let save = |enabled| {
        let next = CopyTargetInput { enabled, ..input() };
        p.db.run_blocking(|c| save_copy_target(c, &p.vault, Some(&t.id), &next))
            .unwrap()
    };
    p.db.run_blocking(|c| note_copy_taken(c, &t.id)).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(5));
    let same = save(true);
    assert!(!same.takes_over, "another change confirms nothing");
    assert_eq!(same.switched_on, t.switched_on);
    assert!(!save(false).takes_over);
    let again = save(true);
    assert!(again.takes_over && again.switched_on > t.switched_on);
}

#[test]
fn a_recording_is_known_by_its_hash() {
    let p = plant();
    let t = p.add();
    let made = p.db.run_blocking(|c| {
        for id in ["old", "new"] {
            c.execute(
                "INSERT INTO screen_session (id, device_id, user, control, reason, started_at)
                 VALUES (?1, ?2, 'ayse', 1, '', 1)",
                [id, &p.device],
            )?;
        }
        assert_eq!(open_screens(c)?.len(), 2);
        end_screen_session(c, "old", ScreenEnding::Left, Some(&(5, None)))?;
        let recorded = (6, Some("cafe".to_string()));
        end_screen_session(c, "new", ScreenEnding::Interrupted, Some(&recorded))?;
        assert!(open_screens(c)?.is_empty());
        copy_items(c, Some(&t.id), false, true)
    });
    let mut items = made.unwrap();
    items.sort_by_key(|i| i.size);
    let seen: Vec<_> = items
        .iter()
        .map(|i| (i.size, i.sha256.as_deref()))
        .collect();
    assert_eq!(seen, [(5, None), (6, Some("cafe"))]);

    // One that has none may be known from a target, unless two of them do not agree.
    let sha256 = || {
        p.db.run_blocking(|c| copied_sha256(c, "screens/old.vnc"))
            .unwrap()
    };
    let arrive = |target: &CopyTarget, sha256: &str| {
        let file = CopyFile {
            path: "screens/old.vnc".into(),
            size: 5,
            sha256: sha256.into(),
        };
        p.db.run_blocking(|c| note_copy_files(c, &target.id, &[file]))
            .unwrap();
    };
    assert_eq!(sha256(), None);
    arrive(&t, "beef");
    assert_eq!(sha256().as_deref(), Some("beef"));
    let other = p.add();
    arrive(&other, "beef");
    assert_eq!(sha256().as_deref(), Some("beef"));
    arrive(&other, "dead");
    assert_eq!(sha256(), None);
}

#[test]
fn a_damaged_recovery_file_is_noticed() {
    let p = plant();
    let path = p.dir.path().join(RECOVERY_FILE);
    let is_sound = || {
        let file = std::fs::read(&path).unwrap();
        p.db.run_blocking(|c| is_recovery_sound(c, &file)).unwrap()
    };
    p.vault.create_recovery_code(p.dir.path()).unwrap();
    assert_eq!(is_sound(), None, "from before its hash was kept");
    let new = || {
        p.db.run_blocking(|c| p.vault.new_recovery_code(c, p.dir.path()))
    };
    new().unwrap();
    assert_eq!(is_sound(), Some(true));
    // As after a stop between the file and its hash.
    p.vault.create_recovery_code(p.dir.path()).unwrap();
    assert_eq!(is_sound(), Some(false));
    let code = new().unwrap();
    assert_eq!(is_sound(), Some(true));
    assert!(Vault::from_recovery(&std::fs::read(&path).unwrap(), &code).is_ok());
    let left = std::fs::read_dir(p.dir.path()).unwrap();
    let mut left = left.map(|f| f.unwrap().file_name().into_string().unwrap());
    assert!(!left.any(|name| name.ends_with(".new")));
}

fn blob_of(p: &Plant, v: &Version) -> String {
    p.db.run_blocking(|c| version_files(c, &v.id)).unwrap()[0]
        .sha256
        .clone()
}

#[test]
fn everything_is_read_again_in_turn() {
    let p = plant();
    let t = p.add();
    let files: Vec<_> = (0..10)
        .map(|i| CopyFile {
            path: format!("objects/{i}"),
            size: 10,
            sha256: String::new(),
        })
        .collect();
    p.db.run_blocking(|c| note_copy_files(c, &t.id, &files))
        .unwrap();
    let oldest = || {
        let list = p.db.run_blocking(|c| oldest_copy_files(c, &t.id)).unwrap();
        list.into_iter().map(|(file, _)| file).collect::<Vec<_>>()
    };
    std::thread::sleep(std::time::Duration::from_millis(5));
    p.db.run_blocking(|c| note_copy_files(c, &t.id, &files[..3]))
        .unwrap();
    assert_eq!(oldest(), [&files[3..], &files[..3]].concat());

    // Those that were read while the clock was ahead do not wait until then.
    let ahead =
        "UPDATE copy_file SET checked_at = checked_at + 40000000000 WHERE path = 'objects/9'";
    p.db.run_blocking(|c| Ok(c.execute_batch(ahead)?)).unwrap();
    assert_eq!(oldest()[0], files[9]);
}

#[test]
fn a_clock_that_was_ahead_does_not_ask_for_copies_until_then() {
    let p = plant();
    let t = p.add();
    p.record(Stream::Device, "A");
    let ahead = now_ms() + 1_000_000_000;
    p.db.run_blocking(|c| {
        c.execute("UPDATE version SET at = ?1", [ahead])?;
        c.execute("UPDATE copy_target SET wanted_at = ?1", [ahead])?;
        let heads = copy_heads(c, &t.id)?;
        note_copy_heads(c, &t.id, &heads)?;
        note_copy_done(c, &t.id, now_ms(), true)
    })
    .unwrap();
    assert!(!p.target(&t.id).waits);
}

#[test]
fn a_history_travels_in_packs() {
    let p = plant();
    let one = p.record(Stream::Device, "A");
    let work = tempfile::tempdir().unwrap();
    let repo = p.archive.repo(&p.device).unwrap();
    let first = repo.pack(&[&one.commit_id], &[], work.path()).unwrap();
    let two = p.record(Stream::Device, "B");
    let next = repo.pack(&[&two.commit_id], &[&one.commit_id], work.path());
    let packs = [next.unwrap().unwrap(), first.unwrap()];
    assert!(packs.iter().all(|f| f.with_extension("idx").is_file()));
    let nothing = repo.pack(&[&two.commit_id], &[&two.commit_id], work.path());
    assert_eq!(nothing.unwrap(), None);
    assert!(repo.leads_to(&one.commit_id, &two.commit_id));
    assert!(!repo.leads_to(&two.commit_id, &one.commit_id));

    // The newer one comes first, which leaves a gap for a moment.
    let other = Archive::new(&work.path().join("other"));
    let copy = other.repo(&p.device).unwrap();
    for pack in packs {
        copy.unpack(std::fs::File::open(pack).unwrap()).unwrap();
    }
    copy.set_branch("device", &two.commit_id).unwrap();
    for v in [&one, &two] {
        let texts = copy.texts(&v.commit_id).unwrap();
        assert_eq!(texts.len(), repo.texts(&v.commit_id).unwrap().len());
        assert_eq!(
            copy.text(&texts[0].id).unwrap(),
            repo.text(&texts[0].id).unwrap()
        );
    }
    assert!(copy.unpack(&b"no pack at all"[..]).is_err());
}

#[test]
fn a_restored_installation_takes_the_place_of_an_empty_one() {
    let p = plant();
    let new = |c: &mut Connection| p.vault.new_recovery_code(c, p.dir.path());
    let old_code = p.db.run_blocking(new).unwrap();
    let t = p.add();
    p.db.run_blocking(|c| {
        let user = create_user(c, "admin", "A", "uzun-bir-parola", Role::Admin)?;
        start_session(c, &user.id)?;
        Ok(())
    })
    .unwrap();
    let work = tempfile::tempdir().unwrap();
    let copy = work.path().join("copy.db");
    let ids = |db: &Db| {
        db.run_blocking(|c| Ok((installation_id(c)?, instance_id(c)?)))
            .unwrap()
    };
    let old = ids(&p.db);
    assert_eq!(ids(&p.db), old);
    p.db.snapshot_blocking(&copy).unwrap();
    // The code was renewed after the day that comes back.
    let code = p.db.run_blocking(new).unwrap();
    let sealed = std::fs::read(p.dir.path().join(RECOVERY_FILE)).unwrap();
    assert!(Vault::from_recovery(&sealed, &old_code).is_err());
    let staged = Db::open(&copy).unwrap();
    assert!(staged.is_sound().unwrap());
    let paused = staged.run_blocking(|c| settle_restored(c, "D:\\yeni", &sealed));
    assert_eq!(paused.unwrap(), 1);
    let is_sound = staged.run_blocking(|c| is_recovery_sound(c, &sealed));
    assert_eq!(is_sound.unwrap(), Some(true));
    assert_eq!(ids(&staged).0, old.0, "the same folder at the targets");
    assert_ne!(ids(&staged).1, old.1, "but another one that runs");
    drop(staged);

    let new = work.path().join("new");
    std::fs::create_dir(&new).unwrap();
    let (db, vault) = (
        Db::open(&new.join("otcenter.db")).unwrap(),
        Vault::open(&new).unwrap(),
    );
    assert!(looks_like_recovery(&sealed));
    assert!(Vault::from_recovery(&sealed, "AAAA-AAAA").is_err());
    let other = Vault::from_recovery(&sealed, &code).unwrap();
    // When the key cannot be changed, nothing is changed.
    let failed = db.replace_with(&copy, || Err(StoreError::Conflict("no")));
    assert!(failed.is_err());
    assert!(!db.run_blocking(|c| has_users(c)).unwrap());
    db.replace_with(&copy, || vault.become_other(&new, &other, &sealed))
        .unwrap();

    let restored = db.run_blocking(|c| copy_target(c, &t.id)).unwrap();
    assert_eq!(restored.state, CopyState::Off);
    // Also after the next start, with the key of this computer.
    for vault in [vault, Vault::open(&new).unwrap()] {
        let secret = restored.secret_id.clone().unwrap();
        let opened = db.run_blocking(|c| vault.get(c, &secret));
        assert_eq!(opened.unwrap(), "gizli-parola");
    }
    let storage: Option<String> = db.run_blocking(|c| setting(c, "storage")).unwrap();
    assert_eq!(storage.as_deref(), Some("D:\\yeni"));
    let again = db.replace_with(&copy, || Ok(()));
    assert!(matches!(again, Err(StoreError::Conflict("already_set_up"))));
}
