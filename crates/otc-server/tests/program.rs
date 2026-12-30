//! The program `otcenter` itself: what it does beside a server that runs already.

mod common;

use std::{
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Child, Command, Output, Stdio},
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

use common::Server;
use otc_server::{DataLock, serve};
use tokio::{net::TcpStream, sync::oneshot};

fn program(dir: &Path, args: &[&str]) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_otcenter"));
    c.arg("--data").arg(dir).args(args);
    c.env_remove("OTCENTER_LISTEN").env_remove("OTCENTER_LOG");
    c.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    c
}

fn run(dir: &Path, args: &[&str], input: &str) -> Output {
    let mut child = program(dir, args).spawn().unwrap();
    // It may have ended before it asked.
    let _ = writeln!(child.stdin.take().unwrap(), "{input}");
    child.wait_with_output().unwrap()
}

/// Ends with the test, also when it fails.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Starts the server on a free port and waits until it says its address.
fn start(dir: &Path) -> (Running, String) {
    let mut child = Running(
        program(dir, &["run", "--listen", "127.0.0.1:0"])
            .spawn()
            .unwrap(),
    );
    let mut out = BufReader::new(child.0.stdout.take().unwrap());
    let mut line = String::new();
    while !line.contains("ready at http://") {
        line.clear();
        assert!(out.read_line(&mut line).unwrap() > 0, "it ended at once");
    }
    // Somebody has to take what it says later.
    thread::spawn(move || std::io::copy(&mut out, &mut std::io::sink()));
    let address = line.split("http://").nth(1).unwrap().trim().to_owned();
    (child, address)
}

/// The setup tells by this code why the server does not start.
#[test]
fn a_port_that_is_taken_has_an_exit_code_of_its_own() {
    let dir = tempfile::tempdir().unwrap();
    let other = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let taken = other.local_addr().unwrap().to_string();
    let out = run(dir.path(), &["run", "--listen", &taken], "");
    assert_eq!(out.status.code(), Some(8), "{out:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_second_program_on_the_same_data_is_refused() {
    let dir = Arc::new(tempfile::tempdir().unwrap());
    let at = dir.path();
    let (first, address) = start(at);
    let mut s = Server {
        addr: address.parse().unwrap(),
        cookie: String::new(),
        dir: dir.clone(),
    };
    assert_eq!(s.set_up(false).await.status, 200);

    let from = at.join("copy").display().to_string();
    for args in [
        &["run", "--listen", "127.0.0.1:0"][..],
        &["restore", "--from", &from],
        &["recover"],
    ] {
        let out = run(at, args, "");
        assert_eq!(out.status.code(), Some(5), "{args:?}");
        let text = String::from_utf8(out.stderr).unwrap();
        assert!(text.contains("Başka bir OTCenter"), "{text}");
        assert!(text.contains("Another OTCenter"), "{text}");
    }

    // Whoever is locked out must not have to stop the plant for it.
    let out = run(at, &["reset-password", "admin"], "yeni-uzun-parola");
    assert!(out.status.success(), "{out:?}");
    assert_eq!(s.get("/devices").await.status, 401, "signed out everywhere");
    assert_eq!(s.login("admin", "uzun-bir-parola").await.status, 401);
    assert_eq!(s.login("admin", "yeni-uzun-parola").await.status, 200);

    drop(first);
    let (_again, _) = start(at);
}

/// After an update that was cut off the earlier server goes on, while the newer program lies in
/// the usual place already.
#[test]
fn a_command_does_not_raise_the_database_under_an_earlier_server() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("otcenter.db");
    let out = run(dir.path(), &["reset-password", "admin"], "");
    assert!(!out.status.success() && !path.exists(), "{out:?}");

    let db = otc_store::Db::open(&path).unwrap();
    let version = |to: Option<i64>| {
        db.run_blocking(|c| {
            let now: i64 = c.query_row("PRAGMA user_version", [], |r| r.get(0))?;
            c.pragma_update(None, "user_version", to.unwrap_or(now))?;
            Ok(now)
        })
        .unwrap()
    };
    let earlier = version(None) - 1;
    version(Some(earlier));
    db.run_blocking(|c| {
        let add = "INSERT INTO user (id, username, name, role, password_hash, created_at)
             VALUES ('1', 'admin', 'Admin', 'admin', '', 0)";
        Ok(c.execute(add, [])?)
    })
    .unwrap();
    let from = dir.path().join("copy").display().to_string();
    for (args, says) in [
        (&["reset-password", "admin"][..], "an earlier version"),
        (&["restore", "--from", &from], "already_set_up"),
    ] {
        let out = run(dir.path(), args, "yeni-uzun-parola");
        let text = String::from_utf8(out.stderr).unwrap();
        assert!(!out.status.success() && text.contains(says), "{text}");
        assert_eq!(version(None), earlier, "{args:?}");
    }
}

/// The earlier program could not read a database that this one has raised.
#[test]
fn whatever_can_fail_does_so_before_the_database_is_opened() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("master.key"), "damaged").unwrap();
    let out = run(dir.path(), &["run", "--listen", "127.0.0.1:0"], "");
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(!dir.path().join("otcenter.db").exists());
}

#[test]
#[cfg(windows)]
fn the_backup_folder_is_all_that_is_said() {
    let dir = tempfile::tempdir().unwrap();
    let get = || {
        let out = run(dir.path(), &["service", "backups"], "");
        assert!(out.status.success() && out.stderr.is_empty(), "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    let line = |folder: &Path| format!("{}\n", folder.display());
    assert_eq!(get(), line(&dir.path().join("backups")));
    let db = otc_store::Db::open(&dir.path().join("otcenter.db")).unwrap();
    assert_eq!(get(), line(&dir.path().join("backups")));
    let chosen = r"D:\Yedekler\Şeker Fabrikası";
    db.run_blocking(|c| otc_store::set_setting(c, "storage", &chosen))
        .unwrap();
    // While the server works with it.
    assert_eq!(get(), line(Path::new(chosen)));
}

#[test]
fn an_address_for_everybody_is_refused_in_both_languages() {
    let dir = tempfile::tempdir().unwrap();
    let out = run(dir.path(), &["run", "--listen", "0.0.0.0:0"], "");
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8(out.stderr).unwrap();
    assert!(text.contains("127.0.0.1 kullanın"), "{text}");
    assert!(text.contains("use 127.0.0.1"), "{text}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_server_ends_when_it_is_told_and_gives_its_folder_back() {
    let dir = tempfile::tempdir().unwrap();
    let (stop, stopped) = oneshot::channel::<()>();
    let (ready, address) = oneshot::channel();
    let at = dir.path().to_path_buf();
    let running = tokio::spawn(async move {
        let ready = |address| ready.send(address).unwrap();
        let stop = async {
            let _ = stopped.await;
        };
        serve(at, "127.0.0.1:0".parse().unwrap(), ready, stop).await
    });
    let address = address.await.unwrap();
    assert!(DataLock::take(dir.path()).is_err());
    // A browser keeps its connection open.
    let _open = TcpStream::connect(address).await.unwrap();
    let begun = Instant::now();
    stop.send(()).unwrap();
    running.await.unwrap().unwrap();
    assert!(begun.elapsed() < Duration::from_secs(15));
    assert!(DataLock::take(dir.path()).is_ok());
    assert!(TcpStream::connect(address).await.is_err());
}

/// Nothing is installed here; the names of other tests are not used either.
#[test]
#[cfg(windows)]
fn the_service_says_whether_it_is_there() {
    let dir = tempfile::tempdir().unwrap();
    let out = run(dir.path(), &["service", "run"], "");
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8(out.stderr).unwrap();
    assert!(text.contains("hizmet yöneticisi"), "{text}");
    let out = run(dir.path(), &["service", "status"], "");
    if let Ok(None) = otc_service::state(otc_service::SERVER) {
        assert_eq!(out.status.code(), Some(4));
        let text = String::from_utf8(out.stderr).unwrap();
        assert!(text.contains("kurulu değil"), "{text}");
        assert!(text.contains("is not installed"), "{text}");
    }
}
