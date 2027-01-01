//! Images of memory cards over real HTTP, with the real program and files in place of cards.
//! No test looks at a disk of this computer: see `trial_only`.

mod common;

use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, OnceLock},
    time::Duration,
};

use common::{Reply, Server};
use otc_server::{App, CardAccess, Config, LoadPace, router};
use otc_store::{
    CardImage, CardImageOrigin, Db, Job, JobKind, JobState, Reason, add_card_image, new_id,
    save_job,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    time::{sleep, timeout},
};

const MB: usize = 1 << 20;

/// `otcenter-card` as it is now. Cargo does not build the programs of other packages for a test.
fn real_tool() -> PathBuf {
    static TOOL: OnceLock<PathBuf> = OnceLock::new();
    let changed = |path: &Path| fs::metadata(path).and_then(|m| m.modified()).ok();
    let build = || {
        let target = Path::new(env!("CARGO_TARGET_TMPDIR")).parent().unwrap();
        let name = format!("otcenter-card{}", std::env::consts::EXE_SUFFIX);
        let tool = target.join("debug").join(name);
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../otc-card");
        let newest = fs::read_dir(source.join("src"))
            .unwrap()
            .map(|e| changed(&e.unwrap().path()))
            .chain([changed(&source.join("Cargo.toml"))])
            .max()
            .flatten();
        // Asking Cargo each time would wait for every other build on this computer. The program
        // itself does not show it: Cargo leaves its time alone when there is nothing to build.
        let asked = Path::new(env!("CARGO_TARGET_TMPDIR")).join("otcenter-card.asked");
        if !tool.exists() || changed(&asked) < newest {
            let before = File::create(&asked).unwrap();
            let built = Command::new(env!("CARGO"))
                .args(["build", "--quiet", "--package", "otc-card"])
                // Where `tool` is looked for, whatever the settings around the tests say.
                .arg("--target-dir")
                .arg(target)
                .status();
            if !built.is_ok_and(|b| b.success()) {
                drop(before);
                fs::remove_file(&asked).unwrap();
                panic!("otcenter-card does not build");
            }
        }
        tool
    };
    TOOL.get_or_init(build).clone()
}

fn access(tool: PathBuf) -> CardAccess {
    CardAccess {
        tool: Some(tool),
        trial_only: true,
        pipe: None,
    }
}

/// Answers every task with the file `<task>.txt` beside it and notes its arguments.
fn fake_tool(dir: &Path) -> PathBuf {
    let (name, script) = if cfg!(windows) {
        let script = "@echo off\r\nfor %%a in (%*) do (\r\n>>\"%~dp0args.txt\" echo(%%~a\r\n\
                      if exist \"%~dp0%%~a.txt\" type \"%~dp0%%~a.txt\"\r\n)\r\n";
        ("fake.cmd", script)
    } else {
        let script = "#!/bin/sh\nhere=$(dirname \"$0\")\nfor a in \"$@\"; do\necho \"$a\" >> \"$here/args.txt\"\n\
                      if [ -f \"$here/$a.txt\" ]; then cat \"$here/$a.txt\"; fi\ndone\n";
        ("fake.sh", script)
    };
    let dir = dir.join("fake");
    fs::create_dir(&dir).unwrap();
    let path = dir.join(name);
    fs::write(&path, script).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    path
}

/// The service for cards in this process, for the account that runs the tests.
#[cfg(windows)]
struct Helped {
    pipe: String,
    /// Ends it like a crash.
    crash: Option<tokio::sync::oneshot::Sender<()>>,
}

#[cfg(windows)]
impl Helped {
    fn new(dir: &Path) -> Self {
        let pipe = format!(r"\\.\pipe\OTCenterCardTest-{}", new_id());
        let helper = otc_card::Helper {
            pipe: pipe.clone(),
            access: otc_service::pipe_list(&otc_service::own_sid().unwrap()),
            program: real_tool(),
            folders: otc_card::Folders {
                data: dir.into(),
                backups: dir.join("backups"),
                trial_only: true,
            },
            updates: None,
            idle: Duration::from_secs(300),
        };
        let (crash, crashed) = tokio::sync::oneshot::channel::<()>();
        std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            runtime.block_on(async {
                tokio::select! {
                    ended = helper.run(|| {}, std::future::pending()) => ended.unwrap(),
                    _ = crashed => {}
                }
            });
        });
        let crash = Some(crash);
        Self { pipe, crash }
    }
}

struct Bench {
    s: Server,
    panel: String,
}

impl Bench {
    /// A server with one device, a panel whose cards have nothing known on them.
    async fn new(tool: impl FnOnce(&Path) -> PathBuf) -> Self {
        let dir = Arc::new(tempfile::tempdir().unwrap());
        let access = access(tool(dir.path()));
        Self::with(dir, access).await
    }

    async fn with(dir: Arc<tempfile::TempDir>, access: CardAccess) -> Self {
        let mut s = Server::start_in(dir, access).await;
        assert_eq!(s.set_up(false).await.status, 200);
        let mut b = Self {
            s,
            panel: String::new(),
        };
        b.panel = b.device("siemens.comfort.tp900", "Dolum paneli").await;
        b
    }

    async fn real() -> Self {
        Self::new(|_| real_tool()).await
    }

    /// The same through the pipe of the service for cards. Without it nothing would work.
    #[cfg(windows)]
    async fn helped() -> (Self, Helped) {
        let dir = Arc::new(tempfile::tempdir().unwrap());
        let helped = Helped::new(dir.path());
        let access = CardAccess {
            pipe: Some(helped.pipe.clone()),
            ..access("no-such-program".into())
        };
        (Self::with(dir, access).await, helped)
    }

    async fn device(&self, model: &str, name: &str) -> String {
        let area = self.s.get("/areas").await.body[0]["id"].clone();
        let device =
            json!({ "area_id": area, "model_id": model, "name": name, "host": "", "driver": null });
        let r = self.s.send("POST", "/devices", device).await;
        assert_eq!(r.status, 200, "{}", r.body);
        r.body["id"].as_str().unwrap().into()
    }

    fn card(&self, name: &str) -> PathBuf {
        let dir = self.s.dir.path().join("trial-cards");
        fs::create_dir_all(&dir).unwrap();
        dir.join(format!("{name}.card"))
    }

    /// Puts a card with this content into the reader.
    fn insert(&self, name: &str, megabytes: usize, content: Option<&str>) -> PathBuf {
        let card = self.card(name);
        let _ = fs::remove_file(&card);
        let mut c = Command::new(real_tool());
        c.arg("make-trial").arg(&card);
        c.args(["--megabytes", &megabytes.to_string()]);
        if let Some(content) = content {
            c.args(["--content", content]);
        }
        assert!(c.output().unwrap().status.success());
        card
    }

    fn images_dir(&self, device: &str) -> PathBuf {
        self.s.dir.path().join("backups/images").join(device)
    }

    /// Names of all files in the folder with the images of the panel.
    fn files(&self) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(self.images_dir(&self.panel))
            .into_iter()
            .flatten()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    async fn images(&self) -> Vec<Value> {
        let r = self
            .s
            .get(&format!("/devices/{}/card-images", self.panel))
            .await;
        assert_eq!(r.status, 200);
        r.body["images"].as_array().unwrap().clone()
    }

    async fn token(&self, disk: u32) -> String {
        let r = self.s.get(&format!("/cards/{disk}")).await;
        assert_eq!(r.status, 200, "{}", r.body);
        r.body["token"].as_str().unwrap().into()
    }

    async fn copy(&self, disk: u32) -> Reply {
        let path = format!("/devices/{}/card-images/copy", self.panel);
        self.s
            .send(
                "POST",
                &path,
                json!({ "disk": disk, "note": " Bakım öncesi " }),
            )
            .await
    }

    async fn write(&self, image: &str, input: Value) -> Reply {
        self.s
            .send("POST", &format!("/card-images/{image}/write"), input)
            .await
    }

    /// Waits until the job that this reply is about has ended.
    async fn end(&self, r: Reply) -> Value {
        assert_eq!(r.status, 200, "{}", r.body);
        self.job(r.body["id"].as_str().unwrap(), |j| {
            !j["finished_at"].is_null()
        })
        .await
    }

    async fn job(&self, id: &str, test: impl Fn(&Value) -> bool) -> Value {
        let find = |jobs: &Value| {
            let jobs = jobs.as_array().unwrap().clone();
            jobs.into_iter().find(|j| j["id"] == id).unwrap()
        };
        find(&self.s.wait("/jobs", |jobs| test(&find(jobs))).await)
    }

    async fn upload(&self, query: &str, data: &[u8]) -> Reply {
        let mut request = self.upload_head(query, data.len());
        request.extend(data);
        self.s.raw(request).await
    }

    fn upload_head(&self, query: &str, size: usize) -> Vec<u8> {
        format!(
            "POST /api/v1/devices/{}/card-images?{query} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\nX-OTC: 1\r\n\
             Cookie: otc_session={}\r\nContent-Length: {size}\r\n\r\n",
            self.panel, self.s.addr, self.s.cookie
        )
        .into_bytes()
    }

    async fn download(&self, image: &str, extra: &str) -> Reply {
        self.s
            .raw(format!(
                "GET /api/v1/card-images/{image}/file HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\
                 Cookie: otc_session={}\r\n{extra}\r\n",
                self.s.addr, self.s.cookie
            ))
            .await
    }

    async fn audit(&self) -> Vec<String> {
        let entries = self.s.get("/audit").await.body;
        let entries = entries.as_array().unwrap().iter();
        entries
            .map(|e| e["action"].as_str().unwrap().to_string())
            .filter(|a| a.starts_with("card"))
            .rev()
            .collect()
    }

    fn db(&self) -> Db {
        Db::open(&self.s.dir.path().join("otcenter.db")).unwrap()
    }
}

/// The server still has its database open when a test ends, so that the folder stays on
/// Windows. Without this it would stay together with many megabytes of images.
impl Drop for Bench {
    fn drop(&mut self) {
        for big in ["trial-cards", "backups/images"] {
            let _ = fs::remove_dir_all(self.s.dir.path().join(big));
        }
    }
}

fn sha256(data: &[u8]) -> String {
    let hash = Sha256::digest(data);
    hash.iter().map(|b| format!("{b:02x}")).collect()
}

/// Changes something in the data of a card, as a device would.
fn touch(card: &Path) -> Vec<u8> {
    let mut data = fs::read(card).unwrap();
    let middle = data.len() / 2;
    data[middle..middle + 9].copy_from_slice(b"new state");
    fs::write(card, &data).unwrap();
    data
}

fn code(r: &Reply) -> (u16, &str) {
    (r.status, r.body["code"].as_str().unwrap_or_default())
}

fn order(token: &str) -> Value {
    json!({ "disk": 1000, "token": token, "device_name": "Dolum paneli", "safety": true })
}

/// The order with one word changed.
fn but(order: &Value, key: &str, value: impl Into<Value>) -> Value {
    let mut order = order.clone();
    order[key] = value.into();
    order
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_card_is_copied_kept_and_written_back() {
    copied_kept_and_written_back(Bench::real().await).await;
}

#[cfg(windows)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_card_is_copied_kept_and_written_back_by_the_service() {
    let (b, _helped) = Bench::helped().await;
    copied_kept_and_written_back(b).await;
}

async fn copied_kept_and_written_back(b: Bench) {
    let card = b.insert("Panel", 8, None);
    let first = fs::read(&card).unwrap();

    let list = b.s.get("/cards").await.body;
    assert_eq!(list["state"], "ready");
    let shown = &list["cards"][0];
    assert_eq!(
        (&shown["number"], &shown["name"], &shown["bus"]),
        (&json!(1000), &json!("Panel"), &json!("virtual"))
    );
    assert_eq!(shown["refused"], Value::Null);

    let running = b.copy(1000).await;
    assert_eq!(running.body["kind"], "card_read");
    assert_eq!(code(&b.copy(1000).await), (409, "card_busy"));
    assert_eq!(code(&b.s.get("/cards/1000").await), (409, "card_busy"));
    let job = b.end(running).await;
    assert_eq!(job["state"], "done", "{job}");
    assert_eq!((&job["done"], &job["total"]), (&json!(8), &json!(8)));

    let images = b.images().await;
    let image = &images[0];
    let id = image["id"].as_str().unwrap();
    assert_eq!(job["result"]["image"], id);
    assert_eq!(image["sha256"], sha256(&first));
    assert_eq!(
        (&image["origin"], &image["note"], &image["card"]),
        (&json!("card"), &json!("Bakım öncesi"), &json!("Panel"))
    );
    assert_eq!(b.files(), [format!("{id}.img"), format!("{id}.img.json")]);

    let whole = b.download(id, "").await;
    assert_eq!(whole.status, 200);
    assert!(whole.bytes == first);
    assert!(whole.head.contains("attachment"), "{}", whole.head);
    let rest = b.download(id, "Range: bytes=8388600-\r\n").await;
    assert_eq!((rest.status, rest.bytes.len()), (206, 8));
    assert!(
        rest.head
            .contains("content-range: bytes 8388600-8388607/8388608")
    );
    let beyond = b.download(id, "Range: bytes=8388608-\r\n").await;
    assert_eq!(beyond.status, 416);

    let note = json!({ "note": "Yedek" });
    let r = b.s.send("PATCH", &format!("/card-images/{id}"), note).await;
    assert_eq!((r.status, &r.body["note"]), (200, &json!("Yedek")));

    // The panel has changed its card meanwhile; that state is kept as well.
    let second = touch(&card);
    let written = b.write(id, order(&b.token(1000).await)).await;
    let job = b.end(written).await;
    assert_eq!(job["state"], "done", "{job}");
    assert_eq!(job["result"]["written"], true);
    assert!(fs::read(&card).unwrap() == first);
    let images = b.images().await;
    assert_eq!(images.len(), 2);
    let before = &images[0];
    assert_eq!(
        (&before["id"], &before["origin"], &before["proven_at"]),
        (
            &job["result"]["before"],
            &json!("before_write"),
            &json!(null)
        )
    );
    assert_eq!(before["sha256"], sha256(&second));
    assert_eq!(images[1]["proven_by"], "admin");
    assert!(images[1]["proven_at"].is_i64());

    // The person says that the present content may be lost.
    touch(&card);
    let lost = but(&order(&b.token(1000).await), "present", "may_be_lost");
    let job = b.end(b.write(id, lost).await).await;
    assert_eq!(
        (&job["state"], &job["result"]["before"]),
        (&json!("done"), &json!(null))
    );
    assert!(fs::read(&card).unwrap() == first);
    assert_eq!((b.images().await.len(), b.files().len()), (2, 4));

    assert_eq!(
        b.audit().await,
        [
            "card.copy",
            "card_image.download",
            "card_image.download",
            "card_image.download",
            "card_image.note",
            "card.write",
            "card.written",
            "card.write",
            "card.written"
        ]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_card_is_written_only_when_every_gate_is_passed() {
    let b = Bench::real().await;
    let card = b.insert("Panel", 4, None);
    b.end(b.copy(1000).await).await;
    let image = b.images().await[0].clone();
    let id = image["id"].as_str().unwrap();
    let state = touch(&card);
    let good = order(&b.token(1000).await);
    let jobs = b.s.get("/jobs").await.body.as_array().unwrap().len();

    for (key, value, expected) in [
        (
            "device_name",
            json!("dolum paneli"),
            (422, "card_name_mismatch"),
        ),
        ("device_name", json!(""), (422, "card_name_mismatch")),
        ("safety", json!(false), (422, "card_safety_needed")),
        ("token", json!(""), (422, "invalid_card_token")),
        ("token", json!("0".repeat(64)), (409, "card_changed")),
        ("disk", json!(1001), (409, "card_not_found")),
    ] {
        let r = b.write(id, but(&good, key, value)).await;
        assert_eq!(code(&r), expected, "{key}");
    }
    // What is left out counts as "no".
    let bare = b.write(id, json!({ "disk": 1000 })).await;
    assert_eq!(code(&bare), (422, "card_name_mismatch"));
    assert_eq!(
        code(&b.write("none", good.clone()).await),
        (404, "not_found")
    );

    // An image with areas that could not be read, one without its file, and one that belongs
    // to a controller.
    let plc = b.device("siemens.s7-1500.cpu-1511-1", "Pres PLC").await;
    let known: CardImage = serde_json::from_value(image.clone()).unwrap();
    let like = |change: fn(&mut CardImage)| {
        let mut i = known.clone();
        i.id = new_id();
        change(&mut i);
        i
    };
    let torn = like(|i| i.unreadable = vec![(4096, 4096)]);
    let gone = like(|i| i.origin = CardImageOrigin::Upload);
    let mut other = like(|_| {});
    other.device_id = plc.clone();
    let safe = b.device("siemens.s7-1500.cpu-1516f-3", "Kapı PLC").await;
    let mut guarded = like(|_| {});
    guarded.device_id = safe;
    let ids = [&torn, &gone, &other, &guarded].map(|i| i.id.clone());
    b.db()
        .run_blocking(|c| {
            [&torn, &gone, &other, &guarded]
                .iter()
                .try_for_each(|i| add_card_image(c, i))
        })
        .unwrap();
    let r = b.write(&ids[0], good.clone()).await;
    assert_eq!(code(&r), (409, "card_image_incomplete"));
    let r = b.write(&ids[1], good.clone()).await;
    assert_eq!(code(&r), (409, "file_missing"));
    let for_plc = but(&good, "device_name", "Pres PLC");
    let r = b.write(&ids[2], for_plc.clone()).await;
    assert_eq!(code(&r), (409, "card_kind_differs"));
    assert_eq!(r.body["detail"], "device");
    let r = b.write(&ids[2], but(&for_plc, "other_kind", true)).await;
    assert_eq!(code(&r), (409, "file_missing"), "the next gate");
    // Nobody can confirm this away: the card carries a safety program.
    let sure = but(&but(&good, "device_name", "Kapı PLC"), "other_kind", true);
    let r = b.write(&ids[3], sure).await;
    assert_eq!(code(&r), (409, "card_failsafe"));

    // Somebody has put another image and its check values in this place.
    let beside = b.images_dir(&b.panel).join(format!("{id}.img.json"));
    let ours = fs::read_to_string(&beside).unwrap();
    let sum = image["sha256"].as_str().unwrap();
    fs::write(&beside, ours.replace(sum, &"0".repeat(64))).unwrap();
    let r = b.write(id, good.clone()).await;
    assert_eq!(code(&r), (409, "card_image_damaged"));
    fs::write(&beside, ours).unwrap();

    // Another card of the same size is in the reader now.
    let other = b.insert("Panel", 4, Some("simatic"));
    let content = fs::read(&other).unwrap();
    assert_eq!(code(&b.write(id, good).await), (409, "card_changed"));
    let simatic = order(&b.token(1000).await);
    let r = b.write(id, simatic).await;
    assert_eq!(code(&r), (409, "card_kind_differs"));
    assert_eq!(r.body["detail"], "card");
    assert!(fs::read(&other).unwrap() == content);

    let now = b.s.get("/jobs").await.body.as_array().unwrap().len();
    assert_eq!(now, jobs, "nothing was begun");
    fs::write(&card, state).unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_smaller_card_is_refused() {
    let b = Bench::real().await;
    b.insert("Panel", 5, None);
    b.end(b.copy(1000).await).await;
    let id = b.images().await[0]["id"].as_str().unwrap().to_string();
    b.insert("Panel", 4, None);
    let r = b.write(&id, order(&b.token(1000).await)).await;
    assert_eq!(code(&r), (409, "card_too_small"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cards_are_for_engineers() {
    let mut b = Bench::real().await;
    let card = b.insert("Panel", 4, None);
    b.end(b.copy(1000).await).await;
    let id = b.images().await[0]["id"].as_str().unwrap().to_string();
    let good = order(&b.token(1000).await);
    let before = touch(&card);
    for role in ["viewer", "operator"] {
        let user =
            json!({ "username": role, "name": role, "password": "baska-bir-parola", "role": role });
        assert_eq!(b.s.send("POST", "/users", user).await.status, 200);
    }
    let admin = b.s.cookie.clone();
    for role in ["viewer", "operator"] {
        assert_eq!(b.s.login(role, "baska-bir-parola").await.status, 200);
        assert_eq!(b.images().await.len(), 1, "{role} sees what there is");
        assert_eq!(b.s.get("/cards").await.status, 403);
        assert_eq!(b.s.get("/cards/1000").await.status, 403);
        assert_eq!(b.copy(1000).await.status, 403);
        assert_eq!(b.upload("name=a.img", &[0; 512]).await.status, 403);
        assert_eq!(b.download(&id, "").await.status, 403);
        assert_eq!(b.write(&id, good.clone()).await.status, 403);
        let note = json!({ "note": "x" });
        let r = b.s.send("PATCH", &format!("/card-images/{id}"), note).await;
        assert_eq!(r.status, 403);
        let r = b.s.send("POST", "/jobs/x/stop", Value::Null).await;
        assert_eq!(r.status, 403);
        b.s.cookie = admin.clone();
    }
    b.s.cookie.clear();
    assert_eq!(b.write(&id, good).await.status, 401);
    assert_eq!(b.download(&id, "").await.status, 401);
    assert!(fs::read(&card).unwrap() == before);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_image_made_elsewhere_is_added() {
    let b = Bench::real().await;
    let data = fs::read(b.insert("Pi", 4, Some("raspberry"))).unwrap();
    let r = b
        .upload("name=C%3A%5Cyedek%5Cpi.img&note=Eski%20kart", &data)
        .await;
    assert_eq!(r.status, 200, "{}", r.body);
    let image = &b.images().await[0];
    assert_eq!(*image, r.body);
    assert_eq!(image["sha256"], sha256(&data));
    assert_eq!(
        (
            &image["origin"],
            &image["card"],
            &image["note"],
            &image["content"]
        ),
        (
            &json!("upload"),
            &json!("pi.img"),
            &json!("Eski kart"),
            &json!("raspberry")
        )
    );
    let id = image["id"].as_str().unwrap();
    assert!(b.download(id, "").await.bytes == data);
    assert_eq!(b.files(), [format!("{id}.img"), format!("{id}.img.json")]);

    let wrong = order(&"ab".repeat(32));
    // What cannot go to a card is kept as well, for the program that made it.
    let mut wim = b"MSWIM\0\0\0".to_vec();
    wim.resize(1001, 7);
    let r = b.upload("name=Panel%20PC.WIM", &wim).await;
    assert_eq!(
        (r.status, &r.body["kind"], &r.body["content"]),
        (200, &json!("wim"), &Value::Null)
    );
    let r = b.write(r.body["id"].as_str().unwrap(), wrong).await;
    assert_eq!(code(&r), (409, "card_image_not_bare"));

    for bad in [0, 511, 1000] {
        let r = b.upload("name=x.img", &vec![0; bad]).await;
        assert_eq!(code(&r), (422, "invalid_card_image"), "{bad} bytes");
    }

    // The browser is closed in the middle.
    let mut s = TcpStream::connect(b.s.addr).await.unwrap();
    let mut half = b.upload_head("name=half.img", data.len());
    half.extend(&data[..MB]);
    s.write_all(&half).await.unwrap();
    let running = |j: &Value| j["result"]["card"] == "half.img";
    b.s.wait("/jobs", |jobs| jobs.as_array().unwrap().iter().any(running))
        .await;
    drop(s);
    let ended = |j: &Value| running(j) && j["result"]["code"] == "upload_failed";
    b.s.wait("/jobs", |jobs| jobs.as_array().unwrap().iter().any(ended))
        .await;
    assert_eq!((b.images().await.len(), b.files().len()), (2, 4));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_protected_card_stays_as_it_is() {
    let b = Bench::real().await;
    let card = b.insert("Panel", 4, None);
    b.end(b.copy(1000).await).await;
    let id = b.images().await[0]["id"].as_str().unwrap().to_string();
    let good = order(&b.token(1000).await);
    let before = fs::metadata(&card).unwrap().permissions();
    let mut locked = before.clone();
    locked.set_readonly(true);
    fs::set_permissions(&card, locked).unwrap();
    let job = b.end(b.write(&id, good).await).await;
    fs::set_permissions(&card, before).unwrap();
    assert_eq!(job["result"]["code"], "card_write_protected", "{job}");
    assert_eq!(job["result"]["touched"], false);
    assert_eq!(b.images().await[0]["proven_at"], Value::Null);
}

/// The browser goes away at the worst moment: the place for work with cards is taken, and the
/// job is just being stored.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_lost_request_does_not_block_the_cards_for_ever() {
    let b = Bench::real().await;
    b.insert("Panel", 4, None);
    let db = b.db();
    let sql = |text: &'static str| db.run_blocking(|c| Ok(c.execute_batch(text)?)).unwrap();
    sql("BEGIN IMMEDIATE");
    let body = r#"{"disk":1000}"#;
    let request = format!(
        "POST /api/v1/devices/{}/card-images/copy HTTP/1.1\r\nHost: {}\r\nX-OTC: 1\r\nCookie: otc_session={}\r\n\
         Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        b.panel,
        b.s.addr,
        b.s.cookie,
        body.len()
    );
    let mut s = TcpStream::connect(b.s.addr).await.unwrap();
    s.write_all(request.as_bytes()).await.unwrap();
    // The server has one connection to its database. It does not answer while a job waits there.
    while timeout(Duration::from_millis(800), b.s.get("/jobs"))
        .await
        .is_ok()
    {
        sleep(Duration::from_millis(50)).await;
    }
    drop(s);
    sleep(Duration::from_millis(300)).await;
    sql("ROLLBACK");

    let ended = |jobs: &Value| {
        let mut jobs = jobs.as_array().unwrap().iter();
        jobs.any(|j| j["kind"] == "card_read" && !j["finished_at"].is_null())
    };
    b.s.wait("/jobs", ended).await;
    assert_eq!(b.end(b.copy(1000).await).await["state"], "done");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn copying_stops_but_writing_goes_on() {
    stops_or_goes_on(Bench::real().await).await;
}

#[cfg(windows)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn copying_by_the_service_stops_but_writing_goes_on() {
    let (b, _helped) = Bench::helped().await;
    stops_or_goes_on(b).await;
}

/// Neither a service that ends in the middle nor one for another folder is a riddle.
#[cfg(windows)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_service_that_is_lost_is_only_an_error() {
    let (b, mut helped) = Bench::helped().await;
    let card = b.insert("Panel", 24, None);
    let r = b.copy(1000).await;
    let id = r.body["id"].as_str().unwrap().to_string();
    b.job(&id, |j| j["step"] == "read").await;
    drop(helped.crash.take());
    let job = b.end(r).await;
    assert_eq!(job["result"]["code"], "card_tool_failed", "{job}");
    assert_eq!((b.images().await.len(), b.files().len()), (0, 0));
    assert!(card.exists());

    let (dir, other) = (
        Arc::new(tempfile::tempdir().unwrap()),
        tempfile::tempdir().unwrap(),
    );
    let helped = Helped::new(other.path());
    let access = CardAccess {
        pipe: Some(helped.pipe.clone()),
        ..access("no-such-program".into())
    };
    let b = Bench::with(dir, access).await;
    let r = b.s.get("/cards").await;
    assert_eq!(code(&r), (409, "card_helper_folder"));
    assert!(
        r.body["detail"].to_string().contains("backups"),
        "{}",
        r.body
    );
}

/// The end of the server, as the service and Ctrl+C bring it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_end_of_the_server_stops_a_copy_and_leaves_nothing_behind() {
    let dir = Arc::new(tempfile::tempdir().unwrap());
    let config = Config {
        dir: dir.path().into(),
        loads: LoadPace::default(),
    };
    let app = App::open_with(config, access(real_tool())).await.unwrap();
    app.start().await;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let pages = router(app.clone()).into_make_service_with_connect_info::<std::net::SocketAddr>();
    tokio::spawn(axum::serve(listener, pages).into_future());
    let mut s = Server {
        addr,
        cookie: String::new(),
        dir,
    };
    assert_eq!(s.set_up(false).await.status, 200);
    let mut b = Bench {
        s,
        panel: String::new(),
    };
    b.panel = b.device("siemens.comfort.tp900", "Dolum paneli").await;
    b.insert("Panel", 24, None);
    let r = b.copy(1000).await;
    let id = r.body["id"].as_str().unwrap().to_string();
    b.job(&id, |j| j["step"] == "read").await;
    timeout(Duration::from_secs(10), app.stop()).await.unwrap();
    assert_eq!(b.end(r).await["result"]["code"], "card_stopped");
    assert_eq!((b.images().await.len(), b.files().len()), (0, 0));
}

async fn stops_or_goes_on(b: Bench) {
    let stop = async |job: &str| {
        let path = format!("/jobs/{job}/stop");
        b.s.send("POST", &path, Value::Null).await
    };
    let card = b.insert("Panel", 10, None);
    let r = b.copy(1000).await;
    let id = r.body["id"].as_str().unwrap().to_string();
    b.job(&id, |j| j["step"] == "read").await;
    let device = format!("/devices/{}", b.panel);
    let r2 = b.s.send("DELETE", &device, Value::Null).await;
    assert_eq!(code(&r2), (409, "card_device_busy"));
    assert_eq!(stop(&id).await.status, 204);
    let job = b.end(r).await;
    assert_eq!(
        (&job["state"], &job["result"]["code"]),
        (&json!("failed"), &json!("card_stopped"))
    );
    assert_eq!((b.images().await.len(), b.files().len()), (0, 0));
    assert_eq!(code(&stop(&id).await), (404, "not_found"));

    let r = b.upload("name=a.img", &vec![7; 10 * MB]).await;
    let image = r.body["id"].as_str().unwrap().to_string();
    // While the present content is saved it can still be stopped, and the card stays as it is.
    let before = fs::read(&card).unwrap();
    let r = b.write(&image, order(&b.token(1000).await)).await;
    let id = r.body["id"].as_str().unwrap().to_string();
    b.job(&id, |j| j["step"] == "save_current").await;
    assert_eq!(stop(&id).await.status, 204);
    let job = b.end(r).await;
    assert_eq!(job["result"]["code"], "card_stopped", "{job}");
    assert_eq!(job["result"]["touched"], false);
    assert!(fs::read(&card).unwrap() == before);
    assert_eq!((b.images().await.len(), b.files().len()), (1, 2));

    let lost = but(&order(&b.token(1000).await), "present", "may_be_lost");
    let r = b.write(&image, lost).await;
    let id = r.body["id"].as_str().unwrap().to_string();
    b.job(&id, |j| j["result"]["touched"] == true).await;
    assert_eq!(code(&stop(&id).await), (409, "card_writing"));
    assert_eq!(b.end(r).await["state"], "done");
    assert!(fs::read(&card).unwrap().iter().all(|b| *b == 7));
}

/// One card of this size in the list of the fake program.
fn listed(size: u64, access: &str) -> String {
    let disk = json!({ "number": 1000, "name": "Kart", "serial": "", "bus": "virtual", "removable": true,
                       "size": size, "sector": 512, "volumes": [], "holds": [], "content": null });
    let line =
        json!({ "event": "disks", "access": access, "disks": [{ "disk": disk, "refused": null }] });
    let shown = json!({ "event": "disk", "disk": disk, "token": "ab".repeat(32) });
    format!("{line}\n{shown}\n")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_tool_that_misbehaves_is_only_an_error() {
    let missing = Bench::new(|dir| dir.join("none")).await;
    assert_eq!(missing.s.get("/cards").await.body["state"], "missing");
    let r = missing.copy(1000).await;
    assert_eq!(code(&r), (409, "card_tool_missing"));

    let b = Bench::new(fake_tool).await;
    let says = |task: &str, text: &str| {
        fs::write(b.s.dir.path().join(format!("fake/{task}.txt")), text).unwrap();
    };
    // It dies without a word.
    assert_eq!(b.s.get("/cards").await.body["state"], "broken");
    assert_eq!(code(&b.copy(1000).await), (409, "card_tool_failed"));
    says("list", "Segmentation fault\n{\"event\":");
    assert_eq!(b.s.get("/cards").await.body["state"], "broken");
    // It has no rights, but trial cards need none.
    says("list", listed(4096, "rights").lines().next().unwrap());
    assert_eq!(b.s.get("/cards").await.body["state"], "rights");
    assert_eq!(code(&b.copy(3).await), (409, "card_rights"));

    let progress = r#"{"event":"progress","step":{"stage":"read","done":0,"size":4096}}"#;
    for answer in [
        "",
        "nonsense\n",
        progress,
        r#"{"event":"done","record":{}}"#, // but there is no image
        r#"{"event":"image","volumes":[],"content":null}"#,
        r#"{"event":"error","code":"something new","message":"?"}"#,
    ] {
        says("read", answer);
        let job = b.end(b.copy(1000).await).await;
        assert_eq!(job["state"], "failed", "{answer}");
        assert_eq!(job["result"]["code"], "card_tool_failed", "{answer}");
    }
    says(
        "read",
        r#"{"event":"error","code":"defective","message":"?"}"#,
    );
    let job = b.end(b.copy(1000).await).await;
    assert_eq!(job["result"]["code"], "card_defective");
    assert_eq!((b.images().await.len(), b.files().len()), (0, 0));

    // A card that no disk of this world has room for.
    says("list", listed(1 << 60, "ready").lines().next().unwrap());
    let r = b.copy(1000).await;
    assert_eq!(code(&r), (507, "card_no_room"));
    assert!(
        r.body["detail"]
            .as_str()
            .unwrap()
            .starts_with("1073741825.0 GB / ")
    );
    let r = b.upload("name=a.img", &[0; 512]).await;
    let image = r.body["id"].as_str().unwrap().to_string();
    says("show", listed(1 << 60, "ready").lines().last().unwrap());
    let good = order(&"ab".repeat(32));
    let r = b.write(&image, good.clone()).await;
    assert_eq!(code(&r), (507, "card_no_room"));

    // The very first write is refused: the card is as it was.
    let begun = progress.replace("read", "write");
    let refused = r#"{"event":"error","code":"write_protected","message":"?"}"#;
    says("write", &format!("{begun}\n{refused}\n"));
    let lost = but(&good, "present", "may_be_lost");
    let job = b.end(b.write(&image, lost).await).await;
    assert_eq!(job["result"]["code"], "card_write_protected");
    assert_eq!(job["result"]["touched"], false);

    // It ends while the card is being written: the image is not proven.
    says("write", &begun);
    let r = b.write(&image, but(&good, "present", "may_be_lost")).await;
    let job = b.end(r).await;
    assert_eq!(job["state"], "failed");
    assert_eq!(job["result"]["touched"], true);
    assert_eq!(job["result"]["written"], false);
    assert_eq!(b.images().await[0]["proven_at"], Value::Null);
    assert_eq!(b.audit().await.last().unwrap(), "card.write_failed");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nothing_from_a_request_reaches_the_command_line() {
    let b = Bench::new(fake_tool).await;
    let fake = b.s.dir.path().join("fake");
    let lines = listed(4096, "ready");
    fs::write(fake.join("list.txt"), lines.lines().next().unwrap()).unwrap();
    fs::write(fake.join("show.txt"), lines.lines().last().unwrap()).unwrap();
    let evil = "--allow-virtual & calc";
    let evil_device = b.device("siemens.comfort.tp900", evil).await;

    // Everything that a person can fill in.
    assert_eq!(b.s.get("/cards/1000%20--allow-virtual").await.status, 400);
    assert_eq!(b.s.get("/cards/--help").await.status, 400);
    let copy = format!("/devices/{evil_device}/card-images/copy");
    let r =
        b.s.send("POST", &copy, json!({ "disk": "1000 --allow-virtual" }))
            .await;
    assert_eq!(r.status, 422);
    b.end(
        b.s.send("POST", &copy, json!({ "disk": 1000, "note": evil }))
            .await,
    )
    .await;
    let r = b.s.send(
        "POST",
        "/devices/--help/card-images/copy",
        json!({ "disk": 1000 }),
    );
    assert_eq!(r.await.status, 404);
    let query = "name=--allow-virtual%20%26%20calc&note=--discard-current";
    let r = b.upload(query, &[0; 512]).await;
    assert_eq!(r.status, 200, "{}", r.body);
    let image = r.body["id"].as_str().unwrap();
    let good = order(&"ab".repeat(32));
    for token in [
        "--discard-current",
        "ab --allow-virtual",
        &format!("{}\"", "a".repeat(63)),
    ] {
        let r = b.write(image, but(&good, "token", token)).await;
        assert_eq!(code(&r), (422, "invalid_card_token"));
    }
    b.end(
        b.write(image, but(&good, "device_name", " Dolum paneli "))
            .await,
    )
    .await;

    let args = fs::read_to_string(fake.join("args.txt")).unwrap();
    let words = [
        "--trial-only",
        "--watch-input",
        "--lock",
        "--token",
        "--save-current",
        "list",
        "show",
        "read",
        "write",
        "inspect",
        "1000",
    ];
    let token = "ab".repeat(32);
    let own = |arg: &str| {
        let Ok(path) = Path::new(arg).strip_prefix(b.s.dir.path()) else {
            return false;
        };
        let path = path.to_string_lossy().replace('\\', "/");
        let made = |p: &str| {
            p.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"/.".contains(&b))
        };
        path == "card.lock" || path.strip_prefix("backups/images/").is_some_and(made)
    };
    let mut used = args.lines().collect::<Vec<_>>();
    for arg in &used {
        assert!(words.contains(arg) || *arg == token || own(arg), "{arg}");
    }
    used.retain(|a| words.contains(a));
    for word in words {
        assert!(used.contains(&word), "{word} was tried");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_new_start_puts_interrupted_work_in_order() {
    let b = Bench::real().await;
    b.insert("Panel", 4, None);
    b.end(b.copy(1000).await).await;
    let dir = b.images_dir(&b.panel);
    let work = |kind, touched: bool| Job {
        id: new_id(),
        kind,
        device_id: Some(b.panel.clone()),
        reason: Reason::Manual,
        actor: "admin".into(),
        state: JobState::Running,
        done: 1,
        total: 4,
        step: "read".into(),
        error_kind: None,
        error_text: None,
        result: json!({ "card": "Panel", "touched": touched }),
        created_at: 5,
        finished_at: None,
    };
    let half = work(JobKind::CardRead, false);
    let whole = work(JobKind::CardRead, false);
    // The old server did not hear any more that the card is being written.
    let saved = work(JobKind::CardWrite, false);
    let record = json!({ "size": 512, "sha256": "x", "unreadable": [] }).to_string();
    fs::write(dir.join(format!("{}.part", half.id)), [0; 512]).unwrap();
    for j in [&whole, &saved] {
        fs::write(dir.join(format!("{}.part", j.id)), [0; 512]).unwrap();
        fs::write(dir.join(format!("{}.part.json", j.id)), &record).unwrap();
    }
    fs::write(dir.join("somebody.part"), "not ours").unwrap();
    b.db()
        .run_blocking(|c| {
            [&half, &whole, &saved]
                .iter()
                .try_for_each(|j| save_job(c, j))
        })
        .unwrap();

    // The program that the old server had started is still writing its card.
    let lock = fs::File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(b.s.dir.path().join("card.lock"))
        .unwrap();
    lock.lock().unwrap();
    let mut s = Server::start_in(b.s.dir.clone(), access(real_tool())).await;
    s.cookie = b.s.cookie.clone();
    let again = Bench {
        s,
        panel: b.panel.clone(),
    };
    assert_eq!(code(&again.s.get("/cards/1000").await), (409, "card_busy"));
    assert_eq!(code(&again.copy(1000).await), (409, "card_busy"));
    sleep(Duration::from_millis(300)).await;
    assert_eq!(again.images().await.len(), 1);
    drop(lock);

    let list = format!("/devices/{}/card-images", b.panel);
    let images = again
        .s
        .wait(&list, |v| v["images"].as_array().unwrap().len() == 3)
        .await;
    let origin = |id: &str| {
        let images = images["images"].as_array().unwrap();
        let found = images.iter().find(|i| i["id"] == id);
        found.map(|i| i["origin"].as_str().unwrap().to_string())
    };
    assert_eq!(origin(&whole.id).as_deref(), Some("card"));
    assert_eq!(origin(&saved.id).as_deref(), Some("before_write"));
    assert_eq!(origin(&half.id), None);
    let left = again.files();
    assert!(!left.iter().any(|f| f.starts_with(&half.id)), "{left:?}");
    assert!(left.contains(&"somebody.part".to_string()));
    let told = again.job(&half.id, |_| true).await;
    assert_eq!(told["error_text"], "interrupted");
    let told = again
        .job(&saved.id, |j| j["result"]["touched"] == true)
        .await;
    assert_eq!(told["result"]["before"], saved.id);
    assert_eq!(again.token(1000).await.len(), 64);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_demo_plant_has_a_trial_card() {
    let dir = Arc::new(tempfile::tempdir().unwrap());
    let s = Server::start_in(dir, access(real_tool())).await;
    let panel = String::new();
    let mut b = Bench { s, panel };
    assert_eq!(b.s.set_up(true).await.status, 200);
    let cards =
        b.s.wait("/cards", |v| {
            v["cards"].as_array().is_some_and(|c| !c.is_empty())
        })
        .await;
    assert_eq!(cards["cards"][0]["name"], "Deneme kartı (Dolum paneli)");
    assert_eq!(cards["cards"][0]["bus"], "virtual");
}

#[tokio::test]
async fn an_upload_needs_its_length() {
    let b = Bench::new(|dir| dir.join("none")).await;
    let mut s = TcpStream::connect(b.s.addr).await.unwrap();
    let request = format!(
        "POST /api/v1/devices/{}/card-images?name=a.img HTTP/1.1\r\nHost: {}\r\nConnection: close\r\nX-OTC: 1\r\n\
         Cookie: otc_session={}\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n",
        b.panel, b.s.addr, b.s.cookie
    );
    s.write_all(request.as_bytes()).await.unwrap();
    let mut answer = String::new();
    s.read_to_string(&mut answer).await.unwrap();
    assert!(answer.starts_with("HTTP/1.1 422"), "{answer}");
    assert!(answer.contains("invalid_card_image"));
}
