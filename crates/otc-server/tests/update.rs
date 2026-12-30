//! Updates against a small server on this computer that plays GitHub, and a stand-in for the
//! helper. Nothing here reaches the network, and no setup is ever started.

mod common;

use std::{
    collections::HashMap,
    net::SocketAddr,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use axum::{
    Router,
    body::{Body, Bytes},
    extract::State,
    http::{HeaderMap, StatusCode, Uri, header},
    response::{IntoResponse, Response},
};
use base64::{Engine, prelude::BASE64_STANDARD};
use common::{Reply, Server, no_cards};
use futures_util::{StreamExt, stream};
use otc_server::{
    App, CanInstall, Config, Handover, Installer, LoadPace, Trouble, UpdateAccess, UpdatePace,
};
use otc_store::{Job, JobKind, JobState, Reason};
use ring::{
    digest::{SHA256, digest},
    rand::SystemRandom,
    signature::{Ed25519KeyPair, KeyPair},
};
use serde_json::{Value, json};
use tokio::net::TcpListener;

const LATEST: &str = "/repos/test/otcenter/releases/latest";
const SETUP: &[u8] = b"MZ this is no program at all";

fn new_key() -> Ed25519KeyPair {
    let key = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new()).unwrap();
    Ed25519KeyPair::from_pkcs8(key.as_ref()).unwrap()
}

#[derive(Clone)]
enum Says {
    Bytes(Vec<u8>),
    Status(u16),
    /// Without an end and without a length.
    Endless,
    /// Promises more than it sends.
    BreaksOff(Vec<u8>, u64),
    /// Of unknown length, and with a pause after each piece.
    Pieces(Vec<Vec<u8>>, Duration),
    Detour(String),
    Nothing,
}

#[derive(Default)]
struct Shelf {
    says: HashMap<String, Says>,
    heard: Vec<(String, HeaderMap)>,
}

/// Plays GitHub.
#[derive(Clone)]
struct Hub {
    address: SocketAddr,
    shelf: Arc<Mutex<Shelf>>,
    key: Arc<Ed25519KeyPair>,
}

async fn answer(State(shelf): State<Arc<Mutex<Shelf>>>, uri: Uri, head: HeaderMap) -> Response {
    let says = {
        let mut shelf = shelf.lock().unwrap();
        shelf.heard.push((uri.path().into(), head.clone()));
        shelf.says.get(uri.path()).cloned()
    };
    let body = |b: Body| b.into_response();
    match says.unwrap_or(Says::Status(404)) {
        Says::Bytes(bytes) => {
            let print = digest(&SHA256, &bytes);
            let tag = format!("\"{}\"", BASE64_STANDARD.encode(print));
            let known = head.get(header::IF_NONE_MATCH);
            if known.is_some_and(|k| k.as_bytes() == tag.as_bytes()) {
                return StatusCode::NOT_MODIFIED.into_response();
            }
            ([(header::ETAG, tag)], bytes).into_response()
        }
        Says::Status(status) => StatusCode::from_u16(status).unwrap().into_response(),
        Says::Endless => {
            let piece = || Ok::<_, std::io::Error>(Bytes::from(vec![b' '; 64 * 1024]));
            body(Body::from_stream(stream::repeat_with(piece)))
        }
        Says::BreaksOff(bytes, length) => {
            let broken = stream::iter([Ok(Bytes::from(bytes)), Err(std::io::Error::other("x"))]);
            let mut r = body(Body::from_stream(broken));
            r.headers_mut()
                .insert(header::CONTENT_LENGTH, length.into());
            r
        }
        Says::Pieces(pieces, pause) => {
            let pieces = stream::iter(pieces).then(move |p| async move {
                tokio::time::sleep(pause).await;
                Ok::<_, std::io::Error>(Bytes::from(p))
            });
            body(Body::from_stream(pieces))
        }
        Says::Detour(to) => (StatusCode::FOUND, [(header::LOCATION, to)]).into_response(),
        Says::Nothing => std::future::pending().await,
    }
}

impl Hub {
    async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let shelf = Arc::<Mutex<Shelf>>::default();
        let pages = Router::new().fallback(answer).with_state(shelf.clone());
        tokio::spawn(async move { axum::serve(listener, pages).await.unwrap() });
        Self {
            address,
            shelf,
            key: new_key().into(),
        }
    }

    fn says(&self, path: &str, says: Says) {
        self.shelf.lock().unwrap().says.insert(path.into(), says);
    }

    fn heard(&self, path: &str) -> usize {
        let shelf = self.shelf.lock().unwrap();
        shelf.heard.iter().filter(|(p, _)| p == path).count()
    }

    fn file(version: &str, end: &str) -> String {
        format!("/download/OTCenter-{version}{end}")
    }

    /// A good release, which `change` may spoil before it is signed and listed.
    fn release(&self, version: &str, change: impl FnOnce(&mut Release)) {
        let mut r = Release::new(version, self.key.clone());
        change(&mut r);
        let manifest = r.manifest.to_string().into_bytes();
        let signature = BASE64_STANDARD.encode(r.key.sign(&manifest));
        let files = [
            ("-setup.exe", SETUP.to_vec()),
            (".json", manifest),
            (".json.sig", signature.into_bytes()),
        ];
        let mut assets = vec![];
        for (end, bytes) in files {
            let path = Self::file(version, end);
            assets.push(json!({
                "name": format!("OTCenter-{version}{end}"),
                "size": bytes.len(),
                "browser_download_url": format!("http://{}{path}", self.address),
            }));
            self.says(&path, Says::Bytes(bytes));
        }
        let mut listed = json!({
            "tag_name": r.tag,
            "html_url": "javascript:alert(1)",
            "published_at": "2027-01-16T08:00:00Z",
            "assets": assets,
        });
        (r.list)(&mut listed);
        self.says(LATEST, Says::Bytes(listed.to_string().into_bytes()));
    }
}

struct Release {
    tag: String,
    manifest: Value,
    key: Arc<Ed25519KeyPair>,
    list: Box<dyn FnOnce(&mut Value)>,
}

impl Release {
    fn new(version: &str, key: Arc<Ed25519KeyPair>) -> Self {
        let hash = digest(&SHA256, SETUP);
        let hash: String = hash.as_ref().iter().map(|b| format!("{b:02x}")).collect();
        Self {
            tag: format!("v{version}"),
            manifest: json!({
                "product": "OTCenter",
                "version": version,
                "released": "2027-01-15",
                "windows": {
                    "name": format!("OTCenter-{version}-setup.exe"),
                    "size": SETUP.len(),
                    "sha256": hash,
                },
                "notes": { "tr": ["Yenilik"], "en": ["News"] },
            }),
            key,
            list: Box::new(|_| {}),
        }
    }
}

/// Stands in for the service with all rights.
struct Helper {
    ready: CanInstall,
    says: Mutex<Result<(), Trouble>>,
    got: Mutex<Vec<(Handover, Vec<u8>)>>,
    /// Whoever holds it lets the helper wait with its answer.
    door: tokio::sync::Mutex<()>,
    is_at_work: AtomicBool,
}

impl Helper {
    fn new() -> Arc<Self> {
        Self::with(CanInstall::Yes)
    }

    fn with(ready: CanInstall) -> Arc<Self> {
        Arc::new(Self {
            ready,
            says: Mutex::new(Ok(())),
            got: Mutex::default(),
            door: tokio::sync::Mutex::default(),
            is_at_work: AtomicBool::default(),
        })
    }

    fn count(&self) -> usize {
        self.got.lock().unwrap().len()
    }
}

#[async_trait::async_trait]
impl Installer for Helper {
    async fn readiness(&self) -> CanInstall {
        self.ready
    }

    async fn start(&self, order: &Handover) -> Result<(), Trouble> {
        let setup = std::fs::read(&order.file).unwrap_or_default();
        self.got.lock().unwrap().push((order.clone(), setup));
        let _open = self.door.lock().await;
        self.says.lock().unwrap().clone()
    }

    fn is_at_work(&self) -> bool {
        self.is_at_work.load(Ordering::Relaxed)
    }
}

const HOUR: Duration = Duration::from_secs(3600);

fn pace() -> UpdatePace {
    UpdatePace {
        first: [HOUR, HOUR],
        daily: [HOUR, HOUR],
        again: Duration::ZERO,
        silence: Duration::from_secs(2),
        look: Duration::from_millis(50),
        restart: HOUR,
    }
}

fn access(hub: &Hub, helper: &Arc<Helper>) -> UpdateAccess {
    let key = BASE64_STANDARD.encode(hub.key.public_key());
    UpdateAccess {
        repository: "https://github.com/test/otcenter".into(),
        api: format!("http://{}", hub.address),
        version: "0.1.0".into(),
        keys: otc_update::read_keys(&key),
        installer: helper.clone(),
        room: |_| None,
        pace: pace(),
    }
}

type Dir = Arc<tempfile::TempDir>;

async fn open(dir: &Dir, access: UpdateAccess) -> App {
    let config = Config {
        dir: dir.path().into(),
        loads: LoadPace::default(),
    };
    App::open_from(config, no_cards(), access).await.unwrap()
}

/// A new installation with an administrator.
async fn plant(access: UpdateAccess) -> (Server, App) {
    let dir: Dir = tempfile::tempdir().unwrap().into();
    let app = open(&dir, access).await;
    let mut s = Server::serve(app.clone(), dir).await;
    assert_eq!(s.set_up(false).await.status, 200);
    (s, app)
}

/// The same installation, started again.
async fn again(before: &Server, access: UpdateAccess) -> (Server, App) {
    let app = open(&before.dir, access).await;
    let mut s = Server::serve(app.clone(), before.dir.clone()).await;
    s.cookie.clone_from(&before.cookie);
    (s, app)
}

fn code(r: &Reply) -> (u16, &str) {
    (r.status, r.body["code"].as_str().unwrap_or_default())
}

/// Asks GitHub and waits for the end of it.
async fn check(s: &Server) -> Value {
    let r = s.send("POST", "/update/check", Value::Null).await;
    assert_eq!(r.status, 200, "{}", r.body);
    s.wait("/update", |u| u["state"] != "checking").await
}

async fn install(s: &Server) -> Reply {
    let order = json!({ "version": "0.2.0" });
    s.send("POST", "/update/install", order).await
}

/// Installs and waits until that has ended without a restart.
async fn fail(s: &Server) -> Value {
    let r = install(s).await;
    assert_eq!(r.status, 200, "{}", r.body);
    let ended = |u: &Value| ["idle", "ready"].contains(&u["state"].as_str().unwrap());
    s.wait("/update", ended).await["last"].take()
}

async fn events(s: &Server) -> Vec<(String, Value)> {
    let page = s.get("/events").await.body;
    let events = page["events"].as_array().cloned().unwrap_or_default();
    let ours = events
        .iter()
        .filter(|e| e["kind"].as_str().unwrap().starts_with("update."));
    ours.map(|e| (e["kind"].as_str().unwrap().into(), e["data"].clone()))
        .collect()
}

async fn orders(s: &Server) -> Vec<String> {
    let audit = s.get("/audit").await.body;
    let actions = audit.as_array().unwrap().iter().rev();
    actions
        .filter_map(|a| a["action"].as_str()?.strip_prefix("update."))
        .map(Into::into)
        .collect()
}

fn updates(s: &Server) -> Vec<String> {
    let dir: PathBuf = s.dir.path().join("updates");
    let files = std::fs::read_dir(dir).into_iter().flatten().flatten();
    files
        .map(|f| f.file_name().into_string().unwrap())
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_new_version_is_found_and_told_once() {
    let hub = Hub::start().await;
    hub.release("0.2.0", |_| {});
    let (mut s, app) = plant(access(&hub, &Helper::new())).await;
    let first = s.get("/update").await.body;
    assert_eq!(first["can_check"], true);
    assert_eq!(first["can_install"], "yes");
    assert_eq!(first["found"], Value::Null);
    assert_eq!(first["checked_at"], Value::Null);
    assert_eq!(first["nothing_yet"], false);
    assert_eq!(
        (&first["checks"], &first["installs"], &first["install_at"]),
        (&json!(true), &json!(false), &json!("03:30"))
    );

    let mut feed = app.live.subscribe();
    let u = check(&s).await;
    assert_eq!(
        u["found"],
        json!({
            "version": "0.2.0",
            "released": "2027-01-15",
            // Never the address in the answer.
            "page": "https://github.com/test/otcenter/releases/tag/v0.2.0",
            "notes": { "tr": ["Yenilik"], "en": ["News"] },
            "size": SETUP.len(),
        })
    );
    assert!(u["checked_at"].is_i64());
    assert_eq!(u["nothing_yet"], false);
    assert_eq!((&u["failed"], &u["state"]), (&Value::Null, &json!("idle")));
    let told = serde_json::to_value(feed.recv().await.unwrap()).unwrap();
    assert_eq!(told, json!({ "type": "update" }));

    // Nothing has changed at GitHub, and it is asked in the short way.
    let u = check(&s).await;
    assert_eq!(u["found"]["version"], "0.2.0");
    {
        let shelf = hub.shelf.lock().unwrap();
        let list: Vec<_> = shelf.heard.iter().filter(|(p, _)| p == LATEST).collect();
        assert_eq!(list.len(), 2);
        assert!(!list[0].1.contains_key(header::IF_NONE_MATCH));
        assert!(list[1].1.contains_key(header::IF_NONE_MATCH));
        for (_, head) in &shelf.heard {
            assert_eq!(head[header::USER_AGENT], "OTCenter/0.1.0");
            // Nothing about the plant leaves it.
            let known = ["host", "accept", "user-agent", "if-none-match"];
            assert!(head.keys().all(|k| known.contains(&k.as_str())), "{head:?}");
        }
    }
    let to = json!({ "to": "0.2.0" });
    assert_eq!(events(&s).await, [("update.available".into(), to)]);
    assert_eq!(orders(&s).await, ["check", "check"]);

    let people = [
        ("muhendis", "engineer"),
        ("operator", "operator"),
        ("izleyen", "viewer"),
    ];
    for (name, role) in people {
        let user =
            json!({ "username": name, "name": name, "password": "baska-bir-parola", "role": role });
        assert_eq!(s.send("POST", "/users", user).await.status, 200);
    }
    let settings = json!({ "checks": true, "installs": false, "install_at": "04:00" });
    for (name, sees) in [("muhendis", 200), ("operator", 403), ("izleyen", 403)] {
        s.login(name, "baska-bir-parola").await;
        assert_eq!(s.get("/update").await.status, sees, "{name}");
        let asked = s.send("POST", "/update/check", Value::Null).await;
        assert_eq!(asked.status, sees, "{name}");
        assert_eq!(install(&s).await.status, 403, "{name}");
        let stop = s.send("POST", "/update/stop", Value::Null).await;
        assert_eq!(stop.status, 403, "{name}");
        let set = s.send("PUT", "/update/settings", settings.clone()).await;
        assert_eq!(set.status, 403, "{name}");
        assert_eq!(s.get("/about").await.status, 200, "{name}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_answer_that_is_none_is_no_news() {
    let hub = Hub::start().await;
    let (s, _) = plant(access(&hub, &Helper::new())).await;
    // No release yet.
    let u = check(&s).await;
    assert!(u["checked_at"].is_i64());
    assert_eq!((&u["failed"], &u["found"]), (&Value::Null, &Value::Null));
    let checked_at = u["checked_at"].clone();

    let login = b"<html>Misafir a\xc4\x9f\xc4\xb1: giri\xc5\x9f yap\xc4\xb1n</html>".to_vec();
    for (says, wanted) in [
        (Says::Status(403), "update_limit"),
        (Says::Status(429), "update_limit"),
        (Says::Status(503), "update_unreachable"),
        (Says::Status(304), "update_answer"),
        (Says::Bytes(login), "update_answer"),
        (Says::Bytes(b"[1, 2]".to_vec()), "update_answer"),
        (
            Says::Bytes(b"{\"message\":\"x\"}".to_vec()),
            "update_answer",
        ),
        (Says::Bytes(vec![b'['; 900_000]), "update_answer"),
        (Says::Endless, "update_answer"),
        (Says::BreaksOff(b"{".to_vec(), 5000), "update_unreachable"),
        (Says::Nothing, "update_unreachable"),
    ] {
        hub.says(LATEST, says);
        let begun = Instant::now();
        let u = check(&s).await;
        assert_eq!(u["failed"]["code"], wanted);
        assert!(u["failed"]["at"].is_i64());
        assert_eq!(u["checked_at"], checked_at, "{wanted}");
        assert_eq!(u["found"], Value::Null);
        assert!(begun.elapsed() < Duration::from_secs(15), "{wanted}");
    }

    // What was found before stays while GitHub is silent.
    hub.release("0.2.0", |_| {});
    let u = check(&s).await;
    assert_eq!((&u["failed"], &u["state"]), (&Value::Null, &json!("idle")));
    hub.says(LATEST, Says::Status(500));
    let u = check(&s).await;
    assert_eq!(u["found"]["version"], "0.2.0");
    assert_eq!(u["failed"]["code"], "update_unreachable");
    // The failure in between must not turn into "nothing has changed".
    hub.release("0.2.1", |_| {});
    assert_eq!(check(&s).await["found"]["version"], "0.2.1");
    // The release was withdrawn.
    hub.release("0.1.0", |_| {});
    let u = check(&s).await;
    assert_eq!((&u["failed"], &u["found"]), (&Value::Null, &Value::Null));
    let told = events(&s).await;
    assert!(told.iter().all(|(kind, _)| kind == "update.available"));
    assert_eq!(told.len(), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_release_whose_parts_do_not_fit_is_not_shown() {
    let hub = Hub::start().await;
    let stranger = Hub::start().await;
    let (s, _) = plant(access(&hub, &Helper::new())).await;
    let foreign = Arc::new(new_key());
    let elsewhere = format!("http://{}/x", stranger.address);
    type Spoil = Box<dyn FnOnce(&mut Release)>;
    let list = |change: fn(&mut Value)| -> Spoil { Box::new(move |r| r.list = Box::new(change)) };
    let cases: Vec<(&str, &str, Spoil)> = vec![
        (
            "no version",
            "update_release",
            Box::new(|r| r.tag = "newest".into()),
        ),
        (
            "another tag",
            "update_release",
            Box::new(|r| r.tag = "v0.3.0".into()),
        ),
        (
            "the manifest of an older version",
            "update_release",
            Box::new(|r| {
                r.manifest["version"] = json!("0.1.9");
                r.manifest["windows"]["name"] = json!("OTCenter-0.1.9-setup.exe");
            }),
        ),
        (
            "a name that does not fit",
            "update_manifest",
            Box::new(|r| r.manifest["windows"]["name"] = json!("OTCenter-0.1.9-setup.exe")),
        ),
        (
            "another product",
            "update_manifest",
            Box::new(|r| r.manifest["product"] = json!("Other")),
        ),
        (
            "another key",
            "update_signature",
            Box::new(move |r| r.key = foreign),
        ),
        (
            "no setup",
            "update_release",
            list(|l| drop(l["assets"].as_array_mut().unwrap().remove(0))),
        ),
        (
            "no manifest",
            "update_release",
            list(|l| drop(l["assets"].as_array_mut().unwrap().remove(1))),
        ),
        (
            "no signature",
            "update_release",
            list(|l| drop(l["assets"].as_array_mut().unwrap().remove(2))),
        ),
        (
            "another size",
            "update_release",
            list(|l| l["assets"][0]["size"] = json!(5)),
        ),
        (
            "a file elsewhere",
            "update_release",
            Box::new(move |r| {
                r.list =
                    Box::new(move |l| l["assets"][1]["browser_download_url"] = json!(elsewhere));
            }),
        ),
    ];
    for (name, wanted, spoil) in cases {
        hub.release("0.2.0", spoil);
        let u = check(&s).await;
        assert_eq!(u["failed"]["code"], wanted, "{name}");
        assert_eq!(u["found"], Value::Null, "{name}");
        assert_eq!(
            code(&install(&s).await),
            (409, "update_other_version"),
            "{name}"
        );
    }

    // A manifest that does not end, and a detour to somebody else.
    hub.release("0.2.0", |_| {});
    hub.says(&Hub::file("0.2.0", ".json"), Says::Endless);
    assert_eq!(check(&s).await["failed"]["code"], "update_answer");
    let to = format!("http://{}/x", stranger.address);
    hub.says(&Hub::file("0.2.0", ".json"), Says::Detour(to));
    assert_eq!(check(&s).await["failed"]["code"], "update_answer");
    assert!(stranger.shelf.lock().unwrap().heard.is_empty());
    assert_eq!(events(&s).await, []);

    // Drafts and trial releases are nobody's business.
    hub.release("0.2.0", list(|l| l["prerelease"] = json!(true)));
    let u = check(&s).await;
    assert_eq!((&u["failed"], &u["found"]), (&Value::Null, &Value::Null));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_installation_is_handed_over_once_and_told_at_the_next_start() {
    let hub = Hub::start().await;
    hub.release("0.2.0", |_| {});
    let helper = Helper::new();
    let (s, _) = plant(access(&hub, &helper)).await;
    check(&s).await;
    std::fs::create_dir(s.dir.path().join("updates")).unwrap();
    let old = s.dir.path().join("updates/OTCenter-0.1.5-setup.exe");
    std::fs::write(&old, "old").unwrap();

    let other = json!({ "version": "0.2.1" });
    let other = s.send("POST", "/update/install", other).await;
    assert_eq!(code(&other), (409, "update_other_version"));
    // Two people press the button.
    let (a, b) = tokio::join!(install(&s), install(&s));
    assert_eq!((a.status, b.status), (200, 200));
    let u = s.wait("/update", |u| u["state"] == "installing").await;
    assert_eq!(u["last"], Value::Null);
    while helper.count() == 0 {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let late = s.send("POST", "/update/stop", Value::Null).await;
    assert_eq!(code(&late), (409, "update_too_late"));
    assert_eq!(install(&s).await.status, 200);
    {
        let got = helper.got.lock().unwrap();
        let [(order, setup)] = &got[..] else {
            panic!("handed over {} times", got.len());
        };
        assert_eq!(setup, SETUP);
        assert!(order.file.is_absolute());
        assert_eq!(order.file.parent().unwrap(), order.data.join("updates"));
        assert_eq!(order.data, std::path::absolute(s.dir.path()).unwrap());
        assert_eq!(order.backups, order.data.join("backups"));
        // Enough for the helper to see for itself.
        let manifest = BASE64_STANDARD.decode(&order.manifest).unwrap();
        let keys = access(&hub, &helper).keys;
        let m = otc_update::Manifest::open(&manifest, &order.signature, &keys).unwrap();
        assert_eq!(m.version.to_string(), "0.2.0");
    }
    assert!(!old.exists());
    assert_eq!(orders(&s).await, ["check", "install"]);

    // After a crash Windows starts the same program in the middle of the setup, which goes on.
    let is_told = |list: &[(String, Value)]| list.iter().any(|(kind, _)| kind == "update.failed");
    helper.is_at_work.store(true, Ordering::Relaxed);
    let (early, _) = again(&s, access(&hub, &helper)).await;
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let u = early.get("/update").await.body;
    assert_eq!((&u["last"], &u["state"]), (&Value::Null, &json!("ready")));
    assert!(!is_told(&events(&early).await));

    // The setup did not change anything, or went back: the same program starts again before the
    // end of the setup.
    let (same, _) = again(&s, access(&hub, &helper)).await;
    helper.is_at_work.store(false, Ordering::Relaxed);
    let u = same.wait("/update", |u| u["last"]["ok"] == false).await;
    assert_eq!(u["last"]["code"], "update_not_installed");
    assert_eq!(u["state"], "ready");
    let about = json!({ "from": "0.1.0", "to": "0.2.0", "error": "update_not_installed" });
    let told = events(&same).await;
    assert_eq!(told[0], ("update.failed".into(), about));
    again(&s, access(&hub, &helper)).await;
    assert_eq!(events(&same).await.len(), told.len());

    // At last the new program starts.
    let new = || UpdateAccess {
        version: "0.2.0".into(),
        ..access(&hub, &helper)
    };
    let (new_server, _) = again(&s, new()).await;
    let u = new_server.get("/update").await.body;
    assert_eq!((&u["found"], &u["state"]), (&Value::Null, &json!("idle")));
    assert_eq!(
        (&u["last"]["ok"], &u["last"]["to"]),
        (&json!(true), &json!("0.2.0"))
    );
    let about = json!({ "from": "0.1.0", "to": "0.2.0" });
    let told = events(&new_server).await;
    assert_eq!(told[0], ("update.done".into(), about));
    assert_eq!(updates(&s), [""; 0]);
    again(&s, new()).await;
    assert_eq!(events(&new_server).await.len(), told.len());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_setup_that_is_not_the_promised_one_never_reaches_the_helper() {
    let hub = Hub::start().await;
    hub.release("0.2.0", |_| {});
    let helper = Helper::new();
    let (s, _) = plant(access(&hub, &helper)).await;
    check(&s).await;
    let setup = Hub::file("0.2.0", "-setup.exe");
    let pieces = |bytes: &[u8]| {
        let pieces = bytes.chunks(5).map(<[u8]>::to_vec).collect();
        Says::Pieces(pieces, Duration::ZERO)
    };
    let longer = [SETUP, b" and more"].concat();
    let mut other = SETUP.to_vec();
    other[5] ^= 1;
    for (name, says, wanted) in [
        ("longer", pieces(&longer), "update_file"),
        (
            "longer and says so",
            Says::Bytes(longer.clone()),
            "update_file",
        ),
        ("endless", Says::Endless, "update_file"),
        ("shorter", pieces(&SETUP[..9]), "update_file"),
        ("another one", Says::Bytes(other), "update_file"),
        (
            "cut off",
            Says::BreaksOff(SETUP[..9].to_vec(), SETUP.len() as u64),
            "update_unreachable",
        ),
        ("silent", Says::Nothing, "update_unreachable"),
        ("gone", Says::Status(404), "update_answer"),
    ] {
        hub.says(&setup, says);
        let last = fail(&s).await;
        assert_eq!(
            (&last["ok"], &last["code"]),
            (&json!(false), &json!(wanted)),
            "{name}"
        );
        assert_eq!(updates(&s), [""; 0], "{name}");
    }
    assert_eq!(helper.count(), 0);
    // Only what was wrong is an event, not a bad line.
    let told = events(&s).await;
    let failed = told.iter().filter(|(kind, _)| kind == "update.failed");
    assert_eq!(failed.count(), 5);

    // The right one, in pieces and through a detour. Afterwards it is not fetched again.
    hub.says("/mirror", pieces(SETUP));
    hub.says(
        &setup,
        Says::Detour(format!("http://{}/mirror", hub.address)),
    );
    let refuse = Trouble::new(Trouble::CARD, "a card is being written");
    *helper.says.lock().unwrap() = Err(refuse);
    assert_eq!(fail(&s).await["code"], "update_card");
    assert_eq!(s.get("/update").await.body["state"], "ready");
    assert_eq!((helper.count(), hub.heard("/mirror")), (1, 1));
    assert_eq!(fail(&s).await["code"], "update_card");
    assert_eq!((helper.count(), hub.heard("/mirror")), (2, 1));
    // Somebody has changed the file here meanwhile.
    let file = s.dir.path().join("updates/OTCenter-0.2.0-setup.exe");
    std::fs::write(&file, vec![b'x'; SETUP.len()]).unwrap();
    assert_eq!(fail(&s).await["code"], "update_card");
    assert_eq!((helper.count(), hub.heard("/mirror")), (3, 2));
    let got = helper.got.lock().unwrap();
    assert!(got.iter().all(|(_, setup)| setup == SETUP));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_full_disk_is_noticed_before_the_download() {
    let hub = Hub::start().await;
    hub.release("0.2.0", |_| {});
    let helper = Helper::new();
    let full = UpdateAccess {
        room: |_| Some((100 << 20, 1 << 40)),
        ..access(&hub, &helper)
    };
    let (s, _) = plant(full).await;
    check(&s).await;
    assert_eq!(fail(&s).await["code"], "update_no_room");
    assert_eq!(hub.heard(&Hub::file("0.2.0", "-setup.exe")), 0);
    // A disk that does not take the file at all: here a file has the name of the folder.
    let (next, _) = again(&s, access(&hub, &helper)).await;
    let folder = s.dir.path().join("updates");
    std::fs::remove_dir(&folder).unwrap();
    std::fs::write(&folder, "").unwrap();
    assert_eq!(fail(&next).await["code"], "update_disk");
    assert_eq!(helper.count(), 0);
    // The setup lies here, but the disk has filled up since. What is free would do for the
    // setup alone, not for the copy of the database that a new version makes.
    std::fs::remove_file(&folder).unwrap();
    let refuse = Trouble::new(Trouble::CARD, "a card is being written");
    *helper.says.lock().unwrap() = Err(refuse);
    assert_eq!(fail(&next).await["code"], "update_card");
    assert_eq!(updates(&s), ["OTCenter-0.2.0-setup.exe"]);
    let tight = UpdateAccess {
        room: |_| Some((512 << 20, 1 << 40)),
        ..access(&hub, &helper)
    };
    let (last, _) = again(&s, tight).await;
    assert_eq!(fail(&last).await["code"], "update_no_room");
    assert_eq!(helper.count(), 1);
    let told = events(&last).await;
    assert!(told.iter().all(|(kind, _)| kind != "update.failed"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_download_can_be_stopped() {
    let hub = Hub::start().await;
    hub.release("0.2.0", |_| {});
    let helper = Helper::new();
    let (s, _) = plant(access(&hub, &helper)).await;
    check(&s).await;
    // Nothing to stop yet, which harms nobody.
    let stop = async || s.send("POST", "/update/stop", Value::Null).await.status;
    assert_eq!(stop().await, 200);
    let slow = SETUP.chunks(1).map(<[u8]>::to_vec).collect();
    let slow = Says::Pieces(slow, Duration::from_millis(500));
    hub.says(&Hub::file("0.2.0", "-setup.exe"), slow);
    assert_eq!(install(&s).await.body["state"], "downloading");
    let u = s.wait("/update", |u| u["done"].as_u64() > Some(1)).await;
    assert_eq!(u["state"], "downloading");
    assert_eq!(u["total"], SETUP.len());
    assert_eq!(updates(&s), ["OTCenter-0.2.0-setup.exe.part"]);
    assert_eq!(stop().await, 200);
    let u = s.wait("/update", |u| u["state"] == "idle").await;
    assert_eq!(u["last"]["code"], "update_stopped");
    assert_eq!(updates(&s), [""; 0]);
    assert_eq!(helper.count(), 0);
    assert_eq!(orders(&s).await, ["check", "install", "stop"]);
    let told = events(&s).await;
    assert!(told.iter().all(|(kind, _)| kind != "update.failed"));
}

fn job(kind: JobKind, device: &str) -> Job {
    Job {
        id: otc_store::new_id(),
        kind,
        // As the server does it: a second copy belongs to no device.
        device_id: (kind != JobKind::Copy).then(|| device.into()),
        reason: Reason::Manual,
        actor: "admin".into(),
        state: JobState::Running,
        done: 0,
        total: 0,
        step: String::new(),
        error_kind: None,
        error_text: None,
        result: json!({}),
        created_at: 0,
        finished_at: None,
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn important_work_is_not_interrupted() {
    let hub = Hub::start().await;
    hub.release("0.2.0", |_| {});
    let helper = Helper::new();
    let (s, app) = plant(access(&hub, &helper)).await;
    check(&s).await;
    let area = s.get("/areas").await.body[0]["id"].clone();
    let device = json!({ "area_id": area, "model_id": "generic.plc.compact", "name": "P1", "host": "", "driver": null });
    let device = s.send("POST", "/devices", device).await;
    let id = device.body["id"].as_str().unwrap().to_owned();
    let keys = [
        id.clone(),
        format!("data:{id}"),
        "card".into(),
        format!("load:{id}"),
        "copy:x".into(),
    ];
    let kinds = [
        JobKind::Backup,
        JobKind::Data,
        JobKind::CardWrite,
        JobKind::Load,
        JobKind::Copy,
    ];
    for (key, kind) in keys.iter().zip(kinds) {
        assert!(app.jobs.enter(key, job(kind, &id)).is_ok());
    }
    assert_eq!(install(&s).await.status, 200);
    let waits =
        async |wanted: Value| s.wait("/update", |u| u["waits_for"] == wanted).await["state"].take();
    assert_eq!(waits(json!(["job", "card", "load"])).await, "waiting");
    app.jobs.leave(&keys[0]);
    app.jobs.leave(&keys[2]);
    assert_eq!(waits(json!(["job", "load"])).await, "waiting");
    app.jobs.leave(&keys[1]);
    assert_eq!(waits(json!(["load"])).await, "waiting");
    assert_eq!(helper.count(), 0);

    // The computer is restarted while it waits. Nothing happens behind anybody's back then.
    let late = Helper::new();
    let (next, _) = again(&s, access(&hub, &late)).await;
    let u = next.get("/update").await.body;
    assert_eq!(
        (&u["state"], &u["last"]["ok"]),
        (&json!("ready"), &json!(false))
    );
    assert_eq!(u["last"]["code"], "update_interrupted");
    assert_eq!(late.count(), 0);
    let told = events(&next).await;
    assert!(told.iter().all(|(kind, _)| kind != "update.failed"));

    // The second copy goes on later, so it is not waited for.
    app.jobs.leave(&keys[3]);
    s.wait("/update", |u| u["state"] == "installing").await;
    while helper.count() == 0 {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nothing_new_begins_while_a_version_is_being_installed() {
    let hub = Hub::start().await;
    hub.release("0.2.0", |_| {});
    let helper = Helper::new();
    let refusal = Trouble::new(Trouble::HELPER_REFUSED, "no");
    *helper.says.lock().unwrap() = Err(refusal);
    let (s, app) = plant(access(&hub, &helper)).await;
    check(&s).await;
    let area = s.get("/areas").await.body[0]["id"].clone();
    let device = json!({ "area_id": area, "model_id": "schneider.m241.tm241ce24t", "name": "P1",
                         "driver": "schneider-ftp", "host": "127.0.0.1", "port": 9 });
    let device = s.send("POST", "/devices", device).await;
    assert_eq!(device.status, 200, "{}", device.body);
    let id = device.body["id"].as_str().unwrap().to_owned();
    let disk = tempfile::tempdir().unwrap();
    // Copies that begin by themselves do so only after fifteen seconds.
    let target = json!({ "name": "Arşiv", "kind": "folder", "path": disk.path(), "daily_at": 180,
                         "enabled": true, "screens": false });
    let target = s.send("POST", "/copies", target).await;
    assert_eq!(target.status, 200, "{}", target.body);
    let target = target.body["id"].as_str().unwrap().to_owned();
    let start = async |path: String| s.send("POST", &path, json!({})).await;
    let upload = async || {
        let head = format!(
            "POST /api/v1/devices/{id}/card-images?name=a.img HTTP/1.1\r\nHost: {}\r\n\
             Connection: close\r\nX-OTC: 1\r\nCookie: otc_session={}\r\nContent-Length: 512\r\n\r\n",
            s.addr, s.cookie
        );
        s.raw([head.into_bytes(), vec![0; 512]].concat()).await
    };

    let door = helper.door.lock().await;
    assert_eq!(install(&s).await.status, 200);
    s.wait("/update", |u| u["state"] == "installing").await;
    for path in [
        format!("/devices/{id}/backup"),
        format!("/copies/{target}/start"),
        format!("/copies/{target}/check"),
    ] {
        let r = start(path.clone()).await;
        assert_eq!(code(&r), (409, "update_installing"), "{path}");
    }
    assert_eq!(code(&upload().await), (409, "update_installing"));
    // Work of every kind takes its place in the same way.
    let entered = app.jobs.enter("card", job(JobKind::CardWrite, &id));
    assert_eq!(
        entered.unwrap_err().or("card_busy").code,
        "update_installing"
    );

    // It has failed, so everything goes on as before.
    drop(door);
    s.wait("/update", |u| u["state"] == "ready").await;
    assert_eq!(upload().await.status, 200);
    let r = start(format!("/copies/{target}/check")).await;
    assert_eq!(r.status, 200, "{}", r.body);
    let r = start(format!("/devices/{id}/backup")).await;
    assert_eq!(r.status, 200, "{}", r.body);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_setup_that_never_stops_the_server_has_failed() {
    let hub = Hub::start().await;
    hub.release("0.2.0", |_| {});
    let helper = Helper::new();
    let mut access = access(&hub, &helper);
    access.pace.restart = Duration::from_millis(300);
    let (s, _) = plant(access).await;
    check(&s).await;
    assert_eq!(fail(&s).await["code"], "update_no_restart");
    assert_eq!(helper.count(), 1);
    assert_eq!(events(&s).await[0].0, "update.failed");
}

/// The time of the server as `HH:MM`, which is due at once.
fn now() -> String {
    jiff::ZonedDateTime::now().strftime("%H:%M").to_string()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_automatic_installation_that_failed_is_not_repeated() {
    let hub = Hub::start().await;
    hub.release("0.2.0", |_| {});
    let helper = Helper::new();
    let refusal = Trouble::new(Trouble::HELPER_REFUSED, "no");
    *helper.says.lock().unwrap() = Err(refusal);
    let (s, _) = plant(access(&hub, &helper)).await;
    check(&s).await;
    let set = async |s: &Server, installs: bool, at: String| {
        let settings = json!({ "checks": true, "installs": installs, "install_at": at });
        s.send("PUT", "/update/settings", settings).await
    };
    for bad in ["", "3:30", "24:00", "now"] {
        let r = set(&s, true, bad.into()).await;
        assert_eq!(code(&r), (422, "update_time"), "{bad}");
    }
    // Off by default.
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(helper.count(), 0);

    let r = set(&s, true, now()).await;
    assert_eq!((r.status, &r.body["installs"]), (200, &json!(true)));
    let u = s.wait("/update", |u| u["last"]["ok"] == false).await;
    assert_eq!(u["last"]["code"], "update_helper_refused");
    assert_eq!(events(&s).await[0].0, "update.failed");
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(helper.count(), 1);
    // Neither after a restart nor at another time.
    let (next, _) = again(&s, access(&hub, &helper)).await;
    set(&next, true, now()).await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(helper.count(), 1);
    // Whoever asks for it by hand gets it.
    assert_eq!(install(&next).await.status, 200);
    next.wait("/update", |u| u["state"] == "ready").await;
    assert_eq!(helper.count(), 2);
    // Only orders of people are in the audit trail.
    assert_eq!(
        orders(&next).await,
        ["check", "settings", "settings", "install"]
    );
}

/// As if everything that was asked for had been a day earlier.
fn a_day_later(s: &Server) {
    let db = otc_store::Db::open(&s.dir.path().join("otcenter.db")).unwrap();
    let sql = "UPDATE setting SET value = json_set(value, '$.at', value ->> '$.at' - 86400000) \
               WHERE key = 'update.asked'";
    let changed = db.run_blocking(|c| Ok(c.execute(sql, [])?)).unwrap();
    assert_eq!(changed, 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_helper_that_does_not_answer_gets_a_few_nights() {
    let hub = Hub::start().await;
    hub.release("0.2.0", |_| {});
    let helper = Helper::new();
    let silence = Trouble::new(Trouble::HELPER, "no answer");
    *helper.says.lock().unwrap() = Err(silence);
    let (s, _) = plant(access(&hub, &helper)).await;
    check(&s).await;
    // Whoever asks by hand uses up none of the nights.
    assert_eq!(fail(&s).await["code"], "update_helper");
    a_day_later(&s);
    let on = json!({ "checks": true, "installs": true, "install_at": now() });
    assert_eq!(s.send("PUT", "/update/settings", on).await.status, 200);
    let night = async |n: usize, wanted: &str| {
        for _ in 0..500 {
            let u = s.get("/update").await.body;
            if helper.count() == n + 1 && u["state"] == "ready" {
                assert_eq!(u["last"]["code"], wanted, "night {n}");
                return;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("nothing happened in night {n}");
    };
    for n in 1..=3 {
        night(n, "update_helper").await;
        assert!(
            events(&s)
                .await
                .iter()
                .all(|(kind, _)| kind != "update.failed")
        );
        a_day_later(&s);
    }
    night(4, "update_helper_gone").await;
    let about = json!({ "from": "0.1.0", "to": "0.2.0", "error": "update_helper_gone" });
    assert_eq!(events(&s).await[0], ("update.failed".into(), about));
    a_day_later(&s);
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(helper.count(), 5);
    // Whoever asks for it by hand gets it, and that begins no new row of nights.
    assert_eq!(fail(&s).await["code"], "update_helper");
    a_day_later(&s);
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(helper.count(), 6);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_version_that_was_taken_back_is_not_installed_at_night() {
    type Change = fn(&Hub);
    let cases: [(&str, Change, usize); 4] = [
        ("still there", |_| {}, 1),
        ("gone", |hub| hub.says(LATEST, Says::Status(404)), 0),
        ("an older one again", |hub| hub.release("0.1.0", |_| {}), 0),
        ("no answer", |hub| hub.says(LATEST, Says::Status(500)), 0),
    ];
    for (name, change, wanted) in cases {
        let hub = Hub::start().await;
        hub.release("0.2.0", |_| {});
        let helper = Helper::new();
        // Finds it and does nothing more: it runs on beside the next one.
        let mut first = access(&hub, &helper);
        first.pace.look = HOUR;
        let (s, _) = plant(first).await;
        assert_eq!(check(&s).await["found"]["version"], "0.2.0", "{name}");
        change(&hub);

        let (next, _) = again(&s, access(&hub, &helper)).await;
        let on = json!({ "checks": true, "installs": true, "install_at": now() });
        let r = next.send("PUT", "/update/settings", on).await;
        assert_eq!(r.status, 200, "{}", r.body);
        tokio::time::sleep(Duration::from_millis(800)).await;
        assert_eq!(helper.count(), wanted, "{name}");
        // Once, not with every round.
        assert_eq!(hub.heard(LATEST), 2, "{name}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn switching_automatic_installations_off_ends_the_one_that_waits() {
    let hub = Hub::start().await;
    hub.release("0.2.0", |_| {});
    let helper = Helper::new();
    let (s, _) = plant(access(&hub, &helper)).await;
    check(&s).await;
    hub.says(&Hub::file("0.2.0", "-setup.exe"), Says::Nothing);
    let on = json!({ "checks": true, "installs": true, "install_at": now() });
    s.send("PUT", "/update/settings", on).await;
    s.wait("/update", |u| u["state"] == "downloading").await;
    let off = json!({ "checks": true, "installs": false, "install_at": "03:30" });
    s.send("PUT", "/update/settings", off).await;
    let u = s.wait("/update", |u| u["state"] == "idle").await;
    assert_eq!(u["last"]["code"], "update_stopped");
    assert_eq!(helper.count(), 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_daily_look_can_be_switched_off() {
    let hub = Hub::start().await;
    hub.release("0.2.0", |_| {});
    let helper = Helper::new();
    let (s, _) = plant(access(&hub, &helper)).await;
    let set = async |s: &Server, checks: bool| {
        let settings = json!({ "checks": checks, "installs": false, "install_at": "03:30" });
        let r = s.send("PUT", "/update/settings", settings).await;
        assert_eq!(r.status, 200, "{}", r.body);
    };
    set(&s, false).await;
    let soon = || {
        let mut access = access(&hub, &helper);
        access.pace.first = [Duration::from_millis(50), Duration::from_millis(100)];
        access
    };
    let (next, _) = again(&s, soon()).await;
    tokio::time::sleep(Duration::from_millis(600)).await;
    assert_eq!(hub.heard(LATEST), 0);
    set(&next, true).await;
    let u = next.wait("/update", |u| u["found"] != Value::Null).await;
    assert_eq!(u["found"]["version"], "0.2.0");
    assert_eq!(hub.heard(LATEST), 1);
    // It looks by itself, so nobody is named.
    assert_eq!(orders(&next).await, ["settings", "settings"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn people_do_not_ask_all_the_time() {
    let hub = Hub::start().await;
    hub.says(LATEST, Says::Nothing);
    let mut access = access(&hub, &Helper::new());
    access.pace.again = HOUR;
    let (s, _) = plant(access).await;
    let ask = async || s.send("POST", "/update/check", Value::Null).await;
    // The second one sees the look of the first.
    let (a, b) = tokio::join!(ask(), ask());
    assert_eq!((a.status, b.status), (200, 200));
    s.wait("/update", |u| u["state"] == "idle").await;
    assert_eq!(hub.heard(LATEST), 1);
    assert_eq!(code(&ask().await), (429, "update_too_soon"));
    assert_eq!(orders(&s).await, ["check"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn what_is_missing_is_said_beforehand() {
    let hub = Hub::start().await;
    hub.release("0.2.0", |_| {});
    let nowhere = UpdateAccess {
        repository: String::new(),
        ..access(&hub, &Helper::new())
    };
    let (s, _) = plant(nowhere).await;
    assert_eq!(s.get("/update").await.body["can_check"], false);
    let asked = s.send("POST", "/update/check", Value::Null).await;
    assert_eq!(code(&asked), (409, "update_no_repository"));
    assert_eq!(s.get("/about").await.body["repository"], Value::Null);

    let keyless = UpdateAccess {
        keys: vec![],
        ..access(&hub, &Helper::new())
    };
    let (next, _) = again(&s, keyless).await;
    let u = check(&next).await;
    assert_eq!(u["can_install"], "no_key");
    // Nobody vouches for more than the version and the page.
    assert_eq!(u["found"]["version"], "0.2.0");
    assert_eq!(u["found"]["released"], "2027-01-16");
    assert_eq!(u["found"]["notes"], json!({ "tr": [], "en": [] }));
    assert_eq!(hub.heard(&Hub::file("0.2.0", ".json")), 0);
    assert_eq!(code(&install(&next).await), (409, "update_no_key"));
    // The next program knows the key, so "nothing has changed" is not enough for it.
    let (next, _) = again(&s, access(&hub, &Helper::new())).await;
    assert_eq!(
        check(&next).await["found"]["notes"]["tr"],
        json!(["Yenilik"])
    );

    for (ready, word) in [
        (CanInstall::ByHand, "by_hand"),
        (CanInstall::NoHelper, "no_helper"),
        (CanInstall::NotWindows, "not_windows"),
    ] {
        let helper = Helper::with(ready);
        let (next, _) = again(&s, access(&hub, &helper)).await;
        assert_eq!(next.get("/update").await.body["can_install"], word);
        let r = install(&next).await;
        assert_eq!(code(&r), (409, &*format!("update_{word}")));
        assert_eq!(helper.count(), 0);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn everybody_who_is_signed_in_sees_what_this_program_is() {
    let hub = Hub::start().await;
    let (mut s, _) = plant(access(&hub, &Helper::new())).await;
    let about = s.get("/about").await.body;
    assert_eq!(about["version"], "0.1.0");
    assert_eq!(about["repository"], "https://github.com/test/otcenter");
    assert_eq!(about["installed"], "by_hand");
    let r = s.get("/about/licences/agpl").await;
    assert_eq!(r.status, 200);
    assert!(r.head.contains("content-type: text/plain"));
    let text = String::from_utf8(r.bytes).unwrap();
    assert!(text.contains("GNU AFFERO GENERAL PUBLIC LICENSE"));
    assert_eq!(
        s.get("/about/licences/..%2F..%2FCargo.toml").await.status,
        404
    );
    s.cookie.clear();
    for path in ["/about", "/about/licences/agpl", "/update"] {
        assert_eq!(s.get(path).await.status, 401, "{path}");
    }
}

/// Collects what goes into the log.
#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Log {
    fn write(&mut self, text: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().write(text)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Set for a test that has started itself once more.
const ALONE: &str = "OTC_TEST_UPDATE_ALONE";

fn is_alone() -> bool {
    std::env::var_os(ALONE).is_some()
}

/// Runs one test of this file in a program of its own, because it needs something that belongs
/// to a whole program.
fn alone(test: &str, change: impl FnOnce(&mut std::process::Command)) {
    let mut program = std::process::Command::new(std::env::current_exe().unwrap());
    program
        .args(["--exact", test, "--nocapture"])
        .env(ALONE, "1");
    change(&mut program);
    let done = program.output().unwrap();
    let text = String::from_utf8_lossy(&done.stdout);
    let errors = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success(), "{text}\n{errors}");
    assert!(text.contains("1 passed"), "{text}");
}

#[test]
fn a_plant_without_the_internet_has_one_line_in_its_log() {
    match is_alone() {
        true => without_the_internet(),
        false => alone(
            "a_plant_without_the_internet_has_one_line_in_its_log",
            |_| {},
        ),
    }
}

#[tokio::main]
async fn without_the_internet() {
    let log = Log::default();
    let out = log.clone();
    tracing_subscriber::fmt()
        .with_writer(move || out.clone())
        .init();
    let count = |text: &str| {
        let log = log.0.lock().unwrap();
        String::from_utf8_lossy(&log).matches(text).count()
    };

    let hub = Hub::start().await;
    hub.release("0.2.0", |_| {});
    // Nobody listens there any more.
    let gone = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let nobody = format!("http://{}", gone.local_addr().unwrap());
    drop(gone);
    let offline = || UpdateAccess {
        api: nobody.clone(),
        ..access(&hub, &Helper::new())
    };
    let (s, _) = plant(offline()).await;
    for _ in 0..3 {
        let u = check(&s).await;
        assert_eq!(u["failed"]["code"], "update_unreachable");
    }
    let (next, _) = again(&s, offline()).await;
    check(&next).await;
    assert_eq!(count("cannot look for a new version"), 1);
    assert_eq!(count("WARN"), 0);
    assert_eq!(events(&next).await, []);

    let (next, _) = again(&s, access(&hub, &Helper::new())).await;
    check(&next).await;
    check(&next).await;
    assert_eq!(count("works again"), 1);
}

#[test]
fn a_proxy_of_the_environment_is_used() {
    if is_alone() {
        return through_the_proxy();
    }
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let hub = runtime.block_on(Hub::start());
    hub.says(LATEST, Says::Status(404));
    alone("a_proxy_of_the_environment_is_used", |program| {
        program
            .env("HTTP_PROXY", format!("http://{}", hub.address))
            .env_remove("NO_PROXY")
            .env_remove("REQUEST_METHOD");
    });
    assert_eq!(hub.heard(LATEST), 1);
}

#[tokio::main]
async fn through_the_proxy() {
    let hub = Hub::start().await;
    let access = UpdateAccess {
        // Names that end with .invalid lead nowhere, so only a proxy can answer.
        api: "http://releases.invalid".into(),
        ..access(&hub, &Helper::new())
    };
    let (s, _) = plant(access).await;
    let u = check(&s).await;
    assert_eq!(u["failed"], Value::Null);
    assert!(u["checked_at"].is_i64());
    // Nobody may call that up to date.
    assert_eq!(u["nothing_yet"], true);
}
