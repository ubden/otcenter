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

#[test]
fn jobs_of_a_stopped_server_are_closed() {
    let p = plant();
    p.db.run_blocking(|c| {
        let job = Job {
            id: new_id(),
            kind: JobKind::Backup,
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
            created_at: now_ms(),
            finished_at: None,
        };
        save_job(c, &job)?;
        close_interrupted_jobs(c)?;
        let j = &jobs(c, 10)?[0];
        assert_eq!(
            (j.state, j.error_text.as_deref()),
            (JobState::Failed, Some("interrupted"))
        );
        Ok(())
    })
    .unwrap();
}
