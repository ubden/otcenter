use std::collections::BTreeMap;

use otc_core::{Condition, Diagnostic, RunMode, Severity, Text};
use otc_store::*;
use serde_json::json;

const PASSWORD: &str = "uzun-bir-parola";

fn input(area: &Area, name: &str) -> DeviceInput {
    DeviceInput {
        area_id: area.id.clone(),
        model_id: "siemens.s7-300.cpu-315-2-pn-dp".into(),
        name: name.into(),
        asset_tag: String::new(),
        note: String::new(),
        driver: Some("s7".into()),
        host: "10.0.0.5".into(),
        port: None,
        options: BTreeMap::from([("slot".into(), "2".into())]),
        username: String::new(),
        poll_seconds: 15,
        program: None,
    }
}

#[test]
fn devices_round_trip_and_reject_unsafe_hosts() {
    let db = Db::in_memory().unwrap();
    db.run_blocking(|c| {
        let area = create_area(c, None, " Dolum ")?;
        assert_eq!(area.name, "Dolum");
        let d = create_device(c, &input(&area, "Dolum PLC"))?;
        assert_eq!(devices(c)?.len(), 1);
        assert_eq!(d.options["slot"], "2");
        for host in ["10.0.0.5; rm -rf /", "a b", "$(x)", "..\\x"] {
            let bad = DeviceInput {
                host: host.into(),
                ..input(&area, "x")
            };
            assert!(
                matches!(create_device(c, &bad), Err(StoreError::Invalid("host"))),
                "{host}"
            );
        }
        assert!(matches!(
            delete_area(c, &area.id),
            Err(StoreError::Conflict("area_not_empty"))
        ));
        delete_device(c, &d.id)?;
        delete_area(c, &area.id)
    })
    .unwrap();
}

#[test]
fn a_device_can_have_a_way_of_its_own_to_its_program() {
    let dir = tempfile::tempdir().unwrap();
    let vault = Vault::open(dir.path()).unwrap();
    let db = Db::in_memory().unwrap();
    db.run_blocking(|c| {
        let area = create_area(c, None, "Dolum")?;
        let plain = input(&area, "Dolum PLC");
        let both = DeviceInput {
            program: Some(ProgramWay {
                driver: "ftp".into(),
                username: "oku".into(),
                // Nobody can claim a password that was never stored.
                has_password: true,
                ..ProgramWay::default()
            }),
            ..plain.clone()
        };
        let d = create_device(c, &both)?;
        assert!(d.program.as_ref().is_some_and(|p| !p.has_password));
        assert_eq!(d.program_driver(), Some("ftp"));
        assert_eq!(create_device(c, &plain)?.program_driver(), Some("s7"));

        let secrets = |c: &rusqlite::Connection| {
            c.query_row("SELECT count(*) FROM secret", [], |r| r.get::<_, u32>(0))
        };
        for (way, password) in [(Way::Device, "bir"), (Way::Program, "iki")] {
            let id = vault.put(c, password)?;
            set_device_secret(c, &d.id, way, Some(&id))?;
        }
        set_program_port(c, "10.0.0.5", 2121)?;
        let d = device(c, &d.id)?;
        let way = d.program.unwrap();
        assert_eq!(
            (way.port, d.port, way.has_password),
            (Some(2121), None, true)
        );
        assert_eq!(vault.get(c, &way.secret_id.unwrap())?, "iki");
        assert_eq!(vault.get(c, &d.secret_id.unwrap())?, "bir");

        // Another name keeps both passwords, and a way that is gone takes its own along.
        assert!(
            update_device(c, &d.id, &both)?
                .program
                .unwrap()
                .has_password
        );
        assert_eq!(secrets(c)?, 2);
        assert!(update_device(c, &d.id, &plain)?.program.is_none());
        assert_eq!(secrets(c)?, 1);
        delete_device(c, &d.id)?;
        assert_eq!(secrets(c)?, 0);

        let alone = DeviceInput {
            driver: None,
            ..both
        };
        assert!(matches!(
            create_device(c, &alone),
            Err(StoreError::Invalid("program"))
        ));
        Ok(())
    })
    .unwrap();
}

#[test]
fn a_plain_model_and_driver_are_replaced_and_chosen_ones_stay() {
    let db = Db::in_memory().unwrap();
    db.run_blocking(|c| {
        let area = create_area(c, None, "Dolum")?;
        let add = |name: &str, host: &str, model: &str| {
            create_device(
                c,
                &DeviceInput {
                    host: host.into(),
                    model_id: model.into(),
                    ..input(&area, name)
                },
            )
        };
        add("a", "127.77.0.12", "plain")?;
        add("b", "127.77.0.12", "chosen")?;
        add("c", "127.77.0.13", "plain")?;
        replace_model(c, "127.77.0.12", "plain", "drawn")?;
        let models: Vec<_> = devices(c)?.into_iter().map(|d| d.model_id).collect();
        assert_eq!(models, ["drawn", "chosen", "plain"]);
        replace_driver(c, "127.77.0.12", "modbus", "other")?;
        replace_driver(c, "127.77.0.13", "s7", "other")?;
        let drivers: Vec<_> = devices(c)?.into_iter().filter_map(|d| d.driver).collect();
        assert_eq!(drivers, ["s7", "s7", "other"]);
        Ok(())
    })
    .unwrap();
}

#[test]
fn placing_is_all_or_nothing_and_follows_the_area_tree() {
    let db = Db::in_memory().unwrap();
    db.run_blocking(|c| {
        let plant = create_area(c, None, "Fabrika")?;
        let line = create_area(c, Some(&plant.id), "Hat 1")?;
        let other = create_area(c, Some(&plant.id), "Hat 2")?;
        let d = create_device(c, &input(&line, "P"))?;
        let on = |a: &Area| Placement {
            area_id: a.id.clone(),
            device_id: d.id.clone(),
            x: Some(10.0),
            y: Some(20.0),
        };
        assert!(matches!(
            place_devices(c, &[on(&line), on(&other)]),
            Err(StoreError::Invalid("placement"))
        ));
        assert!(placements(c)?.is_empty());
        place_devices(c, &[on(&line), on(&plant)])?;
        assert_eq!(placements(c)?.len(), 2);

        update_device(c, &d.id, &input(&other, "P"))?;
        assert_eq!(
            placements(c)?,
            [on(&plant)],
            "only the shared drawing keeps the device"
        );
        place_devices(
            c,
            &[Placement {
                x: None,
                ..on(&plant)
            }],
        )?;
        assert!(placements(c)?.is_empty());
        Ok(())
    })
    .unwrap();
}

#[test]
fn logins_sessions_and_the_last_admin() {
    let db = Db::in_memory().unwrap();
    db.run_blocking(|c| {
        assert!(!has_users(c)?);
        assert!(matches!(
            create_user(c, "admin", "A", "kisa", Role::Admin),
            Err(StoreError::Invalid("password_too_short"))
        ));
        let admin = create_user(c, "admin", "Yönetici", PASSWORD, Role::Admin)?;
        assert!(matches!(
            create_user(c, "ADMIN", "B", PASSWORD, Role::Viewer),
            Err(StoreError::Conflict("username_taken"))
        ));
        assert!(verify_login(c, "admin", "yanlis-parola")?.is_none());
        assert!(verify_login(c, "kimse", PASSWORD)?.is_none());
        assert_eq!(verify_login(c, "Admin", PASSWORD)?.unwrap().id, admin.id);

        let token = start_session(c, &admin.id)?;
        assert_eq!(session_user(c, &token)?.unwrap().id, admin.id);
        assert!(session_user(c, "tahmin")?.is_none());
        assert!(matches!(
            update_user(c, &admin.id, Role::Viewer, false),
            Err(StoreError::Conflict("last_admin"))
        ));

        set_password(c, &admin.id, "yeni-uzun-parola")?;
        assert!(
            session_user(c, &token)?.is_none(),
            "a new password ends old sessions"
        );

        // Who signed in under a name before it was given away does not count for the next one.
        let c = &*c;
        let again = || create_user(c, "ayse", "Ayşe", PASSWORD, Role::Admin);
        let last = || -> StoreResult<_> {
            let all = accounts(c)?;
            let own = all.into_iter().find(|a| a.user.username == "ayse");
            Ok(own.map(|a| a.last_login))
        };
        let other = again()?;
        assert_eq!(last()?, Some(None));
        audit(c, "ayse", "login", "", json!({}))?;
        let at = last()?.flatten().unwrap();
        assert!(at >= other.created_at);
        let token = start_session(c, &other.id)?;
        delete_user(c, &other.id)?;
        assert!(session_user(c, &token)?.is_none() && last()?.is_none());
        while now_ms() <= at {}
        again()?;
        assert_eq!(last()?, Some(None));

        let ayse = users(c)?.into_iter().find(|u| u.id != admin.id).unwrap();
        update_user(c, &ayse.id, Role::Admin, true)?;
        assert!(matches!(
            delete_user(c, &admin.id),
            Err(StoreError::Conflict("last_admin"))
        ));
        delete_user(c, &ayse.id)?;
        Ok(())
    })
    .unwrap();
    assert!(Role::Viewer < Role::Operator && Role::Engineer < Role::Admin);
}

#[test]
fn audit_trail_reveals_tampering() {
    let db = Db::in_memory().unwrap();
    db.run_blocking(|c| {
        for i in 0..4 {
            audit(
                c,
                "admin",
                "device.create",
                &format!("d{i}"),
                json!({ "n": i }),
            )?;
        }
        assert_eq!(verify_audit(c)?, None);
        c.execute("UPDATE audit SET actor = 'baskasi' WHERE id = 2", [])?;
        assert_eq!(verify_audit(c)?, Some(2));
        c.execute("UPDATE audit SET actor = 'admin' WHERE id = 2", [])?;
        c.execute("DELETE FROM audit WHERE id = 3", [])?;
        assert_eq!(verify_audit(c)?, Some(4));
        Ok(())
    })
    .unwrap();
}

#[test]
fn status_and_events_survive_a_round_trip() {
    let db = Db::in_memory().unwrap();
    db.run_blocking(|c| {
        let area = create_area(c, None, "A")?;
        let d = create_device(c, &input(&area, "P"))?;
        let s = DeviceStatus {
            device_id: d.id.clone(),
            condition: Condition::Warning,
            mode: RunMode::Stop,
            latency_ms: Some(4),
            error_kind: None,
            error_text: None,
            identity: None,
            diagnostics: vec![],
            metrics: vec![],
            checked_at: 1000,
            last_seen: Some(1000),
            since: 900,
            told: Told {
                warnings: vec![Standing {
                    code: "battery".into(),
                    text: Text::new("pil", "battery"),
                    since: 700,
                }],
                mode: RunMode::Stop,
                ..Told::default()
            },
        };
        save_status(c, &s)?;
        let back = status(c, &d.id)?.unwrap();
        assert_eq!(
            (back.condition, back.mode, back.since),
            (Condition::Warning, RunMode::Stop, 900)
        );
        assert_eq!(back.told, s.told);
        // Stored by an older version.
        let warning = Diagnostic {
            severity: Severity::Warning,
            code: "leak".into(),
            text: Text::new("su", "water"),
        };
        c.execute(
            "UPDATE device_status SET told = NULL, diagnostics = ?1",
            [serde_json::to_string(&[warning])?],
        )?;
        let old = status(c, &d.id)?.unwrap().told;
        assert_eq!((old.faults.len(), old.warnings[0].since), (0, 900));
        assert_eq!(old.mode, RunMode::Stop);
        // A form that nobody knows hides neither this device nor the others.
        c.execute(
            r#"UPDATE device_status SET told = '{"fault": 123, "warnings": ["leak"]}'"#,
            [],
        )?;
        assert_eq!(statuses(c)?[0].told, old);
        forget_findings(c, &d.id)?;
        let blank = status(c, &d.id)?.unwrap();
        assert_eq!(
            (blank.condition, blank.told),
            (Condition::Unknown, Told::default())
        );
        assert_eq!((blank.last_seen, blank.diagnostics.len()), (Some(1000), 0));
        assert_eq!(samples(c, &d.id, 0)?.len(), 1);
        assert_eq!(prune_samples(c, 2000)?, 1);

        let e = add_event(
            c,
            Some(&d.id),
            "device.stopped",
            Severity::Warning,
            json!({}),
        )?;
        assert_eq!(acknowledge_events(c, &[e.id, 999], "admin")?, 1);
        assert_eq!(acknowledge_events(c, &[e.id], "somebody")?, 0);
        assert_eq!(
            events(c, Some(&d.id), None, 10)?[0]
                .acknowledged_by
                .as_deref(),
            Some("admin")
        );
        Ok(())
    })
    .unwrap();
}

#[test]
fn vault_keeps_secrets_and_recovers_on_another_computer() {
    let dir = tempfile::tempdir().unwrap();
    let vault = Vault::open(dir.path()).unwrap();
    let db = Db::in_memory().unwrap();
    let id = db.run_blocking(|c| vault.put(c, "plc-parolası")).unwrap();
    let raw: Vec<u8> = db
        .run_blocking(|c| Ok(c.query_row("SELECT ciphertext FROM secret", [], |r| r.get(0))?))
        .unwrap();
    assert!(!raw.windows(3).any(|w| w == b"plc"));

    let reopened = Vault::open(dir.path()).unwrap();
    assert_eq!(
        db.run_blocking(|c| reopened.get(c, &id)).unwrap(),
        "plc-parolası"
    );

    let code = vault.create_recovery_code(dir.path()).unwrap();
    std::fs::remove_file(dir.path().join("master.key")).unwrap();
    assert!(
        Vault::recover(
            dir.path(),
            "00000-00000-00000-00000-00000-00000-00000-00000"
        )
        .is_err()
    );
    let recovered = Vault::recover(dir.path(), &code.to_lowercase()).unwrap();
    assert_eq!(
        db.run_blocking(|c| recovered.get(c, &id)).unwrap(),
        "plc-parolası"
    );
    assert_eq!(recovered.derive("repository"), vault.derive("repository"));
    assert_ne!(vault.derive("repository"), vault.derive("other"));
}

#[test]
fn a_secret_of_the_installation_is_made_once() {
    let dir = tempfile::tempdir().unwrap();
    let vault = Vault::open(dir.path()).unwrap();
    let path = dir.path().join("otcenter.db");
    let db = Db::open(&path).unwrap();
    let make = || Ok("-----BEGIN PRIVATE KEY-----".to_string());
    let key = db.run_blocking(|c| vault.own(c, "a_key", make)).unwrap();
    drop(db);
    let db = Db::open(&path).unwrap();
    let again = db.run_blocking(|c| vault.own(c, "a_key", || panic!("made again")));
    assert_eq!(again.unwrap(), key);
    // Neither the database nor a copy of it shows the secret.
    db.run_blocking(|c| {
        c.execute("VACUUM INTO ?1", [dir.path().join("copy.db").to_str()])?;
        Ok(())
    })
    .unwrap();
    for file in ["otcenter.db", "otcenter.db-wal", "copy.db"] {
        let raw = std::fs::read(dir.path().join(file)).unwrap();
        assert!(!raw.windows(11).any(|w| w == b"PRIVATE KEY"), "{file}");
    }
    // It belongs to this installation: with another master key it is lost, not replaced.
    let other = Vault::open(&dir.path().join("other")).unwrap();
    assert!(db.run_blocking(|c| other.own(c, "a_key", make)).is_err());
}

#[tokio::test]
async fn reopening_a_database_keeps_its_data() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("otcenter.db");
    let db = Db::open(&path).unwrap();
    db.run(|c| create_area(c, None, "Kalıcı")).await.unwrap();
    db.snapshot(dir.path().join("copy.db")).await.unwrap();
    drop(db);
    for file in ["otcenter.db", "copy.db"] {
        let db = Db::open(&dir.path().join(file)).unwrap();
        assert_eq!(db.run(|c| areas(c)).await.unwrap()[0].name, "Kalıcı");
    }
}

/// Hundreds of other events have come since, and nobody has looked.
#[test]
fn what_waits_for_a_person_is_found_however_old_it_is() {
    let db = Db::in_memory().unwrap();
    db.run_blocking(|c| {
        let area = create_area(c, None, "Kazan")?;
        let d = create_device(c, &input(&area, "Kazan"))?;
        let mine = Some(d.id.as_str());
        let tell = |device, kind: &str, severity| -> StoreResult<i64> {
            Ok(add_event(c, device, kind, severity, json!({}))?.id)
        };
        let fault = tell(mine, "device.fault", Severity::Fault)?;
        let seen = tell(mine, "device.warning", Severity::Warning)?;
        let way = tell(None, "way.lost", Severity::Fault)?;
        for _ in 0..20 {
            tell(None, "way.back", Severity::Info)?;
        }
        let new = tell(mine, "device.warning", Severity::Warning)?;
        acknowledge_events(c, &[seen], "admin")?;

        let ids = |list: &[Event]| list.iter().map(|e| e.id).collect::<Vec<_>>();
        let first = event_page(c, None, None, 10)?;
        assert_eq!((first.events.len(), first.events[0].id), (10, new));
        assert_eq!((ids(&first.waiting), first.cut), (vec![way, fault], false));
        assert_eq!(ids(&event_page(c, mine, None, 1)?.waiting), [fault]);
        // Nothing twice when all of it is on the page.
        assert!(event_page(c, None, None, 100)?.waiting.is_empty());

        let mut all = ids(&first.events);
        while let Some(last) = all.last().copied() {
            let next = event_page(c, None, Some(last), 10)?;
            assert!(next.waiting.is_empty() && !next.cut);
            if next.events.is_empty() {
                break;
            }
            all.extend(ids(&next.events));
        }
        assert_eq!(all, (1..=new).rev().collect::<Vec<_>>());

        for _ in 0..MOST_WAITING {
            add_event(c, None, "way.lost", Severity::Fault, json!({}))?;
        }
        let first = event_page(c, None, None, 1)?;
        assert_eq!((first.waiting.len(), first.cut), (MOST_WAITING, true));
        assert_eq!(first.waiting[0].id, first.events[0].id - 1);
        Ok(())
    })
    .unwrap();
}
