//! The program itself, as OTCenter starts it, with files in place of cards.

use std::{
    ffi::OsStr,
    fs,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
};

use serde_json::Value;
use tempfile::TempDir;

const MB: usize = 1 << 20;

struct Bench {
    dir: TempDir,
    cards: Vec<PathBuf>,
}

impl Bench {
    /// Cards of these sizes in megabytes, with the numbers 1000, 1001 and so on.
    fn new(sizes: &[usize]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let cards = sizes.iter().enumerate().map(|(n, size)| {
            let path = dir.path().join(format!("card {n}.card"));
            let mut x = n as u32 + 1;
            let data: Vec<u8> = (0..size * MB / 4)
                .flat_map(|_| {
                    x = x.wrapping_mul(1_103_515_245).wrapping_add(12345);
                    x.to_le_bytes()
                })
                .collect();
            fs::write(&path, data).unwrap();
            path
        });
        let cards = cards.collect();
        Self { dir, cards }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn command(&self, args: &[&dyn AsRef<OsStr>]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_otcenter-card"));
        c.arg("--trial-only");
        for card in &self.cards {
            c.arg("--trial-card").arg(card);
        }
        c.args(args.iter().map(|a| a.as_ref()));
        c
    }

    /// The last line of the answer.
    fn run(&self, args: &[&dyn AsRef<OsStr>]) -> Value {
        let out = self.command(args).output().unwrap();
        let text = String::from_utf8(out.stdout).unwrap();
        serde_json::from_str(text.lines().last().unwrap()).unwrap()
    }

    fn start(&self, args: &[&dyn AsRef<OsStr>]) -> Child {
        self.command(args)
            .arg("--watch-input")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap()
    }

    fn token(&self, card: &str) -> String {
        let shown = self.run(&[&"show", &card]);
        shown["token"].as_str().unwrap().into()
    }

    fn is_left(&self, name: &str) -> bool {
        self.path(name).exists() || self.path(&format!("{name}.json")).exists()
    }
}

/// Reads answers until one tells about this stage.
fn until(child: &mut Child, stage: &str) -> BufReader<std::process::ChildStdout> {
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    while !line.contains(stage) {
        line.clear();
        assert!(out.read_line(&mut line).unwrap() > 0, "no {stage}");
    }
    out
}

fn last(out: BufReader<std::process::ChildStdout>) -> Value {
    serde_json::from_str(&out.lines().last().unwrap().unwrap()).unwrap()
}

#[test]
fn a_card_is_copied_and_written_back() {
    let b = Bench::new(&[4, 5]);
    let list = b.run(&[&"list"]);
    assert_eq!(list["access"], "ready");
    for (n, d) in (1000..).zip(list["disks"].as_array().unwrap()) {
        assert_eq!(
            (&d["refused"], &d["disk"]["number"]),
            (&Value::Null, &n.into())
        );
        assert_eq!(d["disk"]["bus"], "virtual");
    }
    assert_eq!(list["disks"].as_array().unwrap().len(), 2);

    let image = b.path("a.img");
    assert_eq!(b.run(&[&"read", &"1000", &image])["event"], "done");
    let first = fs::read(&b.cards[0]).unwrap();
    assert_eq!(fs::read(&image).unwrap(), first);

    let (saved, before) = (b.path("before.img"), fs::read(&b.cards[1]).unwrap());
    let write = |token: &str| {
        let token = token.to_owned();
        b.run(&[
            &"write",
            &"1001",
            &image,
            &"--token",
            &token,
            &"--save-current",
            &saved,
        ])
    };
    let token = b.token("1001");
    let mut other = before.clone();
    other[77] ^= 1;
    fs::write(&b.cards[1], &other).unwrap();
    assert_eq!(write(&token)["code"], "changed");
    assert_eq!(fs::read(&b.cards[1]).unwrap(), other);
    assert!(!b.is_left("before.img"));

    let done = write(&b.token("1001"));
    assert_eq!(done["event"], "done", "{done}");
    let now = fs::read(&b.cards[1]).unwrap();
    assert!(now[..first.len()] == first && now[first.len()..] == other[first.len()..]);
    assert_eq!(fs::read(&saved).unwrap(), other);
    assert!(b.path("before.img.json").exists());
}

#[test]
fn a_copy_stops_when_asked_and_when_nobody_waits_for_it() {
    let b = Bench::new(&[24]);
    for says in [Some("stop\n"), None] {
        let mut child = b.start(&[&"read", &"1000", &b.path("a.img")]);
        let mut input = child.stdin.take().unwrap();
        let out = until(&mut child, "\"read\"");
        if let Some(line) = says {
            input.write_all(line.as_bytes()).unwrap();
            assert_eq!(last(out)["code"], "stopped");
        } else {
            drop((input, out));
        }
        assert!(!child.wait().unwrap().success());
        assert!(!b.is_left("a.img"));
    }
}

#[test]
fn a_card_that_is_being_written_is_finished_without_us() {
    let b = Bench::new(&[8, 8]);
    let image = b.path("a.img");
    b.run(&[&"read", &"1000", &image]);
    let token = b.token("1001");
    let before = fs::read(&b.cards[1]).unwrap();
    let saved = b.path("before.img");
    let args: [&dyn AsRef<OsStr>; 7] = [
        &"write",
        &"1001",
        &image,
        &"--token",
        &token,
        &"--save-current",
        &saved,
    ];

    // As long as nothing has been written, stopping leaves everything as it was.
    let mut child = b.start(&args);
    let input = child.stdin.take().unwrap();
    let out = until(&mut child, "save_current");
    drop((input, out));
    child.wait().unwrap();
    assert!(fs::read(&b.cards[1]).unwrap() == before && !b.is_left("before.img"));

    let mut child = b.start(&args);
    let input = child.stdin.take().unwrap();
    let out = until(&mut child, "\"write\"");
    assert!(
        b.path("before.img.json").exists(),
        "safe before the first byte is written"
    );
    drop((input, out));
    assert!(child.wait().unwrap().success());
    assert!(fs::read(&b.cards[1]).unwrap() == fs::read(&b.cards[0]).unwrap());
    assert!(fs::read(&saved).unwrap() == before);
}

#[test]
fn one_card_at_a_time() {
    let b = Bench::new(&[16, 4]);
    let lock = b.path("card.lock");
    let (one, two) = (b.path("a.img"), b.path("b.img"));
    b.run(&[&"read", &"1001", &two]);
    let token = b.token("1000");
    let mut child = b.start(&[&"--lock", &lock, &"read", &"1000", &one]);
    let input = child.stdin.take().unwrap();
    let out = until(&mut child, "\"read\"");
    // Even without the common lock a card that is being copied is not written.
    let write = b.run(&[
        &"write",
        &"1000",
        &two,
        &"--token",
        &token,
        &"--discard-current",
    ]);
    assert_eq!(write["code"], "in_use");
    let other = b.run(&[&"--lock", &lock, &"read", &"1001", &b.path("c.img")]);
    assert_eq!(other["code"], "busy");
    assert_eq!(last(out)["event"], "done");
    drop(input);
    child.wait().unwrap();
    let again = b.run(&[&"--lock", &lock, &"read", &"1001", &b.path("c.img")]);
    assert_eq!(again["event"], "done");
}

#[test]
fn a_protected_card_and_a_lost_image_are_told_apart_from_a_loose_card() {
    let b = Bench::new(&[4]);
    let image = b.path("a.img");
    b.run(&[&"read", &"1000", &image]);
    let token = b.token("1000");
    let protect = |on: bool| {
        let mut about = fs::metadata(&b.cards[0]).unwrap().permissions();
        about.set_readonly(on);
        fs::set_permissions(&b.cards[0], about).unwrap();
    };
    let write = || {
        let args: [&dyn AsRef<OsStr>; 6] = [
            &"write",
            &"1000",
            &image,
            &"--token",
            &token,
            &"--discard-current",
        ];
        b.run(&args)["code"].clone()
    };
    protect(true);
    assert_eq!(write(), "write_protected");
    protect(false);
    fs::remove_file(&image).unwrap();
    assert_eq!(write(), "file");
}

#[test]
fn an_image_says_what_it_was_made_of() {
    let b = Bench::new(&[]);
    let inspect = |path: &Path| b.run(&[&"inspect", &path]);
    let card = b.path("simatic.card");
    let made = b.run(&[
        &"make-trial",
        &card,
        &"--megabytes",
        &"4",
        &"--content",
        &"simatic",
    ]);
    assert_eq!(made["event"], "done");
    assert_eq!(inspect(&card)["content"], "simatic");
    assert_eq!(b.run(&[&"make-trial", &card])["code"], "exists");
    let foreign = b.path("foreign.img");
    fs::write(&foreign, "no image").unwrap();
    assert_eq!(inspect(&foreign)["content"], Value::Null);
}
