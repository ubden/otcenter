//! Versions: originals, git history and what is said about changes.

use otc_core::{ArtifactClass, Confidence, ErrorKind, Fingerprint};
use otc_store::*;

struct Plant {
    dir: tempfile::TempDir,
    db: Db,
    archive: Archive,
    device: String,
}

fn plant() -> Plant {
    let dir = tempfile::tempdir().unwrap();
    let db = Db::in_memory().unwrap();
    let archive = Archive::new(&dir.path().join("backups"));
    let device = db
        .run_blocking(|c| {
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
        })
        .unwrap();
    Plant {
        dir,
        db,
        archive,
        device,
    }
}

impl Plant {
    fn file(&self, path: &str, raw: &str, text: Option<&str>) -> NewFile {
        NewFile {
            path: path.into(),
            class: ArtifactClass::SourceExport,
            format: "test".into(),
            size: raw.len() as u64,
            sha256: self.archive.blobs.put(raw.as_bytes()).unwrap(),
            texts: text.map(|t| vec![("main.ladder".to_string(), t.to_string())]),
            protected: false,
        }
    }

    fn record(&self, stream: Stream, files: Vec<NewFile>) -> StoreResult<Option<Version>> {
        self.archive.record(
            &self.db,
            NewVersion {
                device_id: self.device.clone(),
                stream,
                reason: Reason::Manual,
                actor: "ayse".into(),
                note: "Hız ayarı".into(),
                identity: None,
                missing: vec![],
                restorable: false,
                by_text: false,
                reader: 1,
                files,
            },
        )
    }
}

#[test]
fn versions_tell_a_changed_file_from_changed_logic() {
    let p = plant();
    let v1 = p
        .record(
            Stream::Project,
            vec![
                p.file("line/a.L5X", "date1 XIC(a)", Some("XIC(a)OTE(b);\n")),
                p.file("line/b.bin", "\u{1}", None),
                p.file("line/c.L5X", "c", Some("NOP();\n")),
            ],
        )
        .unwrap()
        .unwrap();
    assert_eq!((v1.number, v1.files, v1.changes.total), (1, 3, 0));

    // The same content again is not a new version, whatever its order.
    let same = vec![
        p.file("line/c.L5X", "c", Some("NOP();\n")),
        p.file("line/b.bin", "\u{1}", None),
        p.file("line/a.L5X", "date1 XIC(a)", Some("XIC(a)OTE(b);\n")),
    ];
    assert!(p.record(Stream::Project, same).unwrap().is_none());

    let v2 = p
        .record(
            Stream::Project,
            vec![
                p.file("line/a.L5X", "date2 XIC(a)", Some("XIC(a)OTE(b);\n")),
                p.file("line/b.bin", "\u{2}", None),
                p.file("line/d.L5X", "d", Some("NOP();\n")),
            ],
        )
        .unwrap()
        .unwrap();
    let seen: Vec<_> = v2
        .changes
        .files
        .iter()
        .map(|c| (c.path.as_str(), c.kind, c.logic))
        .collect();
    assert_eq!(
        seen,
        [
            ("line/a.L5X", ChangeKind::Changed, Some(false)),
            ("line/b.bin", ChangeKind::Changed, None),
            ("line/c.L5X", ChangeKind::Removed, None),
            ("line/d.L5X", ChangeKind::Added, None),
        ]
    );

    // What was read from the device is a line of its own but shares the numbering.
    let d = p
        .record(Stream::Device, vec![p.file("blocks/OB1.mc7", "x", None)])
        .unwrap()
        .unwrap();
    assert_eq!((d.number, d.changes.total), (3, 0));

    let list = p.db.run_blocking(|c| versions(c, &p.device)).unwrap();
    assert_eq!(list.iter().map(|v| v.number).collect::<Vec<_>>(), [3, 2, 1]);
    let state = p.db.run_blocking(|c| backup_state(c, &p.device)).unwrap();
    assert_eq!(
        (state.device_version, state.project_version, state.automatic),
        (Some(3), Some(2), true)
    );
}

#[test]
fn an_ordinary_git_client_can_read_the_history() {
    let p = plant();
    for text in ["XIC(a)OTE(b);\n", "XIO(a)OTE(b);\n"] {
        p.record(Stream::Project, vec![p.file("line.L5X", text, Some(text))])
            .unwrap()
            .unwrap();
    }
    let dir = p
        .dir
        .path()
        .join("backups/history")
        .join(format!("{}.git", p.device));
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .arg("--git-dir")
            .arg(&dir)
            .args(args)
            .output();
        String::from_utf8(out.expect("git is needed for this test").stdout).unwrap()
    };
    assert_eq!(git(&["fsck", "--strict", "--no-dangling"]).trim(), "");
    let log = git(&["log", "project", "--format=%an|%s"]);
    assert_eq!(
        log,
        "ayse|v2: 1 changed, 0 added, 0 removed\nayse|v1: first version, 1 files\n"
    );
    let diff = git(&["diff", "project~", "project", "--", "text"]);
    assert!(diff.contains("-XIC(a)OTE(b);\n+XIO(a)OTE(b);"), "{diff}");
    let pointer = git(&["show", "project:files/line.L5X"]);
    let sha = pointer
        .lines()
        .nth(1)
        .unwrap()
        .strip_prefix("oid sha256:")
        .unwrap();
    assert_eq!(p.archive.blobs.get(sha).unwrap(), b"XIO(a)OTE(b);\n");
    assert!(git(&["show", "project:manifest.json"]).contains("\"class\": \"B02\""));

    let list = p.db.run_blocking(|c| versions(c, &p.device)).unwrap();
    let repo = p.archive.repo(&p.device).unwrap();
    let texts = repo.texts(&list[1].commit_id).unwrap();
    assert_eq!(
        (texts[0].file.as_str(), texts[0].path.as_str()),
        ("line.L5X", "main.ladder")
    );
    assert_eq!(repo.text(&texts[0].id).unwrap(), "XIC(a)OTE(b);\n");
}

#[test]
fn names_that_leave_their_folder_are_refused() {
    let p = plant();
    for path in [
        "../a",
        "/a",
        "a/../b",
        "C:/a",
        "a\\b",
        ".git/config",
        "a//b",
        "a.",
        "",
    ] {
        let r = p.record(Stream::Project, vec![p.file(path, "x", None)]);
        assert!(matches!(r, Err(StoreError::Invalid("path"))), "{path}");
    }
    for (a, b) in [("a", "a"), ("a", "a/b"), ("a/b/c", "a/b")] {
        let both = vec![
            p.file(a, "x", None),
            p.file(b, "y", None),
            p.file("a-b", "", None),
        ];
        assert!(p.record(Stream::Project, both).is_err(), "{a} {b}");
    }
    assert!(p.archive.repo("../x").is_err());
}

#[test]
fn a_failure_is_news_only_once() {
    let p = plant();
    p.db.run_blocking(|c| {
        assert!(note_failure(c, &p.device, ErrorKind::Timeout, "t")?);
        assert!(!note_failure(c, &p.device, ErrorKind::Timeout, "t")?);
        assert!(note_failure(c, &p.device, ErrorKind::Protected, "p")?);
        assert_eq!(backup_state(c, &p.device)?.failures, 3);
        let print = Fingerprint {
            method: "m".into(),
            value: "v".into(),
            confidence: Confidence::Hint,
            parts: Default::default(),
        };
        note_success(c, &p.device, Some(&print))?;
        let s = backup_state(c, &p.device)?;
        assert_eq!(
            (s.failures, s.error_kind, s.fingerprint),
            (0, None, Some(print))
        );
        Ok(())
    })
    .unwrap();
}

#[test]
fn a_look_tells_another_program_from_the_first_one_seen() {
    let p = plant();
    let print = |method: &str, value: &str, confidence| Fingerprint {
        method: method.into(),
        value: value.into(),
        confidence,
        parts: Default::default(),
    };
    let exact = |value| print("checksum", value, Confidence::Exact);
    p.db.run_blocking(|c| {
        let state = || backup_state(c, &p.device);
        assert!(!state()?.is_watched);
        assert_eq!(note_look(c, &p.device, &exact("a"))?, None);
        assert_eq!(note_look(c, &p.device, &exact("a"))?, None);
        let first = state()?;
        assert!(first.is_watched && first.changed_at.is_none() && first.checked_at.is_some());

        assert_eq!(note_look(c, &p.device, &exact("b"))?, Some(exact("a")));
        let changed = state()?;
        let at = changed.changed_at.unwrap();
        assert!(changed.change_is_sure);
        // It stays open while nothing new happens, and only the change that was seen is settled.
        assert_eq!(note_look(c, &p.device, &exact("b"))?, None);
        assert_eq!(state()?.changed_at, Some(at));
        let other = settle_change(c, &p.device, at - 1);
        assert!(matches!(other, Err(StoreError::Conflict("changed_again"))));
        settle_change(c, &p.device, at)?;
        assert_eq!(state()?.changed_at, None);

        // Another way of looking begins anew.
        let hint = |value| print("counter", value, Confidence::Hint);
        assert_eq!(note_look(c, &p.device, &hint("1"))?, None);
        assert_eq!(state()?.changed_at, None);
        assert_eq!(note_look(c, &p.device, &hint("2"))?, Some(hint("1")));
        assert!(!state()?.change_is_sure);
        // A complete reading answers it.
        std::thread::sleep(std::time::Duration::from_millis(5));
        note_success(c, &p.device, Some(&hint("2")))?;
        assert_eq!(state()?.changed_at, None);
        Ok(())
    })
    .unwrap();
}

#[test]
fn watched_folders_get_distinct_places_in_a_version() {
    let p = plant();
    p.db.run_blocking(|c| {
        let (b, key) = create_bridge(c, "Mühendislik PC")?;
        assert_eq!(bridge_by_key(c, &key, "PC-7", "0.1.0")?.unwrap().id, b.id);
        assert!(bridge_by_key(c, "wrong", "", "")?.is_none());
        let add = |path: &str, bridge: Option<&str>| {
            let input = WatchInput {
                bridge_id: bridge.map(Into::into),
                path: path.into(),
                pattern: String::new(),
                tool: String::new(),
            };
            create_watch(c, &p.device, &input).map(|w| w.prefix)
        };
        assert_eq!(add("D:\\Projeler\\Hat 1\\", None)?, "Hat 1");
        assert_eq!(add("E:/yedek/hat 1", Some(&b.id))?, "hat 1 2");
        assert_eq!(add("D:\\", None)?, "D");
        assert!(add("x", Some("nobody")).is_err());
        delete_bridge(c, &b.id)?;
        assert_eq!(watches(c)?.len(), 2);
        Ok(())
    })
    .unwrap();
}

fn running_job(p: &Plant, kind: JobKind, id: &str, created_at: i64) -> Job {
    Job {
        id: id.into(),
        kind,
        device_id: Some(p.device.clone()),
        reason: Reason::Schedule,
        actor: String::new(),
        state: JobState::Running,
        done: 1,
        total: 5,
        step: "OB1".into(),
        error_kind: None,
        error_text: None,
        result: serde_json::json!({}),
        created_at,
        finished_at: None,
    }
}

#[test]
fn backups_do_not_hide_the_work_with_a_card() {
    let p = plant();
    p.db.run_blocking(|c| {
        save_job(c, &running_job(&p, JobKind::CardWrite, "card", 1))?;
        for n in 0..5 {
            save_job(
                c,
                &running_job(&p, JobKind::Backup, &format!("b{n}"), 10 + n),
            )?;
        }
        let ids: Vec<_> = jobs(c, 3)?.into_iter().map(|j| j.id).collect();
        assert_eq!(ids, ["b4", "b3", "b2", "card"]);
        Ok(())
    })
    .unwrap();
}

#[test]
fn jobs_of_a_stopped_server_are_closed() {
    let p = plant();
    p.db.run_blocking(|c| {
        save_job(c, &running_job(&p, JobKind::Backup, "b", now_ms()))?;
        close_interrupted_jobs(c)?;
        let j = &jobs(c, 10)?[0];
        assert_eq!(
            (j.state, j.error_text.as_deref()),
            (JobState::Failed, Some("interrupted"))
        );
        assert_eq!(interrupted_jobs(c, &[JobKind::Backup])?.len(), 1);
        assert!(interrupted_jobs(c, &[JobKind::Load])?.is_empty());
        Ok(())
    })
    .unwrap();
}

#[test]
fn a_board_keeps_its_address_and_its_job_numbers_only_grow() {
    let p = plant();
    p.db.run_blocking(|c| {
        let d = p.device.as_str();
        assert!(matches!(
            next_load_number(c, d),
            Err(StoreError::NotFound("board"))
        ));
        assert_eq!(board_mac(c, d)?, None);
        assert_eq!(note_board(c, d, "34:85:18:00:11:22")?, "34:85:18:00:11:22");
        // A board that answers later under the same name does not take its place.
        assert_eq!(note_board(c, d, "34:85:18:99:99:99")?, "34:85:18:00:11:22");

        // As after a restored backup, or for a device that was added again: the board may
        // have seen every number up to now.
        let first = next_load_number(c, d)?;
        assert!(first >= (now_ms() / 1000) as u64 - 1);
        assert!(next_load_number(c, d)? > first);
        // The clock was far ahead and was set right.
        c.execute("UPDATE board SET load_number = 9000000000", [])?;
        assert_eq!(next_load_number(c, d)?, 9_000_000_001);
        assert_eq!(next_load_number(c, d)?, 9_000_000_002);
        c.execute("UPDATE board SET load_number = ?1", [(1_i64 << 53) - 2])?;
        assert_eq!(next_load_number(c, d)?, (1 << 53) - 1);
        let over = next_load_number(c, d);
        assert!(matches!(over, Err(StoreError::Invalid(_))), "{over:?}");
        Ok(())
    })
    .unwrap();
}

#[test]
fn a_load_of_our_own_is_no_foreign_change() {
    let p = plant();
    p.db.run_blocking(|c| {
        let d = p.device.as_str();
        let print = |value: &str| Fingerprint {
            method: "elf-sha256".into(),
            value: value.into(),
            confidence: Confidence::Exact,
            parts: Default::default(),
        };
        assert!(note_look(c, d, &print("a"))?.is_none());
        assert!(note_look(c, d, &print("b"))?.is_some(), "a foreign one");
        assert!(backup_state(c, d)?.changed_at.is_some());
        expect_new_program(c, d)?;
        let state = backup_state(c, d)?;
        assert_eq!(state.changed_at, None);
        assert_eq!(state.checked_at, None, "the next look is due at once");
        assert!(note_look(c, d, &print("c"))?.is_none(), "our own");
        assert!(note_look(c, d, &print("a"))?.is_some());
        Ok(())
    })
    .unwrap();
}

#[test]
fn the_history_knows_what_a_board_runs() {
    let p = plant();
    let old = p.file("board.bin", "old", None);
    let v1 = p.record(Stream::Project, vec![old]).unwrap().unwrap();
    let new = p.file("board.bin", "new", None);
    let other = p.file("notes.bin", "x", None);
    let v2 = p.record(Stream::Project, vec![new, other]).unwrap();
    let v2 = v2.unwrap();
    p.db.run_blocking(|c| {
        let d = p.device.as_str();
        let format = version_files(c, &v1.id)?[0].format.clone();
        let files: Vec<_> = files_of_format(c, d, &format)?
            .into_iter()
            .map(|(version, f)| (version == v2.id, f.path))
            .collect();
        let expected = [
            (true, "board.bin"),
            (true, "notes.bin"),
            (false, "board.bin"),
        ];
        assert_eq!(files, expected.map(|(new, path)| (new, path.to_string())));

        assert_eq!(running_program(c, d)?, None);
        note_board(c, d, "34:85:18:00:11:22")?;
        assert_eq!(running_program(c, d)?.unwrap().elf, None);
        assert!(note_program(c, d, Some("3f"), Some(&v1.id))?);
        assert!(!note_program(c, d, Some("3f"), Some(&v1.id))?);
        let runs = running_program(c, d)?.unwrap();
        assert_eq!((runs.version, runs.number), (Some(v1.id.clone()), Some(1)));
        // A program that no version holds, and then one that nobody has seen.
        assert!(note_program(c, d, Some("4e"), None)?);
        assert!(note_program(c, d, None, None)?);
        let runs = running_program(c, d)?.unwrap();
        assert_eq!((runs.version, runs.number, runs.elf), (None, None, None));
        delete_device(c, d)
    })
    .unwrap();
}

#[test]
fn images_of_cards_belong_to_their_device() {
    let p = plant();
    let image = CardImage {
        id: new_id(),
        device_id: p.device.clone(),
        at: 5,
        actor: "ayse".into(),
        origin: CardImageOrigin::Card,
        size: 32 << 30,
        sha256: "ab".into(),
        unreadable: vec![(4096, 8192)],
        card: "Generic SD Reader".into(),
        kind: ImageKind::Raw,
        program: String::new(),
        content: Some(CardContent::Simatic),
        note: "Bakım öncesi".into(),
        proven_at: None,
        proven_by: None,
    };
    let newer = CardImage {
        id: new_id(),
        at: 6,
        content: None,
        origin: CardImageOrigin::Upload,
        kind: ImageKind::Wim,
        program: "wimlib · PC-3".into(),
        ..image.clone()
    };
    p.db.run_blocking(|c| {
        add_card_image(c, &image)?;
        add_card_image(c, &newer)?;
        assert_eq!(card_images(c, &p.device)?, [newer.clone(), image.clone()]);

        set_card_image_note(c, &image.id, " Yedek kart ")?;
        prove_card_image(c, &image.id, "mehmet")?;
        // Work that is finished a second time after a restart changes nothing.
        add_card_image(c, &image)?;
        let now = card_image(c, &image.id)?;
        assert_eq!(
            (&*now.note, now.proven_by.as_deref()),
            ("Yedek kart", Some("mehmet"))
        );
        assert!(now.proven_at.is_some());

        let long = "x".repeat(2001);
        assert!(matches!(
            set_card_image_note(c, &image.id, &long),
            Err(StoreError::Invalid("note"))
        ));
        assert!(set_card_image_note(c, "none", "").is_err());
        let orphan = CardImage {
            id: new_id(),
            device_id: "none".into(),
            ..image.clone()
        };
        assert!(add_card_image(c, &orphan).is_err());
        delete_device(c, &p.device)?;
        assert!(card_image(c, &image.id).is_err());
        Ok(())
    })
    .unwrap();
}
