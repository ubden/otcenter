//! Second copies over real HTTP: making them, needing them, and coming back from one.

mod common;

use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::Arc,
    time::Duration,
};

use common::{Reply, Server, no_cards};
use otc_server::{App, Config, LoadPace};
use otc_store::{
    CardImage, CardImageOrigin, CopyKind, CopyTargetInput, Db, Vault, add_card_image,
    save_copy_target,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const SECRET: &str = "nas-parolasi-7391";

fn id(v: &Value) -> String {
    v["id"].as_str().unwrap().into()
}

fn target(path: &Path) -> Value {
    json!({ "name": "Arşiv diski", "kind": "folder", "path": path, "daily_at": 180, "enabled": true, "screens": true })
}

fn code(r: &Reply) -> (u16, &str) {
    (r.status, r.body["code"].as_str().unwrap_or_default())
}

/// The lines that come while a target is tried, without the marks between the pieces of the answer.
fn trial(r: &Reply) -> Vec<Value> {
    let text = String::from_utf8_lossy(&r.bytes);
    let lines = text.lines().filter(|l| l.starts_with('{'));
    lines.map(|l| serde_json::from_str(l).unwrap()).collect()
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// All files below a folder.
fn files(dir: &Path) -> Vec<PathBuf> {
    let mut list = vec![];
    for entry in fs::read_dir(dir).into_iter().flatten() {
        let path = entry.unwrap().path();
        match path.is_dir() {
            true => list.extend(files(&path)),
            false => list.push(path),
        }
    }
    list
}

/// The folder of the only installation at a target.
fn copy_in(target: &Path) -> PathBuf {
    let mut list = fs::read_dir(target.join("OTCenter")).unwrap();
    list.next().unwrap().unwrap().path()
}

struct Plant {
    s: Server,
    disk: tempfile::TempDir,
    recovery_code: String,
    device: String,
    version: String,
}

impl Plant {
    /// The virtual plant, after the first program was read.
    async fn new() -> Self {
        Self::on(Server::start().await).await
    }

    async fn on(mut s: Server) -> Self {
        let r = s.set_up(true).await;
        let recovery_code = r.body["recovery_code"].as_str().unwrap().to_string();
        let devices = s.get("/devices").await.body;
        let mut list = devices.as_array().unwrap().iter();
        let device = id(list.find(|d| d["name"] == "Dolum PLC").unwrap());
        let versions = format!("/devices/{device}/versions");
        let v = s
            .wait(&versions, |v| v.as_array().is_some_and(|v| !v.is_empty()))
            .await;
        Self {
            s,
            disk: tempfile::tempdir().unwrap(),
            recovery_code,
            device,
            version: id(&v[0]),
        }
    }

    async fn add_target(&self, path: &Path) -> String {
        let r = self.s.send("POST", "/copies", target(path)).await;
        assert_eq!(r.status, 200, "{}", r.body);
        id(&r.body)
    }

    /// Starts work with a target and waits for its end.
    async fn work(&self, target: &str, what: &str) -> Value {
        let path = format!("/copies/{target}/{what}");
        let kind = if what == "check" {
            "copy_check"
        } else {
            "copy"
        };
        // Work that begins by itself may be there already.
        let job = loop {
            let r = self.s.send("POST", &path, Value::Null).await;
            assert_eq!(r.status, 200, "{}", r.body);
            if r.body["kind"] == kind && r.body["actor"] == "admin" {
                break id(&r.body);
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        };
        ended(&self.s, &job).await
    }

    fn objects(&self) -> PathBuf {
        self.s.dir.path().join("backups/objects")
    }
}

/// More patient than `Server::wait`: over the network each small file takes its time.
async fn ended(s: &Server, job: &str) -> Value {
    for _ in 0..720 {
        let list = s.get("/jobs").await.body;
        let found = list.as_array().unwrap().iter().find(|j| j["id"] == job);
        if let Some(j) = found.filter(|j| !j["finished_at"].is_null()) {
            return j.clone();
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    panic!("the job {job} never ended");
}

async fn target_state(s: &Server) -> Value {
    s.get("/copies").await.body[0].clone()
}

/// Paths and hashes of the files of a version.
async fn hashes(s: &Server, version: &str) -> Vec<(String, String)> {
    let r = s.get(&format!("/versions/{version}")).await;
    assert_eq!(r.status, 200, "{}", r.body);
    assert!(!r.body["texts"].as_array().unwrap().is_empty());
    let text = |v: &Value| v.as_str().unwrap().to_string();
    let files = r.body["files"].as_array().unwrap().iter();
    files
        .map(|f| (text(&f["path"]), text(&f["sha256"])))
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_is_lost_here_comes_back_from_the_second_copy() {
    let mut p = Plant::new().await;
    let t = p.add_target(p.disk.path()).await;
    let job = p.work(&t, "start").await;
    assert_eq!(job["state"], "done", "{job}");
    assert_eq!(
        (&job["result"]["lost"], &job["step"]),
        (&json!(0), &json!(""))
    );

    let state = target_state(&p.s).await;
    assert!(
        matches!(state["state"].as_str(), Some("ok" | "waiting")),
        "{state}"
    );
    assert!(state["done_at"].is_i64() && state["files"].as_u64() > Some(0));
    if cfg!(windows) {
        assert_eq!(state["same_disk"], true);
    }
    let copies = p.s.get(&format!("/devices/{}/copies", p.device)).await.body;
    let mut copies = copies.as_array().unwrap().iter();
    let of_version = copies.find(|c| c["id"] == p.version.as_str()).unwrap();
    assert_eq!(of_version["targets"], json!([t]));

    // What lies there, and what must not.
    let there = copy_in(p.disk.path());
    let names: Vec<_> = files(&there)
        .iter()
        .map(|f| f.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    for name in ["README.txt", "installation.json", "recovery.key"] {
        assert!(names.iter().any(|n| n == name), "{name}");
    }
    assert!(!names.iter().any(|n| n == "master.key"));
    let objects = files(&there.join("objects"));
    assert!(!objects.is_empty());
    for f in objects {
        let name = f.file_name().unwrap().to_string_lossy().into_owned();
        assert_eq!(sha256(&fs::read(&f).unwrap()), name);
    }

    // Ordinary git reads the history without OTCenter, also where Git LFS is installed: it
    // would look for the original files in the wrong place, and the clone would stay empty.
    let clone = p.disk.path().join("clone");
    let git = Command::new("git")
        .args(["-c", "safe.directory=*"])
        .args(["-c", "filter.lfs.process=", "-c", "filter.lfs.smudge=false"])
        .args(["-c", "filter.lfs.required=true", "clone", "-q"])
        .arg(there.join(format!("history/{}.git", p.device)))
        .arg(&clone)
        .output();
    match git {
        Ok(out) => {
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
            assert!(clone.join("manifest.json").is_file());
            for (path, sha) in hashes(&p.s, &p.version).await {
                let says = fs::read_to_string(clone.join("files").join(path)).unwrap();
                assert!(says.contains(&format!("sha256:{sha}")), "{says}");
            }
        }
        Err(e) => eprintln!("not tried with git: {e}"),
    }

    // One file is gone, another one is damaged, and then the whole history.
    let list = hashes(&p.s, &p.version).await;
    for (i, (path, sha)) in list.iter().enumerate() {
        let here = p.objects().join(&sha[..2]).join(&sha[2..4]).join(sha);
        match i % 2 {
            0 => fs::remove_file(&here).unwrap(),
            _ => fs::write(&here, b"nonsense").unwrap(),
        }
        let path = path.replace('/', "%2F").replace(' ', "%20");
        let r =
            p.s.get(&format!("/versions/{}/file?path={path}", p.version))
                .await;
        assert_eq!(r.status, 200, "{path}: {}", r.body);
        assert_eq!(&sha256(&r.bytes), sha);
        assert_eq!(
            &sha256(&fs::read(&here).unwrap()),
            sha,
            "it is back for good"
        );
    }
    let history = format!("backups/history/{}.git", p.device);
    let history = p.s.dir.path().join(history);
    // Git makes its files read-only.
    for f in files(&history) {
        let mut rights = fs::metadata(&f).unwrap().permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        rights.set_readonly(false);
        fs::set_permissions(&f, rights).unwrap();
    }
    fs::remove_dir_all(&history).unwrap();
    assert_eq!(hashes(&p.s, &p.version).await, list);
    let events = p.s.get("/events").await.body.to_string();
    assert_eq!(
        events.matches("copy.fetched").count(),
        1,
        "one message is enough"
    );

    // Without the second copy the same loss is an honest error.
    let sha = &list[0].1;
    let here = p.objects().join(&sha[..2]).join(&sha[2..4]).join(sha);
    assert_eq!(
        p.s.send("DELETE", &format!("/copies/{t}"), Value::Null)
            .await
            .status,
        204
    );
    assert!(there.join("README.txt").is_file(), "the files there stay");
    fs::remove_file(here).unwrap();
    let path = list[0].0.replace('/', "%2F").replace(' ', "%20");
    let r =
        p.s.get(&format!("/versions/{}/file?path={path}", p.version))
            .await;
    assert_eq!(code(&r), (409, "file_missing"));

    let viewer = json!({ "username": "izleyen", "name": "İzleyen", "password": "baska-bir-parola", "role": "viewer" });
    p.s.send("POST", "/users", viewer).await;
    let engineer = json!({ "username": "muhendis", "name": "M", "password": "baska-bir-parola", "role": "engineer" });
    p.s.send("POST", "/users", engineer).await;
    let t = p.add_target(p.disk.path()).await;
    let (start, one) = (format!("/copies/{t}/start"), format!("/copies/{t}"));
    let input = target(p.disk.path());
    let test = json!({ "target": input });
    for (user, starts) in [("izleyen", 403), ("muhendis", 200)] {
        p.s.login(user, "baska-bir-parola").await;
        assert_eq!(p.s.get("/copies").await.status, 200);
        assert_eq!(p.s.send("POST", &start, Value::Null).await.status, starts);
        for (method, path, body) in [
            ("POST", "/copies", &input),
            ("POST", "/copies/test", &test),
            ("PUT", &*one, &input),
            ("DELETE", &*one, &Value::Null),
        ] {
            let r = p.s.send(method, path, body.clone()).await;
            assert_eq!(r.status, 403, "{user} {method} {path}");
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_target_is_tried_before_it_is_saved() {
    let p = Plant::new().await;
    let test = |path: &Path| {
        let body = json!({ "target": target(path) });
        async { p.s.send("POST", "/copies/test", body).await }
    };
    let r = test(p.disk.path()).await;
    assert_eq!(r.status, 200, "{}", r.body);
    let list = trial(&r);
    let steps: Vec<_> = list.iter().map(|t| t["step"].as_str().unwrap()).collect();
    assert_eq!(steps, ["open", "apart", "written", "read", "done"]);
    let last = &list[4];
    assert!(last["write_speed"].as_u64() > Some(0) && last["read_speed"].as_u64() > Some(0));
    assert_eq!(last["has_copy"], false);
    assert!(files(p.disk.path()).is_empty(), "nothing is left behind");

    // Among the originals it would be copied into itself.
    let data = p.s.dir.path();
    let backups = data.join("backups");
    for inside in [data, &backups, &backups.join("objects")] {
        let list = trial(&test(inside).await);
        assert_eq!((list.len(), &list[1]["code"]), (2, &json!("copy_inside")));
        let r = p.s.send("POST", "/copies", target(inside)).await;
        assert_eq!(code(&r), (409, "copy_inside"));
    }
    let gone = p.disk.path().join("no-such-folder");
    let list = trial(&test(&gone).await);
    assert_eq!(
        (list.len(), &list[0]["code"]),
        (1, &json!("copy_no_folder"))
    );
    assert!(!gone.exists());
    assert_eq!(code(&test(Path::new("yedek")).await), (422, "invalid_path"));
    assert_eq!(p.s.get("/copies").await.body, json!([]));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_first_setup_tries_a_target_too() {
    let mut s = Server::start().await;
    let disk = tempfile::tempdir().unwrap();
    let test = |path: &Path| json!({ "target": target(path), "storage": "" });
    let last = |r: &Reply| trial(r).pop().unwrap();
    let r = s.send("POST", "/copies/test", test(disk.path())).await;
    assert_eq!(last(&r)["step"], "done", "{:?}", trial(&r));
    assert!(!s.dir.path().join("backups").exists(), "nothing is made");
    let r = s.send("POST", "/copies/test", test(s.dir.path())).await;
    assert_eq!(last(&r)["code"], "copy_inside");
    // The rest waits for the administrator, and with one this does too.
    let r = s.send("POST", "/copies", target(disk.path())).await;
    assert_eq!(r.status, 401);
    s.set_up(false).await;
    s.cookie.clear();
    let r = s.send("POST", "/copies/test", test(disk.path())).await;
    assert_eq!(r.status, 401);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_target_that_vanishes_is_reported_and_used_again() {
    let p = Plant::new().await;
    let (disk, away) = (p.disk.path().join("disk"), p.disk.path().join("away"));
    fs::create_dir(&disk).unwrap();
    let t = p.add_target(&disk).await;
    assert_eq!(p.work(&t, "start").await["state"], "done");

    fs::rename(&disk, &away).unwrap();
    let job = p.work(&t, "start").await;
    assert_eq!(
        (&job["state"], &job["result"]["code"]),
        (&json!("failed"), &json!("copy_no_folder"))
    );
    let state = target_state(&p.s).await;
    assert_eq!(
        (&state["state"], &state["error_code"]),
        (&json!("failing"), &json!("copy_no_folder"))
    );
    assert!(
        state["done_at"].is_i64(),
        "the last good copy is still known"
    );
    assert!(!disk.exists(), "no other disk gets a copy by accident");
    fs::rename(&away, &disk).unwrap();
    assert_eq!(p.work(&t, "start").await["state"], "done");
    assert_eq!(target_state(&p.s).await["error_code"], Value::Null);

    // Damage at the target is found, and put right from here.
    let there = copy_in(&disk);
    for f in files(&there.join("objects")) {
        fs::write(f, b"nonsense").unwrap();
    }
    let result = p.work(&t, "check").await["result"].clone();
    assert!(result["damaged"].as_u64() > Some(0), "{result}");
    assert_eq!(result["damaged"], result["repaired"]);
    assert!(
        !files(&there.join("damaged")).is_empty(),
        "nothing is thrown away"
    );
    let state = target_state(&p.s).await;
    assert_eq!(state["damaged"], result["damaged"]);
    assert!(state["checked_at"].is_i64());

    // Somebody has emptied it, or it is another disk.
    fs::remove_dir_all(&there).unwrap();
    assert_eq!(p.work(&t, "start").await["state"], "done");
    let events = p.s.get("/events").await.body.to_string();
    assert!(events.contains("copy.damaged") && events.contains("copy.restarted"));
    for f in files(&copy_in(&disk).join("objects")) {
        let name = f.file_name().unwrap().to_string_lossy().into_owned();
        assert_eq!(sha256(&fs::read(&f).unwrap()), name);
    }

    // And damage here is put right from there. A check reads only a part, so it takes some.
    for f in files(&p.objects()) {
        fs::write(f, b"nonsense").unwrap();
    }
    let mut returned = 0;
    for _ in 0..40 {
        let result = p.work(&t, "check").await["result"].clone();
        assert_eq!(result["damaged"], 0, "{result}");
        returned = result["returned"].as_u64().unwrap();
        if returned > 0 {
            break;
        }
    }
    assert!(returned > 0);

    // Files that are gone here come back with the daily copy.
    let list = files(&p.objects());
    list.iter().for_each(|f| fs::remove_file(f).unwrap());
    let result = p.work(&t, "start").await["result"].clone();
    assert!(result["returned"].as_u64() > Some(0), "{result}");
    assert_eq!(result["lost"], 0);
    assert!(list.iter().all(|f| f.is_file()));
}

/// Something that cannot be packed, large enough to be stopped in the middle.
fn large() -> Vec<u8> {
    let mut big = vec![0u8; 48 << 20];
    let mut state = 88172645463325252u64;
    for word in big.as_chunks_mut::<8>().0 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        *word = state.to_le_bytes();
    }
    big
}

impl Plant {
    /// Stores the large program and returns its target and the copy that is on its way.
    async fn copy_large(&self, big: &[u8]) -> (String, String) {
        let path = format!("/devices/{}/versions", self.device);
        let r = self.s.upload(&path, &[("proje.dat", big)], "").await;
        assert_eq!(r.status, 200, "{}", r.body);
        let t = self.add_target(self.disk.path()).await;
        let start = format!("/copies/{t}/start");
        let begun = self.s.send("POST", &start, Value::Null).await;
        let job = id(&begun.body);
        self.s
            .wait("/jobs", |v| {
                let mut jobs = v.as_array().unwrap().iter();
                jobs.any(|j| j["id"] == job.as_str() && j["done"].as_u64() > Some(0))
            })
            .await;
        (t, job)
    }
}

/// Nobody has decided anything when the computer is switched off.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_end_of_the_server_does_not_put_a_copy_off() {
    let dir = Arc::new(tempfile::tempdir().unwrap());
    let config = Config {
        dir: dir.path().into(),
        loads: LoadPace::default(),
    };
    let app = App::open_with(config, no_cards()).await.unwrap();
    let p = Plant::on(Server::serve(app.clone(), dir).await).await;
    let (_, job) = p.copy_large(&large()).await;
    let end = tokio::time::timeout(Duration::from_secs(12), app.stop());
    end.await.expect("the copy did not stop");
    let cut_off = ended(&p.s, &job).await;
    assert_eq!(
        (&cut_off["state"], &cut_off["error_text"]),
        (&json!("failed"), &json!("interrupted")),
        "{cut_off}"
    );
    let state = target_state(&p.s).await;
    assert_eq!(
        (&state["error_code"], &state["failures"], &state["tried_at"]),
        (&Value::Null, &json!(0), &Value::Null),
        "{state}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_stopped_copy_goes_on() {
    let p = Plant::new().await;
    let big = large();
    let (t, job) = p.copy_large(&big).await;
    let r =
        p.s.send("POST", &format!("/jobs/{job}/stop"), Value::Null)
            .await;
    assert_eq!(r.status, 204, "{}", r.body);
    let stopped = ended(&p.s, &job).await;
    assert_eq!(stopped["result"]["code"], "copy_stopped", "{stopped}");
    let state = target_state(&p.s).await;
    assert_eq!(
        (&state["done_at"], &state["failures"]),
        (&Value::Null, &json!(0))
    );

    let job = p.work(&t, "start").await;
    assert_eq!(job["state"], "done", "{job}");
    let sha = sha256(&big);
    let there = format!("objects/{}/{}/{sha}", &sha[..2], &sha[2..4]);
    assert!(fs::read(copy_in(p.disk.path()).join(there)).unwrap() == big);
    assert!(files(&copy_in(p.disk.path()).join("incoming")).is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn passwords_never_leave() {
    let p = Plant::new().await;
    // The place itself cannot be reached here, so the target is stored past the test of it.
    let input = CopyTargetInput {
        name: "NAS".into(),
        kind: CopyKind::Folder,
        path: r"\\nas.invalid\yedek".into(),
        username: "yedek".into(),
        password: Some(SECRET.into()),
        images: false,
        screens: false,
        daily_at: 0,
        enabled: false,
    };
    let nas = {
        let db = Db::open(&p.s.dir.path().join("otcenter.db")).unwrap();
        let vault = Vault::open(p.s.dir.path()).unwrap();
        db.run_blocking(|c| save_copy_target(c, &vault, None, &input))
            .unwrap()
    };
    let t = p.add_target(p.disk.path()).await;
    p.work(&t, "start").await;

    let one = format!("/copies/{}", nas.id);
    let body = |path: &str| json!({ "name": "NAS", "kind": "folder", "path": path, "username": "yedek", "daily_at": 0, "enabled": false });
    let r = p.s.send("PUT", &one, body(r"\\other.invalid\yedek")).await;
    if cfg!(windows) {
        // It is not sent to a server for which nobody has entered it.
        assert_eq!(code(&r), (409, "password_elsewhere"));
        let r = p.s.send("PUT", &one, body(r"\\nas.invalid\yedek")).await;
        assert_eq!((r.status, &r.body["has_password"]), (200, &json!(true)));
    } else {
        // Other systems open a share themselves, and OTCenter gets the folder.
        assert_eq!(code(&r), (422, "share_not_mounted"));
    }
    for path in ["/copies", "/audit", "/events", "/jobs"] {
        let r = p.s.get(path).await;
        assert_eq!(r.status, 200);
        let text = String::from_utf8_lossy(&r.bytes).into_owned();
        assert!(!text.contains(SECRET), "{path}");
    }
    let has_secret = |f: &PathBuf| {
        let bytes = fs::read(f).unwrap_or_default();
        bytes.windows(SECRET.len()).any(|w| w == SECRET.as_bytes())
    };
    assert_eq!(files(p.disk.path()).into_iter().find(has_secret), None);
}

/// Everything that has to be the same after the return.
async fn compare(old: &Plant, new: &Server) {
    assert_eq!(
        hashes(new, &old.version).await,
        hashes(&old.s, &old.version).await
    );
    for (path, sha) in hashes(new, &old.version).await {
        let path = path.replace('/', "%2F").replace(' ', "%20");
        let r = new
            .get(&format!("/versions/{}/file?path={path}", old.version))
            .await;
        assert_eq!(sha256(&r.bytes), sha);
    }
    let names = |v: Value| -> Vec<Value> {
        let list = v.as_array().unwrap().iter();
        list.map(|d| d["name"].clone()).collect()
    };
    let (a, b) = (old.s.get("/devices").await, new.get("/devices").await);
    assert_eq!(names(a.body), names(b.body));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_new_computer_takes_over_the_whole_installation() {
    let p = Plant::new().await;
    let secret = {
        let db = Db::open(&p.s.dir.path().join("otcenter.db")).unwrap();
        let vault = Vault::open(p.s.dir.path()).unwrap();
        db.run_blocking(|c| vault.put(c, SECRET)).unwrap()
    };
    // The first copy needs nobody to ask for it.
    p.add_target(p.disk.path()).await;
    p.s.wait("/copies", |v| v[0]["done_at"].is_i64()).await;
    let jobs = p.s.get("/jobs").await.body;
    let mut jobs = jobs.as_array().unwrap().iter();
    let job = jobs.find(|j| j["kind"] == "copy").unwrap();
    assert_eq!(
        (&job["reason"], &job["actor"]),
        (&json!("schedule"), &json!(""))
    );

    let mut new = Server::start().await;
    let r = new
        .send("POST", "/restore/look", json!({ "path": p.disk.path() }))
        .await;
    assert_eq!(r.status, 200, "{}", r.body);
    let found = &r.body[0];
    assert_eq!(
        (&found["plant"], r.body.as_array().unwrap().len()),
        (&json!("Fabrika"), 1)
    );
    assert!(found["devices"].as_u64() > Some(0) && found["versions"].as_u64() > Some(0));
    assert_eq!(found["days"].as_array().unwrap().len(), 1);

    let input = |code: &str| json!({ "path": p.disk.path(), "installation": found["installation"], "recovery_code": code });
    let wrong = new
        .send("POST", "/restore", input(&"AAAA-".repeat(10)))
        .await;
    assert_eq!(code(&wrong), (422, "wrong_recovery_code"));
    assert_eq!(new.get("/restore").await.body["phase"], "idle");
    let r = new.send("POST", "/restore", input(&p.recovery_code)).await;
    assert_eq!(
        (r.status, &r.body["phase"]),
        (200, &json!("running")),
        "{}",
        r.body
    );
    let state = new.wait("/restore", |s| s["phase"] != "running").await;
    assert_eq!(
        (&state["phase"], &state["missing"]),
        (&json!("done"), &json!(0)),
        "{state}"
    );

    // The accounts are those from the copy, but nobody is signed in.
    assert_eq!(new.get("/state").await.body["setup_needed"], false);
    new.cookie = p.s.cookie.clone();
    assert_eq!(new.get("/devices").await.status, 401);
    assert_eq!(new.login("admin", "uzun-bir-parola").await.status, 200);
    compare(&p, &new).await;
    let db = Db::open(&new.dir.path().join("otcenter.db")).unwrap();
    let vault = Vault::open(new.dir.path()).unwrap();
    let opened = db.run_blocking(|c| vault.get(c, &secret));
    assert_eq!(opened.unwrap(), SECRET, "the key came with the code");
    let state = target_state(&new).await;
    assert_eq!(state["state"], "off", "the old computer may still use it");
    assert!(
        new.get("/audit")
            .await
            .body
            .to_string()
            .contains("\"restore\"")
    );
    assert_eq!(new.get("/audit/verify").await.status, 200);

    // Never over an installation that is in use.
    let r = new.send("POST", "/restore", input(&p.recovery_code)).await;
    assert_eq!(code(&r), (409, "already_set_up"));
    assert_eq!(new.set_up(false).await.status, 409);

    // Switched on, the new computer goes on with the copy. The old one still runs, notices it
    // and leaves everything as it is.
    let t = id(&state);
    let on = target(p.disk.path());
    assert_eq!(new.login("admin", "uzun-bir-parola").await.status, 200);
    let r = new.send("PUT", &format!("/copies/{t}"), on).await;
    assert_eq!(r.status, 200, "{}", r.body);
    new.wait("/copies", |v| v[0]["state"] == "ok").await;
    let about = copy_in(p.disk.path()).join("installation.json");
    let theirs = fs::read(&about).unwrap();
    let job = p.work(&t, "start").await;
    assert_eq!(job["result"]["code"], "copy_other_writer", "{job}");
    let state = target_state(&p.s).await;
    assert_eq!(state["error_code"], "copy_other_writer", "{state}");
    assert!(state["error_text"].as_str().unwrap().contains(", 20"));
    assert_eq!(fs::read(&about).unwrap(), theirs);

    // The same by command, into another empty folder.
    let dir = Arc::new(tempfile::tempdir().unwrap());
    let command = |dir: PathBuf, from: PathBuf, code: String| {
        let run = move || {
            let mut child = Command::new(env!("CARGO_BIN_EXE_otcenter"))
                .arg("--data")
                .arg(dir)
                .args(["restore", "--from"])
                .arg(from)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            let mut stdin = child.stdin.take().unwrap();
            // It may have ended before it asked.
            let _ = writeln!(stdin, "{code}");
            drop(stdin);
            child.wait_with_output().unwrap()
        };
        tokio::task::spawn_blocking(run)
    };
    let (to, from) = (dir.path().to_path_buf(), p.disk.path().to_path_buf());
    let out = command(to.clone(), from.clone(), p.recovery_code.clone());
    let out = out.await.unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let again = command(to, from, p.recovery_code.clone()).await.unwrap();
    assert!(String::from_utf8_lossy(&again.stderr).contains("already_set_up"));
    let mut third = Server::start_in(dir, no_cards()).await;
    assert_eq!(third.login("admin", "uzun-bir-parola").await.status, 200);
    compare(&p, &third).await;
}

fn copy_folder(from: &Path, to: &Path) {
    for file in files(from) {
        let to = to.join(file.strip_prefix(from).unwrap());
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::copy(file, to).unwrap();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_new_code_repairs_a_damaged_recovery_file() {
    let mut p = Plant::new().await;
    let key = p.s.dir.path().join("recovery.key");
    let db = Db::open(&p.s.dir.path().join("otcenter.db")).unwrap();
    let is_sound = || {
        let file = fs::read(&key).unwrap();
        db.run_blocking(|c| otc_store::is_recovery_sound(c, &file))
            .unwrap()
    };
    assert_eq!(is_sound(), Some(true), "the setup keeps its hash");
    let t = p.add_target(p.disk.path()).await;
    fs::write(&key, [0; 72]).unwrap();
    let job = p.work(&t, "start").await;
    assert_eq!(job["result"]["code"], "copy_no_key", "{job}");
    let r = p.s.send("POST", "/recovery-code", Value::Null).await;
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(is_sound(), Some(true));
    p.recovery_code = r.body.as_str().unwrap().into();
    assert_eq!(p.work(&t, "start").await["state"], "done");
    let there = fs::read(copy_in(p.disk.path()).join("recovery.key"));
    assert_eq!(there.unwrap(), fs::read(&key).unwrap());
}

/// Folders and days that only look like the right ones.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_copy_that_was_chosen_comes_back() {
    let p = Plant::new().await;
    let t = p.add_target(p.disk.path()).await;
    assert_eq!(p.work(&t, "start").await["state"], "done");
    // Somebody duplicates the folder, and the plant goes on.
    let there = copy_in(p.disk.path());
    let name = there.file_name().unwrap().to_string_lossy().into_owned();
    let duplicate = format!("{name} - Kopya");
    copy_folder(&there, &p.disk.path().join("OTCenter").join(&duplicate));
    let r = p.s.send("POST", "/areas", json!({ "name": "Yeni hat" }));
    assert_eq!(r.await.status, 200);

    // Recordings: two with a hash, of which one gets damaged and one lost there, and one from
    // before it was kept.
    let db = Db::open(&p.s.dir.path().join("otcenter.db")).unwrap();
    fs::create_dir_all(p.s.dir.path().join("screens")).unwrap();
    for (id, hash) in [("a1", true), ("b2", true), ("c3", false)] {
        db.run_blocking(|c| {
            let hash = hash.then(|| sha256(id.as_bytes()));
            let new = "INSERT INTO screen_session (id, device_id, user, control, reason, started_at, ended_at,
                              recording, recording_sha256) VALUES (?1, ?2, 'admin', 1, '', ?3, ?3, 2, ?4)";
            Ok(c.execute(new, (id, &p.device, otc_store::now_ms(), hash))?)
        })
        .unwrap();
        fs::write(p.s.dir.path().join(format!("screens/{id}.vnc")), id).unwrap();
    }
    assert_eq!(p.work(&t, "start").await["state"], "done");
    fs::write(there.join("screens/a1.vnc"), "xx").unwrap();
    fs::remove_file(there.join("screens/b2.vnc")).unwrap();
    // The clock was wrong for a while, long ago.
    let old = p.disk.path().join("OTCenter").join(&duplicate);
    let day = fs::read_dir(old.join("database")).unwrap().next();
    fs::copy(
        day.unwrap().unwrap().path(),
        there.join("database/2099-01-01.db"),
    )
    .unwrap();
    // The file of the code took another name, because one that was damaged came in its place.
    let (key, earlier) = (there.join("recovery.key"), there.join("recovery-0a1b.key"));
    fs::rename(&key, earlier).unwrap();
    fs::write(&key, [0; 72]).unwrap();

    let new = Server::start().await;
    let look = json!({ "path": p.disk.path() });
    let found = new.send("POST", "/restore/look", look).await.body;
    let folder = |i: usize| found[i]["folder"].as_str().unwrap().to_owned();
    assert_eq!(
        folder(0),
        format!("OTCenter/{name}/"),
        "the newest one first"
    );
    assert_eq!(folder(1), format!("OTCenter/{duplicate}/"));
    assert_eq!(found[0]["installation"], found[1]["installation"]);
    assert_eq!(found[0]["days"][0], "2099-01-01");
    assert_eq!(found[0]["day"], found[0]["days"][1]);

    let names = async |s: &mut Server, folder: Option<String>| {
        let input = json!({ "path": p.disk.path(), "installation": name, "folder": folder,
                            "recovery_code": p.recovery_code });
        let r = s.send("POST", "/restore", input).await;
        assert_eq!(r.status, 200, "{}", r.body);
        let state = s.wait("/restore", |s| s["phase"] != "running").await;
        assert_eq!(state["phase"], "done", "{state}");
        assert_eq!(s.login("admin", "uzun-bir-parola").await.status, 200);
        (s.get("/areas").await.body.to_string(), state)
    };
    let mut new = new;
    let (areas, state) = names(&mut new, None).await;
    assert!(
        areas.contains("Yeni hat"),
        "an old state came back: {areas}"
    );
    assert_eq!(
        (&state["missing"], &state["missing_screens"]),
        (&json!(0), &json!(2)),
        "{state}"
    );
    assert_eq!(state["not_compared"], 1, "{state}");
    let screens = new.dir.path().join("screens");
    assert!(screens.join("c3.vnc").is_file() && !screens.join("a1.vnc").exists());
    let (areas, _) = names(&mut Server::start().await, Some(folder(1))).await;
    assert!(!areas.contains("Yeni hat"), "it was the duplicate");
}

/// After the fire: the copy has suffered too, and the new computer is a small one.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_copy_that_has_suffered_still_brings_back_what_it_has() {
    let p = Plant::new().await;
    // An image that never went along must not ask for its room.
    let image = CardImage {
        id: "0f".repeat(16),
        device_id: p.device.clone(),
        at: 1,
        actor: "admin".into(),
        origin: CardImageOrigin::Upload,
        size: 1 << 60,
        sha256: "0".repeat(64),
        unreadable: vec![],
        card: "SD".into(),
        kind: Default::default(),
        program: String::new(),
        content: None,
        note: String::new(),
        proven_at: None,
        proven_by: None,
    };
    let db = Db::open(&p.s.dir.path().join("otcenter.db")).unwrap();
    db.run_blocking(|c| add_card_image(c, &image)).unwrap();
    let t = p.add_target(p.disk.path()).await;
    assert_eq!(p.work(&t, "start").await["state"], "done");

    let there = copy_in(p.disk.path());
    let name = there.file_name().unwrap().to_string_lossy().into_owned();
    fs::write(there.join("installation.json"), b"{ broken").unwrap();
    let new = Server::start().await;
    for place in [p.disk.path(), &p.disk.path().join("OTCenter"), &there] {
        let r = new.send("POST", "/restore/look", json!({ "path": place }));
        let r = r.await;
        assert_eq!(r.body[0]["installation"], name.as_str(), "{}", r.body);
        assert!(r.body[0]["at"].as_i64() > Some(0));
    }
    fs::remove_file(there.join("installation.json")).unwrap();
    // One program is damaged there.
    let sha = hashes(&p.s, &p.version).await[0].1.clone();
    let path = format!("objects/{}/{}/{sha}", &sha[..2], &sha[2..4]);
    fs::write(there.join(&path), b"nonsense").unwrap();

    let input = json!({ "path": there, "installation": name, "recovery_code": p.recovery_code });
    let r = new.send("POST", "/restore", input).await;
    assert_eq!(r.status, 200, "{}", r.body);
    let state = new.wait("/restore", |s| s["phase"] != "running").await;
    assert_eq!(state["phase"], "done", "{state}");
    assert_eq!(state["missing_files"], json!([path]));
    assert_eq!(state["missing_images"], 1);
    assert!(state["total"].as_u64() < Some(100), "{state}");
}

/// Over the administrative share of this computer, by hand: it needs an administrator.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "needs the administrative share of this computer"]
async fn a_shared_folder_works_like_a_disk() {
    let p = Plant::new().await;
    let local = p.disk.path().display().to_string();
    let share = PathBuf::from(format!(r"\\localhost\{}", local.replacen(':', "$", 1)));
    let r =
        p.s.send("POST", "/copies/test", json!({ "target": target(&share) }))
            .await;
    assert_eq!(trial(&r).pop().unwrap()["step"], "done", "{:?}", trial(&r));
    println!("{:?}", trial(&r));
    let t = p.add_target(&share).await;
    let job = p.work(&t, "start").await;
    assert_eq!(job["state"], "done", "{job}");
    let job = p.work(&t, "check").await;
    assert_eq!(
        (&job["state"], &job["result"]["damaged"]),
        (&json!("done"), &json!(0)),
        "{job}"
    );
    println!("{}", target_state(&p.s).await);
    let inside = p.s.dir.path().display().to_string();
    let inside = format!(r"\\localhost\{}\backups", inside.replacen(':', "$", 1));
    let r =
        p.s.send("POST", "/copies", target(Path::new(&inside)))
            .await;
    assert_eq!(code(&r), (409, "copy_inside"));

    let list = hashes(&p.s, &p.version).await;
    files(&p.objects())
        .iter()
        .for_each(|f| fs::remove_file(f).unwrap());
    for (path, sha) in list {
        let path = path.replace('/', "%2F").replace(' ', "%20");
        let r =
            p.s.get(&format!("/versions/{}/file?path={path}", p.version))
                .await;
        assert_eq!(sha256(&r.bytes), sha);
    }
}
