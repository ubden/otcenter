//! Recipes and logs of panels: what is kept, what goes, and what they are not.

use std::time::Duration;

use otc_core::ArtifactClass;
use otc_store::*;

const DAY: i64 = 24 * 3_600_000;

struct Plant {
    dir: tempfile::TempDir,
    db: Db,
    vault: Vault,
    archive: Archive,
    device: String,
}

fn panel(name: &str, area: &str) -> DeviceInput {
    DeviceInput {
        area_id: area.into(),
        model_id: "m".into(),
        name: name.into(),
        asset_tag: String::new(),
        note: String::new(),
        driver: Some("ping".into()),
        host: "10.0.0.7".into(),
        port: None,
        options: Default::default(),
        username: String::new(),
        poll_seconds: 15,
        program: None,
    }
}

fn way() -> DataWayInput {
    DataWayInput {
        port: Some(21),
        username: "uploadhis".into(),
        password: Some("gizli".into()),
        ..DataWayInput::usual("hmi-ftp")
    }
}

fn plant() -> Plant {
    let dir = tempfile::tempdir().unwrap();
    let db = Db::open(&dir.path().join("otcenter.db")).unwrap();
    let vault = Vault::open(dir.path()).unwrap();
    let device = db
        .run_blocking(|c| {
            let area = create_area(c, None, "Fabrika")?;
            let id = create_device(c, &panel("Panel", &area.id))?.id;
            set_data_way(c, &vault, &id, &way())?;
            Ok(id)
        })
        .unwrap();
    Plant {
        archive: Archive::new(&dir.path().join("backups")),
        dir,
        db,
        vault,
        device,
    }
}

impl Plant {
    fn arrival(&self, path: &str, kind: DataKind, content: &str, is_longer: bool) -> DataArrival {
        DataArrival {
            path: path.into(),
            kind,
            size: Some(content.len() as u64),
            date: "Dec 28 12:00".into(),
            sha256: self.archive.blobs.put(content.as_bytes()).unwrap(),
            bytes: content.len() as u64,
            is_text: true,
            is_longer,
        }
    }

    fn recipe(&self, path: &str, content: &str) -> Vec<DataChange> {
        self.keep(&[self.arrival(path, DataKind::Recipe, content, false)])
    }

    fn log(&self, path: &str, content: &str, is_longer: bool) -> Vec<DataChange> {
        self.keep(&[self.arrival(path, DataKind::Log, content, is_longer)])
    }

    fn keep(&self, list: &[DataArrival]) -> Vec<DataChange> {
        (self.db)
            .run_blocking(|c| keep_data(c, &self.device, list))
            .unwrap()
    }

    /// What is kept of a file, the oldest first.
    fn kept(&self, path: &str) -> Vec<String> {
        let list = self.db.run_blocking(|c| {
            let file = known_data(c, &self.device)?.remove(path);
            file.map_or(Ok(vec![]), |f| data_contents(c, &f.id))
        });
        let read = |d: &DataContent| self.archive.blobs.get(&d.sha256).unwrap();
        let list = list.unwrap();
        let texts = list.iter().rev().map(|d| read(d).try_into().unwrap());
        texts.collect()
    }

    fn way(&self) -> DataWay {
        (self.db)
            .run_blocking(|c| Ok(data_way(c, &self.device)?.unwrap()))
            .unwrap()
    }

    fn set(&self, input: &DataWayInput) -> DataWay {
        (self.db)
            .run_blocking(|c| set_data_way(c, &self.vault, &self.device, input))
            .unwrap()
    }

    /// One look at the recipes: these came, these stayed on the panel, and these are gone.
    fn look(&self, came: &[(&str, &str)], left: &[&str], gone: &[&str]) -> Look {
        self.look_with(&self.way(), came, left, gone)
    }

    fn look_with(
        &self,
        way: &DataWay,
        came: &[(&str, &str)],
        left: &[&str],
        gone: &[&str],
    ) -> Look {
        let came = came.iter();
        let arrivals: Vec<_> = came
            .map(|(path, content)| self.arrival(path, DataKind::Recipe, content, false))
            .collect();
        let left: Vec<_> = left.iter().map(|path| listed(path)).collect();
        let known = self.db.run_blocking(|c| known_data(c, &self.device));
        let known = known.unwrap();
        let gone: Vec<_> = gone.iter().map(|path| removed(&known[*path])).collect();
        let mut told = vec![];
        let seen = RecipesSeen {
            way,
            arrivals: &arrivals,
            left: &left,
            gone: &gone,
        };
        let keep = |c: &mut _| {
            keep_recipes(c, &self.device, seen, |list| {
                told = named(list);
                serde_json::json!({})
            })
        };
        let (changes, event) = self.db.run_blocking(keep).unwrap();
        assert_eq!(event.is_some(), !told.is_empty());
        Look {
            changes: named(&changes),
            told,
        }
    }

    fn totals(&self) -> (u32, u32) {
        let find = |c: &mut _| {
            let list = data_files(c, &self.device, None, 0, 50)?;
            let totals = data_totals(c, &self.device)?;
            assert_eq!(list.0.len() as u32, list.1);
            assert_eq!(list.1, totals.recipes + totals.logs);
            Ok((totals.recipes, totals.logs))
        };
        self.db.run_blocking(find).unwrap()
    }

    fn sql(&self, sql: &str) {
        self.db.run_blocking(|c| Ok(c.execute_batch(sql)?)).unwrap();
    }

    fn count(&self, table: &str) -> i64 {
        let sql = format!("SELECT count(*) FROM {table}");
        self.db
            .run_blocking(|c| Ok(c.query_row(&sql, [], |r| r.get(0))?))
            .unwrap()
    }
}

/// What was recorded as a change, and what people were told.
#[derive(Debug, PartialEq)]
struct Look {
    changes: Vec<String>,
    told: Vec<String>,
}

/// `+` for a new file, `-` for one that is gone, `~` for a changed one.
fn named(list: &[DataChange]) -> Vec<String> {
    let sign = |c: &DataChange| match c.change {
        ChangeKind::Added => '+',
        ChangeKind::Removed => '-',
        ChangeKind::Changed => '~',
    };
    list.iter()
        .map(|c| format!("{}{}", sign(c), c.path))
        .collect()
}

fn listed(path: &str) -> DataListed {
    DataListed {
        path: path.into(),
        size: Some(1),
        date: String::new(),
    }
}

fn removed(file: &DataFile) -> DataChange {
    DataChange {
        file: file.id.clone(),
        path: file.path.clone(),
        kind: file.kind,
        change: ChangeKind::Removed,
        content: file.latest.as_ref().map(|l| l.id),
        older: None,
        is_news: true,
    }
}

fn look(changes: &[&str], told: &[&str]) -> Look {
    let own = |list: &[&str]| list.iter().map(|s| (*s).to_owned()).collect();
    Look {
        changes: own(changes),
        told: own(told),
    }
}

#[test]
fn what_a_round_leaves_out_is_not_new_in_the_next_one() {
    let p = plant();
    assert!(p.way().begins);
    // The first round takes one of three, and none of them is news.
    assert_eq!(
        p.look(&[("a.csv", "1")], &["b.csv", "c.csv"], &[]),
        look(&["+a.csv"], &[])
    );
    assert!(!p.way().begins);
    assert_eq!(p.totals(), (1, 0), "nobody sees a file without a content");
    // The second one takes the others.
    let second = p.look(&[("a.csv", "1"), ("b.csv", "1")], &["c.csv"], &[]);
    assert_eq!(second, look(&["+b.csv"], &[]));
    // A real change is news, also next to a late one.
    let third = p.look(&[("a.csv", "2"), ("c.csv", "1")], &[], &[]);
    assert_eq!(third, look(&["~a.csv", "+c.csv"], &["~a.csv"]));
    assert_eq!(p.totals(), (3, 0));

    // A new one is told once, whether it could be fetched or not.
    let fourth = p.look(&[("d.csv", "1")], &["a.csv", "e.csv"], &[]);
    assert_eq!(fourth, look(&["+d.csv"], &["+d.csv", "+e.csv"]));
    assert_eq!(p.look(&[], &["e.csv"], &[]), look(&[], &[]));
    assert_eq!(p.look(&[("e.csv", "1")], &[], &[]), look(&["+e.csv"], &[]));
    assert_eq!(
        p.look(&[("e.csv", "2")], &[], &[]),
        look(&["~e.csv"], &["~e.csv"])
    );

    // Left out for a while and changed meanwhile is a change with both contents.
    p.look(&[], &["a.csv"], &[]);
    assert_eq!(
        p.look(&[("a.csv", "3")], &[], &[]),
        look(&["~a.csv"], &["~a.csv"])
    );
    assert_eq!(p.kept("a.csv"), ["1", "2", "3"]);
}

#[test]
fn a_recipe_that_was_only_listed_can_go_and_come_back() {
    let p = plant();
    p.look(&[("a.csv", "1")], &["b.csv"], &[]);
    assert_eq!(
        p.look(&[], &["a.csv"], &["b.csv"]),
        look(&["-b.csv"], &["-b.csv"])
    );
    // Whether the old line is still there or not, it is new again.
    assert_eq!(p.look(&[], &["b.csv"], &[]), look(&[], &["+b.csv"]));
    p.look(&[], &[], &["b.csv"]);
    assert_eq!(
        p.look(&[("b.csv", "1")], &[], &[]),
        look(&["+b.csv"], &["+b.csv"])
    );
    p.look(&[], &["c.csv"], &[]);
    p.look(&[], &[], &["c.csv"]);
    assert_eq!(p.count("data_file"), 3);
    p.db.run_blocking(|c| prune_data(c, now_ms())).unwrap();
    assert_eq!(p.count("data_file"), 2, "nothing is left of the last one");

    // The same for one whose contents are here.
    p.look(&[], &[], &["a.csv"]);
    assert_eq!(p.look(&[], &["a.csv"], &[]), look(&[], &["+a.csv"]));
    assert_eq!(p.look(&[("a.csv", "1")], &[], &[]), look(&[], &[]));
    assert_eq!(p.kept("a.csv"), ["1"]);
}

#[test]
fn with_another_folder_or_other_words_it_begins_anew() {
    let p = plant();
    let input = |folder: &str, words: &[&str]| {
        let mut input = DataWayInput {
            password: None,
            recipe_words: words.iter().map(|w| (*w).into()).collect(),
            ..way()
        };
        input.options.insert("folder".into(), folder.into());
        input
    };
    let usual = ["recipe", "reçete", "recete"];
    p.look(&[("A/r1.csv", "1"), ("A/r2.csv", "1")], &["A/r3.csv"], &[]);
    p.log("A/x.csv", "1", false);
    p.db.run_blocking(|c| note_data_done(c, &p.device, &[]))
        .unwrap();

    // The same look, written in another way, and everything else that can be set.
    let mut same = input(" ", &["RECETE", " Recipe", "reçete", "recipe"]);
    same.options.insert("active".into(), "on".into());
    (same.every_hours, same.keep_days, same.log_events) = (2, None, true);
    let before = p.way();
    let after = p.set(&same);
    assert!(!after.begins && p.count("data_file") == 4);
    same.recipe_words = usual.map(String::from).into();
    assert!(p.set(&same).due_at.unwrap() > now_ms(), "no hurry");
    assert_eq!(p.way().done_at, before.done_at);

    // Another folder: the old files are gone and others are there, and nobody hears of it.
    let begun = p.set(&input("B", &usual));
    assert!(begun.begins && begun.due_at.unwrap() <= now_ms());
    assert_eq!(p.totals(), (2, 1), "nothing is lost");
    let first = p.look(
        &[("B/r1.csv", "1")],
        &["B/r2.csv"],
        &["A/r1.csv", "A/r2.csv"],
    );
    assert_eq!(first, look(&["-A/r1.csv", "-A/r2.csv", "+B/r1.csv"], &[]));
    assert_eq!(
        (p.kept("A/r1.csv"), p.count("event")),
        (vec!["1".into()], 0)
    );
    let next = p.look(&[("B/r1.csv", "2"), ("B/r2.csv", "1")], &[], &[]);
    assert_eq!(next.told, ["~B/r1.csv"]);

    // Other words: a log becomes a recipe, in the first round or in a later one.
    p.log("B/x.csv", "1", false);
    p.log("B/y.csv", "1", false);
    p.db.run_blocking(|c| note_data_done(c, &p.device, &[]))
        .unwrap();
    let begun = p.set(&input("B", &["x"]));
    assert!(begun.begins && begun.due_at.unwrap() <= now_ms());
    assert_eq!(p.look(&[("B/x.csv", "2")], &["B/y.csv"], &[]).told, [""; 0]);
    assert_eq!(p.look(&[("B/y.csv", "2")], &[], &[]).told, [""; 0]);
    assert_eq!(p.look(&[("B/y.csv", "3")], &[], &[]).told, ["~B/y.csv"]);
    assert_eq!(p.kept("B/y.csv"), ["1", "2", "3"]);

    // Settings that change during a round: what it finds says nothing about the new ones.
    let old = p.set(&input("C", &["x"]));
    p.set(&input("D", &["x"]));
    assert_eq!(
        p.look_with(&old, &[("C/x.csv", "1")], &[], &[]).told,
        [""; 0]
    );
    assert!(p.way().begins);
    assert_eq!(p.look(&[("D/x.csv", "1")], &[], &[]).told, [""; 0]);
    assert!(!p.way().begins);
    let old = p.way();
    p.set(&input("E", &["x"]));
    assert_eq!(
        p.look_with(&old, &[("D/x.csv", "2")], &[], &[]).told,
        ["~D/x.csv"]
    );
    assert!(p.way().begins);

    // A refused password still waits for a person, and a deleted device leaves nothing.
    p.db.run_blocking(|c| note_data_failed(c, &p.device, "device_auth", "x", false, &[]))
        .unwrap();
    assert_eq!(p.set(&input("E", &["y"])).due_at, None);
    p.db.run_blocking(|c| {
        delete_device(c, &p.device)?;
        prune_data(c, now_ms())?;
        assert_eq!(setting::<Vec<String>>(c, "data_begins")?, Some(vec![]));
        Ok(())
    })
    .unwrap();
}

#[test]
fn every_changed_recipe_is_kept_and_nothing_else() {
    let p = plant();
    let first = p.recipe("RECIPE/ekmek.csv", "sıcaklık;180\n");
    assert_eq!((first.len(), first[0].change), (1, ChangeKind::Added));
    assert_eq!(p.recipe("RECIPE/ekmek.csv", "sıcaklık;180\n"), []);
    let second = p.recipe("RECIPE/ekmek.csv", "sıcaklık;190\n");
    assert_eq!(second[0].change, ChangeKind::Changed);
    assert_eq!((first[0].older, second[0].older), (None, first[0].content));
    assert_eq!(second[0].file, first[0].file);
    // Back to the first value is a change as well.
    assert_eq!(p.recipe("RECIPE/ekmek.csv", "sıcaklık;180\n").len(), 1);
    assert_eq!(
        p.kept("RECIPE/ekmek.csv"),
        ["sıcaklık;180\n", "sıcaklık;190\n", "sıcaklık;180\n"]
    );
    // Another file, although Windows would take it for the same one.
    p.recipe("RECIPE/EKMEK.csv", "1");
    assert_eq!(p.kept("RECIPE/ekmek.csv").len(), 3);

    // It disappears from the panel, but not from here, and it can come back.
    let id =
        p.db.run_blocking(|c| Ok(known_data(c, &p.device)?["RECIPE/ekmek.csv"].id.clone()));
    p.db.run_blocking(|c| {
        note_data_gone(c, std::slice::from_ref(&id?))?;
        prune_data(c, now_ms() + 10_000 * DAY)
    })
    .unwrap();
    assert_eq!(p.kept("RECIPE/ekmek.csv").len(), 3);
    let back = p.recipe("RECIPE/ekmek.csv", "sıcaklık;180\n");
    assert_eq!(back[0].change, ChangeKind::Added);
    assert_eq!(p.kept("RECIPE/ekmek.csv").len(), 3);

    // None of this is a backup or a program.
    p.db.run_blocking(|c| {
        assert!(versions(c, &p.device)?.is_empty());
        let state = backup_state(c, &p.device)?;
        assert_eq!((state.verified_at, state.changed_at), (None, None));
        assert_eq!(copy_counts(c)?.1, 0);
        Ok(())
    })
    .unwrap();
}

#[test]
fn a_changed_recipe_and_its_event_are_stored_together() {
    let p = plant();
    p.look(&[("a.csv", "1"), ("b.csv", "1")], &[], &[]);
    let known = p.db.run_blocking(|c| known_data(c, &p.device)).unwrap();
    let gone = removed(&known["b.csv"]);
    let list = [p.arrival("a.csv", DataKind::Recipe, "2", false)];
    let told = |list: &[DataChange]| serde_json::json!({ "number": list.len() });
    let way = p.way();
    let keep = |id: &str, gone: &[DataChange]| {
        let seen = RecipesSeen {
            way: &way,
            arrivals: &list,
            left: &[],
            gone,
        };
        p.db.run_blocking(|c| keep_recipes(c, id, seen, told))
    };
    let (changes, event) = keep(&p.device, std::slice::from_ref(&gone)).unwrap();
    let kinds: Vec<_> = changes.iter().map(|c| c.change).collect();
    assert_eq!(kinds, [ChangeKind::Removed, ChangeKind::Changed]);
    let event = event.unwrap();
    assert_eq!(
        (&*event.kind, &event.data["number"]),
        ("data.recipe_changed", &2.into())
    );
    assert_eq!(p.count("event"), 1);
    let known = p.db.run_blocking(|c| known_data(c, &p.device)).unwrap();
    assert!(known["b.csv"].gone_at.is_some());
    // Nothing new, nothing told; and all of it or nothing.
    let (changes, event) = keep(&p.device, &[]).unwrap();
    assert!(changes.is_empty() && event.is_none());
    assert!(keep("no such device", &[]).is_err());
    assert_eq!(p.count("event"), 1);
}

#[test]
fn logs_go_after_their_time_and_do_not_come_back() {
    let p = plant();
    p.log("ALARM/1.csv", "a\n", false);
    p.log("ALARM/1.csv", "a\nb\n", true);
    assert_eq!(p.kept("ALARM/1.csv"), ["a\nb\n"], "it only grew");
    p.log("ALARM/1.csv", "c\n", false);
    assert_eq!(p.kept("ALARM/1.csv"), ["a\nb\n", "c\n"], "it began anew");
    p.recipe("RECIPE/r.csv", "1");
    p.sql("UPDATE data_content SET at = at - 366 * 86400000");
    p.log("ALARM/2.csv", "young", false);

    let pruned = p.db.run_blocking(|c| prune_data(c, now_ms())).unwrap();
    assert_eq!(pruned, std::slice::from_ref(&p.device));
    assert_eq!(p.kept("ALARM/1.csv"), [""; 0]);
    assert_eq!(p.kept("ALARM/2.csv").len(), 1);
    assert_eq!(p.kept("RECIPE/r.csv").len(), 1, "a recipe has no age");
    // It still lies on the panel as it was, so it is known and not kept again.
    assert_eq!(p.log("ALARM/1.csv", "c\n", false), []);
    assert_eq!(p.kept("ALARM/1.csv"), [""; 0]);
    p.log("ALARM/1.csv", "c\nd\n", true);
    assert_eq!(p.kept("ALARM/1.csv"), ["c\nd\n"]);

    // For good means for good.
    p.sql("UPDATE data_content SET at = 0; UPDATE data_way SET keep_days = NULL");
    assert!(
        p.db.run_blocking(|c| prune_data(c, now_ms()))
            .unwrap()
            .is_empty()
    );
    assert_eq!(p.kept("ALARM/1.csv").len(), 1);
}

#[test]
fn a_file_that_is_called_a_recipe_later_is_one() {
    let p = plant();
    p.log("x/firin.csv", "180", false);
    p.recipe("x/firin.csv", "180");
    p.sql("UPDATE data_content SET at = 0");
    p.db.run_blocking(|c| prune_data(c, now_ms())).unwrap();
    assert_eq!(p.kept("x/firin.csv"), ["180"]);
    // And what was a recipe once stays, even as the beginning of a longer log.
    p.log("x/firin.csv", "180;190", true);
    p.sql("UPDATE data_content SET at = 0");
    p.db.run_blocking(|c| prune_data(c, now_ms())).unwrap();
    assert_eq!(p.kept("x/firin.csv"), ["180"]);

    let way =
        p.db.run_blocking(|c| data_way(c, &p.device))
            .unwrap()
            .unwrap();
    for path in [
        "A/RECIPE/1.csv",
        "Reçete 5.txt",
        "REÇETE/a.csv",
        "a/RECİPE.csv",
        "ReceteX.csv",
    ] {
        assert!(way.is_recipe(path), "{path}");
    }
    assert!(!way.is_recipe("ALARM/20261228.csv"));
}

#[test]
fn bytes_go_only_when_nobody_needs_them() {
    let p = plant();
    let blobs = &p.archive.blobs;
    let other =
        p.db.run_blocking(|c| {
            let area = areas(c)?.remove(0);
            Ok(create_device(c, &panel("İkinci", &area.id))?.id)
        })
        .unwrap();
    // The same content at two panels, one in a program, and one that nobody ever recorded.
    let shared = p.arrival("r.csv", DataKind::Recipe, "shared", false);
    let program = p.arrival("p.csv", DataKind::Recipe, "program", false);
    p.keep(&[shared.clone(), program.clone()]);
    p.db.run_blocking(|c| keep_data(c, &other, std::slice::from_ref(&shared)))
        .unwrap();
    p.archive
        .record(
            &p.db,
            NewVersion {
                device_id: other.clone(),
                stream: Stream::Project,
                reason: Reason::Import,
                actor: "ayse".into(),
                note: String::new(),
                identity: None,
                missing: vec![],
                restorable: false,
                by_text: false,
                reader: 1,
                files: vec![NewFile {
                    path: "p.csv".into(),
                    class: ArtifactClass::Recipes,
                    format: "unknown".into(),
                    size: 7,
                    sha256: program.sha256.clone(),
                    texts: None,
                    protected: false,
                }],
            },
        )
        .unwrap();
    let stray = blobs.put(b"stray").unwrap();
    p.db.run_blocking(|c| expect_data(c, &stray)).unwrap();

    let sweep = || {
        let trash =
            p.db.run_blocking(|c| data_trash(c, now_ms() + 1, 100))
                .unwrap();
        for sha in trash {
            let used = p.db.run_blocking(|c| is_object_used(c, &sha)).unwrap();
            if used || blobs.remove_unused(&sha, Duration::ZERO).unwrap() {
                p.db.run_blocking(|c| forget_data_trash(c, &sha)).unwrap();
            }
        }
        [&shared.sha256, &program.sha256, &stray].map(|s| blobs.path(s).unwrap().exists())
    };
    assert_eq!(sweep(), [true, true, false]);
    p.db.run_blocking(|c| delete_device(c, &p.device)).unwrap();
    assert_eq!(
        p.count("data_trash"),
        2,
        "the way of a device takes everything along"
    );
    assert_eq!(sweep(), [true, true, false]);
    p.db.run_blocking(|c| delete_device(c, &other)).unwrap();
    assert!(!sweep()[0]);
    for table in [
        "data_way",
        "data_file",
        "data_content",
        "data_trash",
        "secret",
    ] {
        assert_eq!(p.count(table), 0, "{table}");
    }
}

#[test]
fn a_password_stays_where_it_was_entered() {
    let p = plant();
    let set = |input: DataWayInput| {
        p.db.run_blocking(|c| set_data_way(c, &p.vault, &p.device, &input))
    };
    let fail = |code: &str, again: bool| {
        p.db.run_blocking(|c| note_data_failed(c, &p.device, code, "x", again, &[]))
            .unwrap()
    };
    let now = || {
        p.db.run_blocking(|c| Ok(data_way(c, &p.device)?.unwrap()))
            .unwrap()
    };
    let same = || DataWayInput {
        password: None,
        ..way()
    };
    assert!(now().has_password && now().due_at.is_some());

    // A refused password is no reason to try again, and neither is another pace.
    assert!(fail("device_auth", false));
    assert!(!fail("device_auth", false), "told once");
    assert_eq!((now().due_at, now().failures), (None, 2));
    let w = set(DataWayInput {
        every_hours: 1,
        ..same()
    })
    .unwrap();
    assert_eq!(
        (w.due_at, w.error_code.as_deref()),
        (None, Some("device_auth"))
    );
    let w = set(way()).unwrap();
    assert_eq!((w.failures, w.error_code), (0, None));
    assert!(w.due_at.unwrap() <= now_ms());
    assert_eq!(p.count("secret"), 1, "the old one is gone");

    // The pauses grow, but never beyond the pace.
    let mut last = 0;
    for _ in 0..12 {
        assert_eq!(fail("device_timeout", true), last == 0);
        let pause = now().due_at.unwrap() - now().tried_at.unwrap();
        assert!(pause >= last && pause <= DAY, "{pause}");
        last = pause;
    }
    assert_eq!(last, DAY);
    // Another address deserves another try.
    p.sql("UPDATE device SET host = '10.0.0.8'");
    assert!(now().due_at.unwrap() <= now_ms() && now().failures == 0);

    for other in [
        DataWayInput {
            port: Some(2121),
            ..same()
        },
        DataWayInput {
            username: "x".into(),
            ..same()
        },
    ] {
        assert!(matches!(
            set(other),
            Err(StoreError::Conflict("password_elsewhere"))
        ));
    }
    let w = set(DataWayInput {
        enabled: false,
        ..same()
    })
    .unwrap();
    assert_eq!((w.due_at, w.has_password), (None, true));
    assert!(
        p.db.run_blocking(|c| due_data(c, now_ms() + 99 * DAY))
            .unwrap()
            .is_empty()
    );
    let w = set(DataWayInput {
        password: Some(String::new()),
        ..way()
    })
    .unwrap();
    assert!(!w.has_password);
    assert_eq!(p.count("secret"), 0);

    for bad in [
        DataWayInput {
            every_hours: 0,
            ..same()
        },
        DataWayInput {
            every_hours: 169,
            ..same()
        },
        DataWayInput {
            keep_days: Some(0),
            ..same()
        },
        DataWayInput {
            port: Some(0),
            ..same()
        },
        DataWayInput {
            recipe_words: vec!["x".repeat(61)],
            ..same()
        },
    ] {
        assert!(matches!(set(bad), Err(StoreError::Invalid(_))));
    }
    assert!(p.dir.path().exists());
}

#[test]
fn they_belong_to_a_second_copy() {
    let p = plant();
    let target = CopyTargetInput {
        name: "NAS".into(),
        kind: CopyKind::Folder,
        path: "D:/kopya".into(),
        username: String::new(),
        password: None,
        images: false,
        screens: false,
        daily_at: 180,
        enabled: true,
    };
    let t =
        p.db.run_blocking(|c| save_copy_target(c, &p.vault, None, &target))
            .unwrap()
            .id;
    let waits = || {
        p.db.run_blocking(|c| Ok(copy_target(c, &t)?.waits))
            .unwrap()
    };
    let copy = |items: &[CopyItem]| {
        let there = |i: &CopyItem| CopyFile {
            path: i.path.clone(),
            size: i.size,
            sha256: i.sha256.clone().unwrap(),
        };
        let files: Vec<_> = items.iter().map(there).collect();
        p.db.run_blocking(|c| {
            note_copy_files(c, &t, &files)?;
            note_copy_done(c, &t, now_ms() + 5000, true)
        })
        .unwrap();
    };
    let items = || {
        p.db.run_blocking(|c| copy_items(c, Some(&t), false, false))
            .unwrap()
    };
    copy(&[]);
    assert!(!waits());
    p.log("ALARM/1.csv", "a", false);
    assert!(!waits(), "logs wait for the daily copy");
    p.recipe("RECIPE/1.csv", "b");
    p.recipe("RECIPE/2.csv", "b");
    assert!(waits(), "a recipe goes soon");
    assert_eq!(items().len(), 2, "each content once");
    copy(&items());
    assert!(!waits() && items().is_empty());
}
