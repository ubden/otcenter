//! The service for cards without the service: the same pipe and the same program with files
//! in place of cards, for the account that runs the tests.
#![cfg(windows)]

use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    os::windows::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU32, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use base64::{Engine, prelude::BASE64_STANDARD};
use otc_card::{Folders, Helper, Updates};
use otc_service::{PIPE_RIGHTS, own_sid, pipe_list, service_sid};
use ring::signature::{Ed25519KeyPair, KeyPair};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tempfile::TempDir;
use tokio::sync::oneshot;

const TOOL: &str = env!("CARGO_BIN_EXE_otcenter-card");

struct Bench {
    dir: TempDir,
    pipe: String,
    stop: Option<oneshot::Sender<()>>,
    service: Option<JoinHandle<std::io::Result<()>>>,
}

/// Both ends of one connection.
struct Client {
    input: BufReader<fs::File>,
    output: fs::File,
}

impl Bench {
    /// Cards of these sizes in megabytes, with the numbers 1000, 1001 and so on.
    fn new(sizes: &[u32]) -> Self {
        Self::with(sizes, &own_sid().unwrap(), Duration::from_secs(60))
    }

    fn with(sizes: &[u32], account: &str, idle: Duration) -> Self {
        Self::updating(sizes, account, idle, |_| None)
    }

    /// `updates` gets the folder of this test.
    fn updating(
        sizes: &[u32],
        account: &str,
        idle: Duration,
        updates: impl FnOnce(&Path) -> Option<Updates>,
    ) -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let dir = tempfile::tempdir().unwrap();
        let folders = Folders {
            data: dir.path().join("data"),
            backups: dir.path().join("backups"),
            trial_only: true,
        };
        fs::create_dir_all(folders.data.join("trial-cards")).unwrap();
        fs::create_dir_all(folders.backups.join("images/d1")).unwrap();
        for (n, size) in sizes.iter().enumerate() {
            let card = folders.data.join(format!("trial-cards/{n}.card"));
            let mut x = n as u32 + 1;
            let data: Vec<u8> = (0..size << 18)
                .flat_map(|_| {
                    x = x.wrapping_mul(1_103_515_245).wrapping_add(12345);
                    x.to_le_bytes()
                })
                .collect();
            fs::write(card, data).unwrap();
        }
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let pipe = format!(r"\\.\pipe\OTCenterCardTest-{}-{number}", std::process::id());
        let helper = Helper {
            pipe: pipe.clone(),
            access: pipe_list(account),
            program: TOOL.into(),
            folders,
            updates: updates(dir.path()),
            idle,
        };
        let (stop, stopped) = oneshot::channel::<()>();
        let (ready, begun) = std::sync::mpsc::channel();
        let service = thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?;
            runtime.block_on(helper.run(|| ready.send(()).unwrap(), async {
                let _ = stopped.await;
            }))
        });
        begun.recv().unwrap();
        Self {
            dir,
            pipe,
            stop: Some(stop),
            service: Some(service),
        }
    }

    fn data(&self) -> PathBuf {
        self.dir.path().join("data")
    }

    fn card(&self, n: u32) -> PathBuf {
        self.data().join(format!("trial-cards/{n}.card"))
    }

    fn image(&self, name: &str) -> PathBuf {
        self.dir.path().join("backups/images/d1").join(name)
    }

    fn connect(&self) -> std::io::Result<Client> {
        // Exactly what the access list gives, as OTCenter asks for it.
        let output = fs::File::options()
            .access_mode(PIPE_RIGHTS)
            .open(&self.pipe)?;
        Ok(Client {
            input: BufReader::new(output.try_clone()?),
            output,
        })
    }

    fn ask(&self, ask: Value) -> Client {
        let mut client = self.connect().unwrap();
        let backups = self.dir.path().join("backups");
        client.say(&json!({ "data": self.data(), "backups": backups, "ask": ask }));
        client
    }

    fn read(&self, card: u32, name: &str) -> Client {
        self.ask(json!({ "read": { "disk": card, "image": self.image(name) } }))
    }

    fn token(&self, card: u32) -> String {
        let (lines, ok) = self.ask(json!({ "show": { "disk": card } })).rest();
        assert!(ok);
        lines[0]["token"].as_str().unwrap().into()
    }

    fn end(&mut self) -> std::io::Result<()> {
        drop(self.stop.take());
        self.service.take().unwrap().join().unwrap()
    }

    /// Whether somebody holds the lock for work with cards.
    fn is_working(&self) -> bool {
        fs::File::options()
            .write(true)
            .open(self.data().join("card.lock"))
            .is_ok_and(|file| file.try_lock().is_err())
    }

    fn is_left(&self, name: &str) -> bool {
        self.image(name).exists() || self.image(&format!("{name}.json")).exists()
    }
}

impl Client {
    fn say(&mut self, line: &Value) {
        writeln!(self.output, "{line}").unwrap();
    }

    fn line(&mut self) -> Option<Value> {
        let mut line = String::new();
        match self.input.read_line(&mut line) {
            Ok(n) if n > 0 => Some(serde_json::from_str(&line).unwrap()),
            _ => None,
        }
    }

    fn until(&mut self, stage: &str) {
        while self.line().expect(stage)["step"]["stage"] != stage {}
    }

    /// All lines but the last, and whether the program ended well.
    fn rest(mut self) -> (Vec<Value>, bool) {
        let mut lines = vec![];
        loop {
            let line = self.line().expect("the last line says how it ended");
            if line["event"] == "end" {
                assert_eq!(line.as_object().unwrap().len(), 2, "{line}");
                return (lines, line["ok"].as_bool().unwrap());
            }
            lines.push(line);
        }
    }

    fn code(self) -> String {
        let (lines, ok) = self.rest();
        assert!(!ok);
        lines.last().unwrap()["code"].as_str().unwrap().into()
    }
}

fn wait(what: &str, mut is_so: impl FnMut() -> bool) {
    let begun = Instant::now();
    while !is_so() {
        assert!(begun.elapsed() < Duration::from_secs(30), "{what}");
        thread::sleep(Duration::from_millis(20));
    }
}

fn same(a: &Path, b: &Path) -> bool {
    fs::read(a).unwrap() == fs::read(b).unwrap()
}

#[test]
fn a_card_is_copied_and_written_through_the_pipe() {
    let mut b = Bench::new(&[4, 4]);
    let (lines, ok) = b.ask(json!({ "list": {} })).rest();
    assert!(ok);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["access"], "ready");
    assert_eq!(lines[0]["disks"].as_array().unwrap().len(), 2);

    let (lines, ok) = b.read(1000, "a.part").rest();
    assert!(ok, "{lines:?}");
    assert_eq!(lines.last().unwrap()["event"], "done");
    assert!(same(&b.image("a.part"), &b.card(0)));

    // The server gives a finished image its name.
    fs::rename(b.image("a.part"), b.image("a.img")).unwrap();
    fs::rename(b.image("a.part.json"), b.image("a.img.json")).unwrap();
    let before = fs::read(b.card(1)).unwrap();
    let write = |token: String| {
        b.ask(json!({ "write": {
            "disk": 1001,
            "image": b.image("a.img"),
            "token": token,
            "save": b.image("s.part"),
        } }))
    };
    assert_eq!(write("0".repeat(64)).code(), "changed");
    let (lines, ok) = write(b.token(1001)).rest();
    assert!(ok, "{lines:?}");
    assert!(same(&b.card(1), &b.card(0)));
    assert!(fs::read(b.image("s.part")).unwrap() == before);
    b.end().unwrap();
}

#[test]
fn nothing_else_is_carried_out() {
    let b = Bench::new(&[2]);
    let outside = b.dir.path().join("x.part");
    for ask in [
        json!({ "read": { "disk": 1000, "image": outside } }),
        json!({ "read": { "disk": 1000, "image": b.image("../../../x.part") } }),
        json!({ "read": { "disk": 1000, "image": b.image("a.img") } }),
        json!({ "inspect": { "image": b.card(0) } }),
        json!({ "make_trial": { "card": outside } }),
        json!({ "list": { "allow_virtual": true } }),
        json!({ "write": {
            "disk": 1000, "image": b.image("a.img"), "token": "--discard-current", "save": null,
        } }),
    ] {
        assert_eq!(b.ask(ask.clone()).code(), "helper_refused", "{ask}");
    }
    let mut other = b.connect().unwrap();
    other.say(&json!({ "data": b.data(), "backups": r"C:\Windows", "ask": { "list": {} } }));
    assert_eq!(other.code(), "helper_folder");
    let mut loud = b.connect().unwrap();
    let _ = loud.output.write_all(&[b'x'; 140_000]);
    assert_eq!(loud.code(), "helper_refused");
    assert!(!outside.exists() && !b.data().join("card.lock").exists());
    // It goes on working for others.
    assert!(b.ask(json!({ "list": {} })).rest().1);
}

#[test]
fn a_copy_stops_when_asked_and_when_the_pipe_is_lost() {
    let b = Bench::new(&[24]);
    let mut asked = b.read(1000, "a.part");
    asked.until("read");
    writeln!(asked.output, "stop").unwrap();
    assert_eq!(asked.code(), "stopped");
    assert!(!b.is_left("a.part"));

    let mut lost = b.read(1000, "b.part");
    lost.until("read");
    assert!(b.is_working());
    drop(lost);
    wait("the copy ends", || !b.is_working());
    assert!(!b.is_left("b.part"));
}

#[test]
fn a_card_that_is_being_written_is_finished_without_a_client_and_without_the_service() {
    let mut b = Bench::new(&[16, 16]);
    assert!(b.read(1000, "a.part").rest().1);
    fs::rename(b.image("a.part"), b.image("a.img")).unwrap();
    fs::rename(b.image("a.part.json"), b.image("a.img.json")).unwrap();
    let write = || {
        let mut client = b.ask(json!({ "write": {
            "disk": 1001, "image": b.image("a.img"), "token": b.token(1001), "save": null,
        } }));
        client.until("write");
        client
    };
    drop(write());
    wait("the card is finished", || !b.is_working());
    assert!(same(&b.card(1), &b.card(0)));

    let mut other = fs::read(b.card(1)).unwrap();
    other.reverse();
    fs::write(b.card(1), other).unwrap();
    let client = write();
    let end = b.stop.take();
    drop(end);
    assert!(client.rest().1, "the last lines still come through");
    b.service.take().unwrap().join().unwrap().unwrap();
    assert!(same(&b.card(1), &b.card(0)));
}

#[test]
fn a_program_that_dies_is_told() {
    let b = Bench::new(&[64]);
    let mut client = b.read(1000, "a.part");
    client.until("read");
    // Only the program that works for this test: its command line names our folder.
    let ours = b.dir.path().file_name().unwrap().to_str().unwrap();
    let script = format!(
        "Get-CimInstance Win32_Process -Filter \"Name='otcenter-card.exe'\" | \
         Where-Object {{ $_.CommandLine -like '*{ours}*' }} | \
         ForEach-Object {{ Stop-Process -Id $_.ProcessId -Force }}"
    );
    let killed = Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .status()
        .unwrap();
    assert!(killed.success());
    let (lines, ok) = client.rest();
    if lines.iter().any(|line| line["event"] == "done") {
        eprintln!("not tried: the copy was faster");
        return;
    }
    assert!(!ok);
    assert!(b.ask(json!({ "list": {} })).rest().1);
}

/// The own account without the rights of an administrator, for this thread.
fn as_somebody_with_few_rights<T>(work: impl FnOnce() -> T) -> T {
    use std::{
        os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
        ptr::{null, null_mut},
    };
    use windows_sys::Win32::{
        Security::{
            CreateRestrictedToken, CreateWellKnownSid, DISABLE_MAX_PRIVILEGE, DuplicateTokenEx,
            RevertToSelf, SID_AND_ATTRIBUTES, SecurityImpersonation, TOKEN_ALL_ACCESS,
            TokenImpersonation, WinBuiltinAdministratorsSid,
        },
        System::Threading::{GetCurrentProcess, OpenProcessToken, SetThreadToken},
    };
    let mut sid = [0u32; 17];
    let mut length = size_of_val(&sid) as u32;
    let (mut own, mut less, mut borrowed) = (null_mut(), null_mut(), null_mut());
    unsafe {
        let kind = WinBuiltinAdministratorsSid;
        let sid = sid.as_mut_ptr().cast();
        assert!(CreateWellKnownSid(kind, null_mut(), sid, &mut length) != 0);
        assert!(OpenProcessToken(GetCurrentProcess(), TOKEN_ALL_ACCESS, &mut own) != 0);
        let own = OwnedHandle::from_raw_handle(own);
        let without = SID_AND_ATTRIBUTES {
            Sid: sid,
            Attributes: 0,
        };
        assert!(
            CreateRestrictedToken(
                own.as_raw_handle(),
                DISABLE_MAX_PRIVILEGE,
                1,
                &without,
                0,
                null(),
                0,
                null(),
                &mut less,
            ) != 0
        );
        let less = OwnedHandle::from_raw_handle(less);
        assert!(
            DuplicateTokenEx(
                less.as_raw_handle(),
                TOKEN_ALL_ACCESS,
                null(),
                SecurityImpersonation,
                TokenImpersonation,
                &mut borrowed,
            ) != 0
        );
        let borrowed = OwnedHandle::from_raw_handle(borrowed);
        assert!(SetThreadToken(null(), borrowed.as_raw_handle()) != 0);
        let done = work();
        assert!(RevertToSelf() != 0);
        done
    }
}

#[test]
fn files_are_opened_with_the_rights_of_the_client() {
    if !otc_service::is_administrator() {
        eprintln!("not tried: needs administrator rights");
        return;
    }
    let b = Bench::new(&[2]);
    // A folder where only administrators may write.
    let locked = b.dir.path().join("backups/images/d2");
    fs::create_dir(&locked).unwrap();
    let done = Command::new("icacls")
        .arg(&locked)
        .args(["/inheritance:r", "/grant", "*S-1-5-32-544:(OI)(CI)F"])
        .output()
        .unwrap();
    assert!(done.status.success());
    let ask = |image: PathBuf| b.ask(json!({ "read": { "disk": 1000, "image": image } }));
    assert!(ask(locked.join("a.part")).rest().1);
    let client = as_somebody_with_few_rights(|| ask(locked.join("b.part")));
    assert_eq!(client.code(), "file");
    let client = as_somebody_with_few_rights(|| ask(b.image("c.part")));
    let (lines, ok) = client.rest();
    assert!(ok, "{lines:?}");
}

#[test]
fn the_program_moves_to_the_folder_it_is_told() {
    let b = Bench::new(&[4]);
    let folder = b.data().join("trial-cards");
    let run = |more: &[&str]| {
        let mut program = Command::new(TOOL);
        program.args(more).args(["inspect", "0.card"]);
        program.current_dir(b.dir.path()).output().unwrap().status
    };
    assert!(run(&["--work-in", folder.to_str().unwrap()]).success());
    assert!(!run(&[]).success());
    let missing = folder.join("no");
    assert!(!run(&["--work-in", missing.to_str().unwrap()]).success());
}

#[test]
fn others_are_not_let_in() {
    // Nobody runs as this service here. An administrator is let in on purpose.
    let mut b = Bench::with(&[], &service_sid("OTCenter"), Duration::from_secs(60));
    let e = as_somebody_with_few_rights(|| b.connect().err()).unwrap();
    assert_eq!(e.kind(), std::io::ErrorKind::PermissionDenied);
    b.end().unwrap();
}

#[test]
fn the_name_of_the_pipe_is_taken_only_once() {
    let b = Bench::new(&[]);
    let second = Helper {
        pipe: b.pipe.clone(),
        access: pipe_list(&own_sid().unwrap()),
        program: TOOL.into(),
        folders: Folders {
            data: b.data(),
            backups: b.data(),
            trial_only: true,
        },
        updates: None,
        idle: Duration::from_secs(1),
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let run = second.run(|| panic!("not ready"), std::future::pending());
    assert!(runtime.block_on(run).is_err());
}

#[test]
fn it_ends_when_nobody_comes() {
    let mut b = Bench::with(&[], &own_sid().unwrap(), Duration::from_millis(300));
    assert!(b.ask(json!({ "list": {} })).rest().1);
    assert!(b.service.take().unwrap().join().unwrap().is_ok());
    assert!(b.connect().is_err());
}

/// What the stand-in for Windows has seen of a setup: its place, its content, and whether
/// somebody could have changed it at that moment.
type Started = Arc<Mutex<Vec<(PathBuf, Vec<u8>, bool)>>>;

struct Plant {
    b: Bench,
    key: Ed25519KeyPair,
    started: Started,
}

impl Plant {
    /// The setup is replaced by this line for `cmd`; [`ITSELF`] starts what was copied.
    /// `None` without the rights for the folder.
    fn new(sizes: &[u32], line: &'static str) -> Option<Self> {
        Self::prepared(sizes, line, |_| {})
    }

    /// `before` gets the folder for the setup before it is there.
    fn prepared(sizes: &[u32], line: &'static str, before: impl FnOnce(&Path)) -> Option<Self> {
        if !otc_service::is_administrator() {
            eprintln!("not tried: needs administrator rights");
            return None;
        }
        let document = Ed25519KeyPair::generate_pkcs8(&ring::rand::SystemRandom::new()).unwrap();
        let key = Ed25519KeyPair::from_pkcs8(document.as_ref()).unwrap();
        let public = BASE64_STANDARD.encode(key.public_key());
        let started = Started::default();
        let seen = started.clone();
        let updates = move |dir: &Path| {
            let folder = dir.join("programs").join("update");
            fs::create_dir(dir.join("programs")).unwrap();
            before(&folder);
            let real = Updates::beside(Path::new(TOOL)).unwrap();
            Some(Updates {
                folder: folder.clone(),
                version: "0.2.0".into(),
                keys: otc_update::read_keys(&public),
                start: Box::new(move |program, log| {
                    assert_eq!(log, program.with_file_name("setup.log"));
                    let could_change = fs::File::options().write(true).open(program).is_ok()
                        || fs::remove_file(program).is_ok()
                        || fs::rename(&folder, folder.with_file_name("away")).is_ok();
                    let content = fs::read(program).unwrap();
                    seen.lock()
                        .unwrap()
                        .push((program.into(), content, could_change));
                    // To start a program takes a busy computer longer than the helper looks at it.
                    if line == ITSELF {
                        let mut setup = (real.start)(program, log)?;
                        wait("the setup ends", || setup.try_wait().unwrap().is_some());
                        return Ok(setup);
                    }
                    let mut command = tokio::process::Command::new("cmd");
                    command.args(["/c", line]).stdout(Stdio::null());
                    if line != ENDS {
                        return command.spawn();
                    }
                    let pipes = command.stdin(Stdio::piped()).stdout(Stdio::piped());
                    let mut setup = pipes.spawn()?;
                    let input = setup.stdin.take().unwrap().into_owned_handle()?;
                    let output = setup.stdout.take().unwrap().into_owned_handle()?;
                    fs::File::from(output).read_exact(&mut [0])?;
                    // It runs, and ends only when the helper already looks at it.
                    thread::spawn(move || {
                        thread::sleep(Duration::from_millis(300));
                        drop(input);
                    });
                    Ok(setup)
                }),
            })
        };
        let idle = Duration::from_secs(60);
        let b = Bench::updating(sizes, &own_sid().unwrap(), idle, updates);
        fs::create_dir(b.data().join("updates")).unwrap();
        Some(Self { b, key, started })
    }

    fn folder(&self) -> PathBuf {
        self.b.dir.path().join("programs").join("update")
    }

    /// Where the server puts the setup of this version.
    fn file(&self, version: &str) -> PathBuf {
        let name = format!("OTCenter-{version}-setup.exe");
        self.b.data().join("updates").join(name)
    }

    fn manifest(version: &str, content: &[u8]) -> String {
        let sha256: String = Sha256::digest(content)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let windows = json!({
            "name": format!("OTCenter-{version}-setup.exe"),
            "size": content.len(),
            "sha256": sha256,
        });
        let manifest = json!({
            "product": "OTCenter",
            "version": version,
            "released": "2027-01-15",
            "windows": windows,
        });
        manifest.to_string()
    }

    fn ask(&self, manifest: &str, file: &Path) -> Client {
        let signature = self.key.sign(manifest.as_bytes());
        self.ask_signed(manifest, &BASE64_STANDARD.encode(signature), file)
    }

    fn ask_signed(&self, manifest: &str, signature: &str, file: &Path) -> Client {
        self.b.ask(json!({ "update": {
            "manifest": BASE64_STANDARD.encode(manifest),
            "signature": signature,
            "file": file,
        } }))
    }

    /// Everything as it should be, for this version.
    fn update(&self, version: &str) -> Client {
        fs::write(self.file(version), SETUP).unwrap();
        self.ask(&Self::manifest(version, SETUP), &self.file(version))
    }

    fn nothing_started(&self) -> bool {
        self.started.lock().unwrap().is_empty()
    }
}

const SETUP: &[u8] = b"the setup";
const ITSELF: &str = "";
/// Longer than anybody looks whether it goes on.
const WORKS: &str = "ping -n 5 127.0.0.1";
/// Says that it is there, and ends when nobody can answer any more.
const ENDS: &str = "echo up& set /p x=& exit 7";

#[test]
fn a_newer_setup_is_started_from_a_folder_of_its_own() {
    // Left from the last time, and a library that the setup would load.
    let left = |folder: &Path| {
        otc_service::make_for(folder, "S-1-5-18").unwrap();
        fs::create_dir(folder.join("temp")).unwrap();
        for name in [
            "OTCenter-0.2.0-setup.exe",
            "version.dll",
            "setup.log",
            "temp/x",
        ] {
            fs::write(folder.join(name), "x").unwrap();
        }
    };
    let Some(p) = Plant::prepared(&[2], WORKS, left) else {
        return;
    };
    let (lines, ok) = p.update("0.3.0").rest();
    assert_eq!(lines, [json!({ "event": "started" })]);
    assert!(ok);
    let program = p.folder().join("OTCenter-0.3.0-setup.exe");
    let started = p.started.lock().unwrap();
    let [(at, content, could_change)] = &started[..] else {
        panic!("{started:?}")
    };
    assert!(same(at, &program) && content == SETUP && !could_change);
    let there: Vec<_> = fs::read_dir(p.folder())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(there, ["OTCenter-0.3.0-setup.exe"]);

    // Only administrators get in, and nothing comes from the folder above.
    let list = |path: &Path| {
        let done = Command::new("icacls").arg(path).output().unwrap();
        String::from_utf8_lossy(&done.stdout).into_owned()
    };
    for path in [&p.folder(), &program] {
        let list = list(path);
        assert_eq!(list.matches(":(").count(), 2, "{list}");
        assert!(
            list.contains("SYSTEM:") && list.contains("Administrators:"),
            "{list}"
        );
    }

    // While the programs are being replaced nobody begins with a card.
    assert_eq!(p.b.read(1000, "a.part").code(), "busy");
    assert_eq!(p.update("0.3.0").code(), "update_card");
}

#[test]
fn a_setup_that_ends_at_once_was_no_update() {
    let Some(p) = Plant::new(&[2], ENDS) else {
        return;
    };
    let (lines, ok) = p.update("0.3.0").rest();
    assert!(!ok);
    let text = lines[0]["message"].as_str().unwrap();
    assert!(
        text.contains("has ended at once") && text.contains('7'),
        "{text}"
    );
    // Cards go on.
    assert!(p.b.read(1000, "a.part").rest().1);
}

#[test]
fn what_was_copied_can_be_started_while_nobody_can_change_it() {
    let Some(p) = Plant::new(&[], ITSELF) else {
        return;
    };
    // Any program will do. This one does not know what a setup is told, and ends with 2.
    let program = fs::read(TOOL).unwrap();
    fs::write(p.file("0.3.0"), &program).unwrap();
    let (lines, ok) = p
        .ask(&Plant::manifest("0.3.0", &program), &p.file("0.3.0"))
        .rest();
    assert!(!ok);
    let text = lines[0]["message"].as_str().unwrap();
    assert!(text.ends_with("has ended at once: exit code: 2"), "{text}");
    let (_, content, could_change) = &p.started.lock().unwrap()[0];
    assert!(*content == program && !could_change);
}

#[test]
fn nothing_that_the_server_says_is_believed() {
    let Some(p) = Plant::new(&[], WORKS) else {
        return;
    };
    let good = Plant::manifest("0.3.0", SETUP);
    let file = p.file("0.3.0");
    let with = |content: &[u8]| {
        fs::write(&file, content).unwrap();
        p.ask(&good, &file).code()
    };
    assert_eq!(with(b"the setup and more"), "update_file");
    assert_eq!(with(b"the set"), "update_file");
    assert_eq!(with(b"the sotup"), "update_file");
    fs::remove_file(&file).unwrap();
    assert_eq!(p.ask(&good, &file).code(), "helper_failed");
    fs::create_dir(&file).unwrap();
    assert_ne!(p.ask(&good, &file).code(), "stopped");
    fs::remove_dir(&file).unwrap();
    fs::write(&file, SETUP).unwrap();

    // Another key, a changed manifest, none.
    let foreign = Ed25519KeyPair::from_seed_unchecked(&[7; 32]).unwrap();
    let foreign = BASE64_STANDARD.encode(foreign.sign(good.as_bytes()));
    assert_eq!(
        p.ask_signed(&good, &foreign, &file).code(),
        "update_signature"
    );
    let own = BASE64_STANDARD.encode(p.key.sign(good.as_bytes()));
    let changed = good.replace("2027", "2028");
    assert_eq!(
        p.ask_signed(&changed, &own, &file).code(),
        "update_signature"
    );
    assert_eq!(p.ask("", &file).code(), "update_manifest");
    let long = format!("{good}{}", " ".repeat(64 << 10));
    assert_eq!(p.ask(&long, &file).code(), "update_manifest");

    // The version that is installed, and an earlier one.
    assert_eq!(p.update("0.2.0").code(), "helper_refused");
    assert_eq!(p.update("0.1.9").code(), "helper_refused");

    // Another file than the one of this version in the data folder.
    let elsewhere = p.b.dir.path().join("OTCenter-0.3.0-setup.exe");
    fs::write(&elsewhere, SETUP).unwrap();
    fs::write(p.file("0.4.0"), SETUP).unwrap();
    let by_a_way_round = p.b.data().join("updates/../../OTCenter-0.3.0-setup.exe");
    for other in [
        &elsewhere,
        &p.file("0.4.0"),
        &by_a_way_round,
        Path::new("x"),
    ] {
        assert_eq!(
            p.ask(&good, other).code(),
            "helper_refused",
            "{}",
            other.display()
        );
    }
    let named = good.replace("OTCenter-0.3.0-setup.exe", r"..\\OTCenter-0.3.0-setup.exe");
    assert_eq!(p.ask(&named, &elsewhere).code(), "update_manifest");

    // Another server than the one it was installed for. Its backup folder does not matter.
    let request = |data: &Path| {
        let mut client = p.b.connect().unwrap();
        client.say(
            &json!({ "data": data, "backups": "anywhere", "ask": { "update": {
            "manifest": BASE64_STANDARD.encode(&good), "signature": own, "file": file,
        } } }),
        );
        client
    };
    assert_eq!(request(p.b.dir.path()).code(), "helper_folder");
    assert!(p.nothing_started());
    assert!(request(&p.b.data()).rest().1);
}

fn link(at: &Path, to: &Path, kind: &str) {
    let mut command = Command::new("cmd");
    command.args(["/c", "mklink"]);
    if !kind.is_empty() {
        command.arg(kind);
    }
    let made = command.args([at, to]).output().unwrap();
    assert!(made.status.success());
}

#[test]
fn links_lead_nowhere() {
    let Some(p) = Plant::new(&[], WORKS) else {
        return;
    };
    let other = p.b.dir.path().join("other");
    fs::create_dir(&other).unwrap();
    fs::write(other.join("OTCenter-0.3.0-setup.exe"), SETUP).unwrap();
    let ask = || {
        p.ask(&Plant::manifest("0.3.0", SETUP), &p.file("0.3.0"))
            .code()
    };
    link(
        &p.file("0.3.0"),
        &other.join("OTCenter-0.3.0-setup.exe"),
        "",
    );
    assert_eq!(ask(), "helper_refused");
    fs::remove_file(p.file("0.3.0")).unwrap();
    fs::remove_dir(p.b.data().join("updates")).unwrap();
    link(&p.b.data().join("updates"), &other, "/J");
    assert_eq!(ask(), "helper_refused");
    assert!(p.nothing_started());
}

#[test]
fn a_folder_that_somebody_else_has_made_is_not_used() {
    // The server itself. As the owner it could let itself in again later.
    let foreign = |folder: &Path| {
        fs::create_dir(folder).unwrap();
        let mut command = Command::new("icacls");
        command.arg(folder).args(["/setowner", "*S-1-5-19"]);
        assert!(command.output().unwrap().status.success());
    };
    let Some(p) = Plant::prepared(&[], WORKS, foreign) else {
        return;
    };
    let (lines, ok) = p.update("0.3.0").rest();
    assert!(!ok && p.nothing_started());
    assert_eq!(lines[0]["code"], "helper_refused");
    let text = lines[0]["message"].as_str().unwrap();
    assert!(text.contains("it belongs to S-1-5-19"), "{text}");

    let led_away = |folder: &Path| {
        let other = folder.with_file_name("other");
        fs::create_dir(&other).unwrap();
        fs::write(other.join("precious"), "x").unwrap();
        link(folder, &other, "/J");
    };
    let Some(p) = Plant::prepared(&[], WORKS, led_away) else {
        return;
    };
    assert_eq!(p.update("0.3.0").code(), "helper_refused");
    assert!(p.nothing_started() && p.folder().with_file_name("other/precious").exists());
}

#[test]
fn a_card_that_is_being_worked_on_comes_first() {
    let Some(p) = Plant::new(&[24], WORKS) else {
        return;
    };
    let mut copy = p.b.read(1000, "a.part");
    copy.until("read");
    assert_eq!(p.update("0.3.0").code(), "update_card");
    assert!(copy.rest().1);

    // Without this service, by hand or by a server with all rights.
    let lock = fs::File::create(p.b.data().join("card.lock")).unwrap();
    lock.lock().unwrap();
    assert_eq!(p.update("0.3.0").code(), "update_card");
    assert!(p.nothing_started());
    drop(lock);
    assert!(p.update("0.3.0").rest().1);
}

#[test]
fn the_setup_is_read_with_the_rights_of_the_client() {
    let Some(p) = Plant::new(&[], WORKS) else {
        return;
    };
    fs::write(p.file("0.3.0"), SETUP).unwrap();
    let mut command = Command::new("icacls");
    command.arg(p.file("0.3.0"));
    command.args(["/inheritance:r", "/grant", "*S-1-5-32-544:F"]);
    assert!(command.output().unwrap().status.success());
    let ask = || p.ask(&Plant::manifest("0.3.0", SETUP), &p.file("0.3.0"));
    assert_eq!(as_somebody_with_few_rights(ask).code(), "helper_failed");
    assert!(p.nothing_started());
    assert!(ask().rest().1);
}

#[test]
fn without_a_safe_place_there_are_no_updates() {
    let b = Bench::new(&[]);
    let release = json!({ "manifest": "e30=", "signature": "AA==", "file": "x" });
    assert_eq!(b.ask(json!({ "update": release })).code(), "helper_refused");
}
