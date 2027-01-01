//! A maker's program on the engineering computer, from the wish on the server to the file in
//! the device. The program is this test itself, started once more.

mod common;

use std::{
    path::{Path, PathBuf},
    process::exit,
    time::Duration,
};

use common::Server;
use otc_bridge::{Bridge, Config, tool::Tool};
use otc_core::bridge::Purpose;
use serde_json::{Value, json};
use tokio::{sync::watch, task::JoinHandle};

const PASSWORD: &str = "cihaz-parolasi";

/// Where the device of this address keeps its program.
fn device_of(address: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("device-{address}"))
}

/// No test: what the bridge starts.
#[test]
fn maker_program() {
    let Ok(folder) = std::env::var("OTC_FOLDER") else {
        return;
    };
    let value = |name: &str| std::env::var(format!("OTC_{name}")).unwrap_or_default();
    let folder = Path::new(&folder);
    if let Ok(project) = std::env::var("OTC_PROJECT") {
        let closed = std::fs::read_to_string(Path::new(&project).join("main.zzz")).unwrap();
        if closed.contains("bozuk") {
            eprintln!("no licence for the export");
            exit(1);
        }
        let open = closed.trim_start_matches("\0\u{1}closed ");
        std::fs::write(folder.join("main.scl"), open).unwrap();
        exit(0);
    }
    if let Some(mood) = value("NAME").strip_prefix("Panel PC") {
        make_image(folder, mood.trim());
    }
    let device = device_of(&value("ADDRESS"));
    if value("EXTRA") == "kilitli" {
        eprintln!("the upload is locked");
        exit(3);
    }
    if value("PASSWORD") != PASSWORD {
        exit(5);
    }
    println!("connected to {}", value("NAME"));
    if value("EXTRA") == "saat" {
        let now = std::time::SystemTime::now();
        std::fs::write(folder.join("project.zzz"), format!("\0\u{1}{now:?}")).unwrap();
    }
    let sent = folder.join("main.scl");
    if sent.exists() && value("EXTRA") == "calisiyor" {
        eprintln!("nothing was written: the controller is in Run");
        exit(6);
    }
    if sent.exists() && value("EXTRA") == "yavas" {
        std::fs::write(device.with_extension("begun"), "").unwrap();
        std::thread::sleep(Duration::from_secs(3));
    }
    let is_load = sent.exists();
    match is_load {
        true => std::fs::copy(sent, device),
        false => std::fs::copy(device, sent),
    }
    .unwrap();
    if is_load {
        println!("loaded with {PASSWORD}; the CPU was left in STOP");
    }
    exit(0);
}

/// What the image of a Windows volume begins with, and more than one packet of the rest.
fn image() -> String {
    format!("MSWIM\0\0\0{}", "disk ".repeat(700_001))
}

fn make_image(folder: &Path, mood: &str) -> ! {
    println!("creating a shadow copy");
    match mood {
        "bozuk" => {
            eprintln!("the disk is locked by BitLocker");
            exit(1);
        }
        "agir" => std::thread::sleep(Duration::from_secs(60)),
        "iki" => std::fs::write(folder.join("D.wim"), image()).unwrap(),
        "metin" => {
            std::fs::write(folder.join("rapor.txt"), "no image").unwrap();
            exit(0);
        }
        _ => {}
    }
    std::fs::write(folder.join("C.wim"), image()).unwrap();
    exit(0);
}

fn tool(name: &str, purpose: Purpose) -> Tool {
    Tool {
        name: name.into(),
        purpose,
        program: std::env::current_exe().unwrap(),
        arguments: ["maker_program", "--exact", "--nocapture"]
            .map(Into::into)
            .into(),
        minutes: 1,
        folder: None,
    }
}

/// A server, a bridge that asks often, and a device whose program only the maker's program
/// can read and write.
struct Plant {
    server: Server,
    device: String,
    way: Value,
    file: PathBuf,
    config: Config,
    asking: JoinHandle<()>,
    leave: watch::Sender<bool>,
}

/// Asks often, where the program itself asks every 15 seconds.
fn ask(mut bridge: Bridge, leave: &watch::Sender<bool>) -> JoinHandle<()> {
    let leave = leave.subscribe();
    tokio::spawn(async move {
        while !*leave.borrow() {
            let _ = bridge.round().await;
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        bridge.close().await;
    })
}

impl Plant {
    async fn start(address: &str) -> Self {
        Self::start_with(address, None).await
    }

    async fn start_with(address: &str, allowed: Option<&Path>) -> Self {
        let server = Server::start().await;
        server.open_network().await;
        let (bridge_id, pairing) = server.new_bridge().await;
        let tools = vec![
            tool("Oku", Purpose::Read),
            tool("Yükle", Purpose::Write),
            tool("Dışa aktar", Purpose::Export),
            tool("C diski", Purpose::Image),
        ];
        let mut config = Config {
            server: pairing,
            allowed: vec![],
            tools,
        };
        if let Some(folder) = allowed {
            config.allow(folder).unwrap();
        }
        let mut bridge = Bridge::new(config.clone()).unwrap();
        bridge.round().await.unwrap();
        let leave = watch::Sender::new(false);
        let asking = ask(bridge, &leave);
        let area = server.get("/areas").await[0]["id"].clone();
        let way = json!({ "driver": "engineering-pc",
            "options": { "bridge": bridge_id, "read": "Oku", "write": "Yükle" } });
        let input = json!({ "area_id": area, "model_id": "generic.plc.compact", "name": "Pres 1",
            "driver": "modbus", "host": address, "program": way });
        let (status, _, d) = server.send("POST", "/devices", input).await;
        assert_eq!(status, 200, "{d}");
        let device = d["id"].as_str().unwrap().to_owned();
        let plant = Self {
            server,
            device,
            way,
            file: device_of(address),
            config,
            asking,
            leave,
        };
        plant.password(PASSWORD).await;
        plant
    }

    /// Starts the program on the engineering computer anew. It knows nothing of before.
    fn restart(&mut self) {
        self.asking.abort();
        self.asking = ask(Bridge::new(self.config.clone()).unwrap(), &self.leave);
    }

    /// Ends the program on the engineering computer in the usual way.
    async fn close_bridge(&mut self, longest: Duration) {
        self.leave.send_replace(true);
        let closed = tokio::time::timeout(longest, &mut self.asking).await;
        closed.expect("the bridge does not end").unwrap();
    }

    async fn wait_for(&self, is_so: impl Fn(&Value) -> bool) {
        for _ in 0..600 {
            if is_so(&self.server.get("/jobs").await) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("not reached: {}", self.server.get("/jobs").await);
    }

    async fn password(&self, password: &str) {
        let path = format!("/devices/{}/password", self.device);
        let body = json!({ "password": password, "program": true });
        let (status, _, d) = self.server.send("PUT", &path, body).await;
        assert_eq!(status, 200, "{d}");
    }

    /// Waits for the end of the job that this answer names.
    async fn end(&self, (status, _, job): (u16, String, Value)) -> Value {
        assert_eq!(status, 200, "{job}");
        for _ in 0..600 {
            let jobs = self.server.get("/jobs").await;
            let jobs = jobs.as_array().unwrap();
            let now = jobs.iter().find(|j| j["id"] == job["id"]).unwrap();
            if !now["finished_at"].is_null() {
                return now.clone();
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("the job does not end: {job}");
    }

    async fn backup(&self) -> Value {
        let path = format!("/devices/{}/backup", self.device);
        let answer = self.server.send("POST", &path, json!({ "note": "" })).await;
        self.end(answer).await
    }

    /// Waits for this many versions.
    async fn arrived(&self, count: usize) -> Value {
        for _ in 0..600 {
            let versions = self.versions().await;
            if versions.as_array().unwrap().len() >= count {
                return versions;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("no version {count}: {}", self.server.get("/watches").await);
    }

    async fn rename(&self, name: &str) {
        let url = format!("/devices/{}", self.device);
        let mut device = self.server.get(&url).await;
        device["name"] = json!(name);
        device["program"] = self.way.clone();
        let (status, _, d) = self.server.send("PUT", &url, device).await;
        assert_eq!(status, 200, "{d}");
    }

    async fn make_image(&self, tool: &str) -> (u16, String, Value) {
        let path = format!("/devices/{}/card-images/computer", self.device);
        let input =
            json!({ "bridge": self.way["options"]["bridge"], "tool": tool, "note": "Bakım" });
        self.server.send("POST", &path, input).await
    }

    async fn images(&self) -> Value {
        let path = format!("/devices/{}/card-images", self.device);
        self.server.get(&path).await["images"].clone()
    }

    /// Everything that lies in the folder with the images of the device.
    fn image_files(&self) -> usize {
        let mut folders = vec![self.server.dir.path().to_path_buf()];
        let mut count = 0;
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(folder).unwrap().flatten() {
                match entry.path() {
                    p if p.is_dir() => folders.push(p),
                    p => count += usize::from(p.to_string_lossy().contains("images")),
                }
            }
        }
        count
    }

    async fn versions(&self) -> Value {
        let path = format!("/devices/{}/versions", self.device);
        self.server.get(&path).await
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_schedule_starts_the_makers_software_by_itself() {
    let p = Plant::start("127.0.0.1").await;
    std::fs::write(&p.file, "A := 1;").unwrap();
    // A device that does not answer is not backed up, so this one has an open port.
    let port = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("/devices/{}", p.device);
    let mut device = p.server.get(&url).await;
    device["driver"] = json!("tcp");
    device["port"] = json!(port.local_addr().unwrap().port());
    device["program"] = p.way.clone();
    let (status, _, d) = p.server.send("PUT", &url, device).await;
    assert_eq!(status, 200, "{d}");
    let check = format!("{url}/check");
    p.server.send("POST", &check, Value::Null).await;

    // Nobody asks for it.
    let versions = p.arrived(1).await;
    assert_eq!(versions[0]["reason"], "schedule", "{versions}");
    assert_eq!(versions[0]["actor"], "", "{versions}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_program_is_read_and_written_back_by_the_makers_software() {
    let p = Plant::start("192.0.2.10").await;
    let s = &p.server;
    let offered = &s.get("/bridges").await[0]["tools"];
    assert_eq!(offered[1]["name"], "Yükle");

    std::fs::write(&p.file, "A := 1;").unwrap();
    let job = p.backup().await;
    assert_eq!(
        (&job["state"], &job["result"]["number"]),
        (&json!("done"), &json!(1)),
        "{job}"
    );
    std::fs::write(&p.file, "A := 2;").unwrap();
    assert_eq!(p.backup().await["result"]["number"], 2);
    let again = p.backup().await;
    assert_eq!(again["result"], json!({ "unchanged": true }));

    // Somebody has changed the device since then, and nobody has noticed yet.
    std::fs::write(&p.file, "A := 3;").unwrap();
    let versions = p.versions().await;
    let first = versions[1]["id"].as_str().unwrap();
    assert_eq!(
        (&versions[1]["number"], &versions[1]["restorable"]),
        (&json!(1), &json!(true))
    );
    let path = format!("/versions/{first}/restore");
    let look = s.get(&path).await;
    assert_eq!(
        (
            &look["way"],
            &look["program"],
            &look["computer"],
            &look["doubts"]
        ),
        (
            &json!("program"),
            &json!("Yükle"),
            &json!("MUH-PC"),
            &json!([])
        ),
    );
    assert_eq!(look["ask_same_device"], true);

    let whole = json!({ "device_name": "Pres 1", "safety": true, "same_device": true });
    for (key, value, code) in [
        ("device_name", json!("Pres"), "restore_name_mismatch"),
        ("safety", json!(false), "restore_safety_needed"),
        ("same_device", json!(false), "restore_model_needed"),
    ] {
        let mut input = whole.clone();
        input[key] = value;
        let (status, _, e) = s.send("POST", &path, input).await;
        assert_eq!((status, &e["code"]), (422, &json!(code)), "{e}");
    }
    assert_eq!(std::fs::read_to_string(&p.file).unwrap(), "A := 3;");

    let job = p.end(s.send("POST", &path, whole).await).await;
    let result = &job["result"];
    assert_eq!(job["state"], "done", "{job}");
    assert_eq!(
        (&result["end"], &result["check"]),
        (&json!("done"), &json!("same")),
        "{job}"
    );
    assert_eq!(result["before"], 3, "what was there is kept");
    assert_eq!(result["said"], "loaded with ***; the CPU was left in STOP");
    assert_eq!(std::fs::read_to_string(&p.file).unwrap(), "A := 1;");
    let versions = p.versions().await;
    assert_eq!(versions[3]["note"], "connected to Pres 1");
    let tell = |v: &Value| (v["number"].clone(), v["reason"].clone());
    assert_eq!(tell(&versions[0]), (json!(4), json!("restore")));
    assert_eq!(tell(&versions[1]), (json!(3), json!("before_restore")));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nothing_is_written_when_the_present_program_cannot_be_read() {
    let p = Plant::start("192.0.2.11").await;
    std::fs::write(&p.file, "A := 1;").unwrap();
    assert_eq!(p.backup().await["state"], "done");
    std::fs::write(&p.file, "A := 2;").unwrap();
    let id = p.versions().await[0]["id"].as_str().unwrap().to_owned();
    let path = format!("/versions/{id}/restore");
    let input = json!({ "device_name": "Pres 1", "safety": true, "same_device": true });

    p.password("yanlis").await;
    let job = p.backup().await;
    assert_eq!(
        (&job["state"], &job["error_kind"]),
        (&json!("failed"), &json!("auth"))
    );
    let job = p
        .end(p.server.send("POST", &path, input.clone()).await)
        .await;
    assert_eq!(
        (&job["result"]["end"], &job["error_kind"]),
        (&json!("unchanged"), &json!("auth"))
    );
    assert_eq!(std::fs::read_to_string(&p.file).unwrap(), "A := 2;");

    // A locked device is told as locked, and what the program said comes with it.
    let url = format!("/devices/{}", p.device);
    let mut device = p.server.get(&url).await;
    device["program"] = p.way.clone();
    device["program"]["options"]["extra"] = json!("kilitli");
    let (status, _, d) = p.server.send("PUT", &url, device.clone()).await;
    assert_eq!(status, 200, "{d}");
    let job = p.backup().await;
    assert_eq!(job["error_kind"], "protected", "{job}");
    assert!(
        job["error_text"]
            .as_str()
            .unwrap()
            .contains("the upload is locked"),
        "{job}"
    );

    // Without a program for loading there is no way, and it is said before anybody agrees.
    device["program"] = p.way.clone();
    device["program"]["options"]["write"] = json!("");
    p.server.send("PUT", &url, device.clone()).await;
    let look = p.server.get(&path).await;
    assert_eq!(
        (&look["way"], &look["doubts"][0]["code"]),
        (&json!(null), &json!("restore_no_way"))
    );
    let (status, _, e) = p.server.send("POST", &path, input).await;
    assert_eq!((status, &e["code"]), (409, &json!("restore_no_way")));

    // A bridge that nobody knows is refused when the device is saved.
    device["program"]["options"]["bridge"] = json!("x");
    let (status, _, e) = p.server.send("PUT", &url, device).await;
    assert_eq!((status, &e["code"]), (422, &json!("invalid_bridge")));
}

/// The project of the maker is closed; what its software exports beside it can be compared.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_closed_project_arrives_with_its_open_text() {
    let home = tempfile::tempdir().unwrap();
    let mut p = Plant::start_with("192.0.2.12", Some(home.path())).await;
    let folder = home.path().join("Pres");
    std::fs::create_dir(&folder).unwrap();
    let save = |text: &str, age: u64| {
        let path = folder.join("main.zzz");
        std::fs::write(&path, format!("\0\u{1}{text}")).unwrap();
        let file = std::fs::File::options().write(true).open(&path).unwrap();
        let old = std::time::SystemTime::now() - Duration::from_secs(age);
        file.set_modified(old).unwrap();
    };
    save("closed A := 1;", 3600);
    let bridge = &p.way["options"]["bridge"];
    let mut watch = json!({ "bridge_id": bridge, "path": folder, "pattern": "", "tool": "Oku" });
    let path = format!("/devices/{}/watches", p.device);
    let (status, _, e) = p.server.send("POST", &path, watch.clone()).await;
    assert_eq!(status, 422, "that program does not export: {e}");
    watch["tool"] = json!("Dışa aktar");
    let (status, _, w) = p.server.send("POST", &path, watch).await;
    assert_eq!(status, 200, "{w}");
    let versions = p.arrived(1).await;
    save("closed A := 2;", 1800);
    // A folder that was changed under its eyes has to rest for a minute first.
    p.restart();
    let newer = p.arrived(2).await;

    let id = |v: &Value| v[0]["id"].as_str().unwrap().to_owned();
    let detail = p.server.get(&format!("/versions/{}", id(&newer))).await;
    let paths: Vec<_> = detail["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["path"].as_str().unwrap())
        .collect();
    assert_eq!(paths, ["Pres/_open/main.scl", "Pres/main.zzz"]);
    let compared = format!("/versions/{}/compare/{}", id(&newer), id(&versions));
    let compared = p.server.get(&compared).await;
    let changes: Vec<_> = compared
        .as_array()
        .unwrap_or_else(|| panic!("{compared}"))
        .iter()
        .map(|f| (f["path"].as_str().unwrap(), &f["logic"]))
        .collect();
    let (yes, unknown) = (json!(true), json!(null));
    let wanted = [("Pres/_open/main.scl", &yes), ("Pres/main.zzz", &unknown)];
    assert_eq!(changes, wanted);
}

/// The project is stored without its text, and the page says so for as long as that is true.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_export_stays_known() {
    let home = tempfile::tempdir().unwrap();
    let p = Plant::start_with("192.0.2.26", Some(home.path())).await;
    let folder = home.path().join("Pres");
    std::fs::create_dir(&folder).unwrap();
    let path = folder.join("main.zzz");
    std::fs::write(&path, "\0\u{1}closed bozuk").unwrap();
    let file = std::fs::File::options().write(true).open(&path).unwrap();
    let old = std::time::SystemTime::now() - Duration::from_secs(3600);
    file.set_modified(old).unwrap();
    let watch = json!({ "bridge_id": p.way["options"]["bridge"], "path": folder, "pattern": "",
        "tool": "Dışa aktar" });
    let path = format!("/devices/{}/watches", p.device);
    let (status, _, w) = p.server.send("POST", &path, watch).await;
    assert_eq!(status, 200, "{w}");
    p.arrived(1).await;
    // Many rounds later.
    tokio::time::sleep(Duration::from_secs(2)).await;
    let watches = p.server.get("/watches").await;
    let (state, detail) = (&watches[0]["state"], &watches[0]["detail"]);
    assert_eq!(state, "ok", "{watches}");
    let detail = detail.as_str().unwrap();
    assert!(detail.contains("no licence for the export"), "{watches}");
    assert_eq!(p.versions().await.as_array().unwrap().len(), 1);
}

/// Software that writes its project anew each time brings no version a night.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn only_a_readable_change_counts_when_a_person_says_so() {
    let p = Plant::start("192.0.2.13").await;
    let url = format!("/devices/{}", p.device);
    let mut device = p.server.get(&url).await;
    device["program"] = p.way.clone();
    device["program"]["options"]["by_text"] = json!("on");
    device["program"]["options"]["extra"] = json!("saat");
    let (status, _, d) = p.server.send("PUT", &url, device).await;
    assert_eq!(status, 200, "{d}");
    std::fs::write(&p.file, "A := 1;").unwrap();
    assert_eq!(p.backup().await["result"]["number"], 1);
    assert_eq!(p.backup().await["result"], json!({ "unchanged": true }));
    std::fs::write(&p.file, "A := 2;").unwrap();
    assert_eq!(p.backup().await["result"]["number"], 2);
}

/// The disk of an industrial computer, taken by a program on that computer while it works.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_image_of_a_running_computer_is_kept() {
    let p = Plant::start("192.0.2.20").await;
    let s = &p.server;
    p.rename("Panel PC 1").await;

    let job = p.end(p.make_image("C diski").await).await;
    assert_eq!(job["state"], "done", "{job}");
    let images = p.images().await;
    let made = &images[0];
    let sha256 = otc_core::sha256_hex(image().as_bytes());
    for (key, value) in [
        ("id", job["id"].clone()),
        ("kind", json!("wim")),
        ("program", json!("C diski · MUH-PC")),
        ("card", json!("C.wim")),
        ("note", json!("Bakım")),
        ("size", json!(image().len())),
        ("sha256", json!(sha256)),
        ("content", Value::Null),
    ] {
        assert_eq!(made[key], value, "{key}: {made}");
    }
    // It comes back under the ending that its program knows.
    let id = made["id"].as_str().unwrap();
    let (status, head, _) = s
        .send("GET", &format!("/card-images/{id}/file"), Value::Null)
        .await;
    assert_eq!(status, 200);
    assert!(head.contains(".wim"), "{head}");
    assert!(head.contains(&format!("content-length: {}", image().len())));
    // It is no bare copy, so it never goes to a card.
    let order = json!({ "disk": 9, "device_name": "Panel PC 1", "safety": true });
    let (status, _, e) = s
        .send("POST", &format!("/card-images/{id}/write"), order)
        .await;
    assert_eq!((status, &e["code"]), (409, &json!("card_image_not_bare")));
    assert_eq!(p.image_files(), 2);

    // What goes wrong is told in the words of the program, and nothing is left of it.
    for (name, code, words) in [
        ("Panel PC bozuk", "image_program_failed", "BitLocker"),
        ("Panel PC iki", "image_program_failed", "2 files"),
        (
            "Panel PC metin",
            "image_program_failed",
            "invalid_card_image",
        ),
    ] {
        p.rename(name).await;
        let job = p.end(p.make_image("C diski").await).await;
        assert_eq!(
            (&job["state"], &job["result"]["code"]),
            (&json!("failed"), &json!(code)),
            "{job}"
        );
        let text = job["error_text"].as_str().unwrap();
        assert!(text.contains(words), "{text}");
    }
    assert_eq!(
        (p.images().await.as_array().unwrap().len(), p.image_files()),
        (1, 2)
    );

    // Only what the owner of that computer has set up for images is started.
    for name in ["Oku", "format C:"] {
        let (status, _, e) = p.make_image(name).await;
        assert_eq!((status, &e["code"]), (409, &json!("image_tool_gone")));
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_bridge_that_is_closed_ends_what_it_has_started() {
    let mut p = Plant::start("192.0.2.23").await;
    p.rename("Panel PC agir").await;
    let begun = p.make_image("C diski").await;
    let id = begun.2["id"].clone();
    p.wait_for(|jobs| {
        let is_at_work = |j: &Value| j["id"] == id && j["step"] == "creating a shadow copy";
        jobs.as_array().unwrap().iter().any(is_at_work)
    })
    .await;
    // The program would go on for a minute.
    p.close_bridge(Duration::from_secs(20)).await;
    let job = p.end(begun).await;
    assert_eq!(job["state"], "failed", "{job}");
    assert_eq!(p.image_files(), 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_load_goes_on_until_its_end_when_the_bridge_is_closed() {
    let mut p = Plant::start("192.0.2.24").await;
    let _ = std::fs::remove_file(p.file.with_extension("begun"));
    p.way["options"]["extra"] = json!("yavas");
    p.rename("Pres 1").await;
    p.password(PASSWORD).await;
    for program in ["A := 1;", "A := 2;"] {
        std::fs::write(&p.file, program).unwrap();
        p.backup().await;
    }
    let first = p.versions().await[1]["id"].as_str().unwrap().to_owned();
    let path = format!("/versions/{first}/restore");
    let input = json!({ "device_name": "Pres 1", "safety": true, "same_device": true });
    let (status, _, job) = p.server.send("POST", &path, input).await;
    assert_eq!(status, 200, "{job}");
    let begun = p.file.with_extension("begun");
    p.wait_for(|_| begun.exists()).await;
    assert_eq!(std::fs::read_to_string(&p.file).unwrap(), "A := 2;");
    p.close_bridge(Duration::from_secs(30)).await;
    assert_eq!(std::fs::read_to_string(&p.file).unwrap(), "A := 1;");
}

/// A program that refuses before it touches the device leaves no doubt behind.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_load_that_was_refused_beforehand_has_changed_nothing() {
    let mut p = Plant::start("192.0.2.25").await;
    p.way["options"]["extra"] = json!("calisiyor");
    p.rename("Pres 1").await;
    p.password(PASSWORD).await;
    for program in ["A := 1;", "A := 2;"] {
        std::fs::write(&p.file, program).unwrap();
        p.backup().await;
    }
    let first = p.versions().await[1]["id"].as_str().unwrap().to_owned();
    let path = format!("/versions/{first}/restore");
    let input = json!({ "device_name": "Pres 1", "safety": true, "same_device": true });
    let job = p.end(p.server.send("POST", &path, input).await).await;
    assert_eq!(
        (&job["result"]["end"], &job["error_kind"]),
        (&json!("unchanged"), &json!("precondition")),
        "{job}"
    );
    let text = job["error_text"].as_str().unwrap();
    assert!(text.contains("the controller is in Run"), "{text}");
    assert_eq!(std::fs::read_to_string(&p.file).unwrap(), "A := 2;");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_image_can_be_stopped_and_needs_its_computer() {
    let p = Plant::start("192.0.2.21").await;
    let s = &p.server;
    p.rename("Panel PC agir").await;
    let begun = p.make_image("C diski").await;
    let id = begun.2["id"].as_str().unwrap().to_owned();
    let is_at_work = |jobs: &Value| {
        let jobs = jobs.as_array().unwrap();
        let job = jobs.iter().find(|j| j["id"] == id.as_str()).unwrap();
        job["step"] == "creating a shadow copy"
    };
    for _ in 0..600 {
        if is_at_work(&s.get("/jobs").await) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let (status, _, e) = p.make_image("C diski").await;
    assert_eq!((status, &e["code"]), (409, &json!("image_busy")));
    let (status, ..) = s
        .send("POST", &format!("/jobs/{id}/stop"), Value::Null)
        .await;
    assert_eq!(status, 204);
    let job = p.end(begun).await;
    assert_eq!(job["result"]["code"], "card_stopped", "{job}");
    assert_eq!(p.image_files(), 0);
}
