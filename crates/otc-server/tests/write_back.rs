//! A stored program goes back into the device it came from, and only the right one.

mod common;

use common::Server;
use otc_sim::{
    Sim,
    ftp::{Accident, FtpDevice, FtpSim},
    node_red::{NodeRed, Run, Runtime, User},
    siemens_web::{Family, State, WebCpu},
    tls::TlsFront,
};
use serde_json::{Value, json};

/// The account of the monitoring may only read, as it should be.
const READER: (&str, &str) = ("izleme", "parola-akis");
const WRITER: (&str, &str) = ("devreye-alma", "parola-yazan");

async fn line() -> Sim<NodeRed> {
    let mut runtime = Runtime::filling_line(READER.0, READER.1);
    runtime.users.push(User {
        name: WRITER.0.into(),
        password: WRITER.1.into(),
        permissions: vec!["*".into()],
    });
    let any = ([127, 0, 0, 1], 0);
    Sim::tcp(any, NodeRed::new(runtime)).await.unwrap()
}

/// A server with one device.
struct Site {
    s: Server,
    device: String,
    name: &'static str,
}

struct Plant {
    site: Site,
    sim: Sim<NodeRed>,
}

impl std::ops::Deref for Plant {
    type Target = Site;

    fn deref(&self) -> &Site {
        &self.site
    }
}

impl Plant {
    async fn start() -> Self {
        let sim = line().await;
        let input = json!({
            "model_id": "openjs.node-red.runtime", "driver": "node-red", "port": sim.addr.port(),
        });
        let site = Site::start("Akışlar", input, READER).await;
        Self { site, sim }
    }

    fn limit(&self, value: &str) {
        let text = format!("return msg.payload > {value} ? msg : null;");
        self.sim
            .device
            .with(|r| r.edit("d100000000000003", "func", text));
    }

    fn func(&self) -> String {
        self.sim.device.with(|r| r.flows[2]["func"].to_string())
    }
}

impl Site {
    async fn start(name: &'static str, more: Value, account: (&str, &str)) -> Self {
        let mut s = Server::start().await;
        s.set_up(false).await;
        let areas = s.get("/areas").await.body;
        let mut input = json!({
            "area_id": areas[0]["id"], "name": name, "asset_tag": "", "note": "",
            "host": "127.0.0.1", "username": account.0, "options": {}, "poll_seconds": 3600,
        });
        let more = more.as_object().unwrap().clone();
        input.as_object_mut().unwrap().extend(more);
        let d = s.send("POST", "/devices", input).await;
        assert!(d.status < 300, "{}", d.body);
        let device = d.body["id"].as_str().unwrap().to_owned();
        let site = Self { s, device, name };
        let password = format!("/devices/{}/password", site.device);
        let input = json!({ "password": account.1 });
        site.s.send("PUT", &password, input).await;
        site.check().await;
        site
    }

    async fn check(&self) {
        let path = format!("/devices/{}/check", self.device);
        self.s.send("POST", &path, Value::Null).await;
    }

    async fn events(&self) -> Vec<Value> {
        let path = format!("/events?device={}", self.device);
        let events = self.s.get(&path).await.body;
        events["events"].as_array().unwrap().clone()
    }

    /// The change of its mode can have been told after it.
    async fn told(&self, kind: &str) {
        let events = self.events().await;
        assert!(events.iter().any(|e| e["kind"] == kind), "{events:?}");
    }

    async fn versions(&self) -> Vec<Value> {
        let path = format!("/devices/{}/versions", self.device);
        self.s.get(&path).await.body.as_array().unwrap().clone()
    }

    async fn job(&self, id: &Value) -> Value {
        let is_over = |jobs: &Value| {
            let mut all = jobs.as_array().into_iter().flatten();
            all.any(|j| &j["id"] == id && !j["finished_at"].is_null())
        };
        let jobs = self.s.wait("/jobs", is_over).await;
        let mut all = jobs.as_array().unwrap().iter();
        all.find(|j| &j["id"] == id).unwrap().clone()
    }

    async fn backup(&self) -> Value {
        let path = format!("/devices/{}/backup", self.device);
        let job = self.s.send("POST", &path, json!({ "note": "" })).await;
        assert!(job.status < 300, "{}", job.body);
        self.job(&job.body["id"]).await
    }

    async fn write(&self, version: &Value, more: Value) -> common::Reply {
        let mut input = json!({
            "device_name": self.name, "safety": true, "note": "Yeni sınır yanlış çıktı",
        });
        let more = more.as_object().unwrap().clone();
        input.as_object_mut().unwrap().extend(more);
        let path = format!("/versions/{}/restore", version.as_str().unwrap());
        self.s.send("POST", &path, input).await
    }
}

fn writer() -> Value {
    json!({ "username": WRITER.0, "password": WRITER.1 })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_older_program_goes_back_and_is_read_again() {
    let p = Plant::start().await;
    p.limit("6.5");
    p.backup().await;
    p.limit("9");
    p.backup().await;
    let old = p.versions().await[1]["id"].clone();
    let path = format!("/versions/{}/restore", old.as_str().unwrap());
    let look = p.s.get(&path).await.body;
    assert_eq!(look["way"], "protocol", "{look}");
    assert_eq!(look["doubts"], json!([]), "{look}");
    assert_eq!(look["ask_same_device"], false, "{look}");
    assert!(!look["warnings"].as_array().unwrap().is_empty(), "{look}");

    // Nothing begins before a person has said both things.
    let r = p.write(&old, json!({ "device_name": "Akış" })).await;
    assert_eq!(
        (r.status, &r.body["code"]),
        (422, &json!("restore_name_mismatch"))
    );
    let r = p.write(&old, json!({ "safety": false })).await;
    assert_eq!(
        (r.status, &r.body["code"]),
        (422, &json!("restore_safety_needed"))
    );

    // The stored account may only read. The device keeps its program, and that is told.
    let r = p.write(&old, json!({})).await;
    assert_eq!(r.status, 200, "{}", r.body);
    let job = p.job(&r.body["id"]).await;
    assert_eq!(job["state"], "failed", "{job}");
    assert_eq!(job["result"]["end"], "unchanged", "{job}");
    assert_eq!(job["error_kind"], "auth", "{job}");
    assert!(p.func().contains("> 9 "));

    // Somebody has changed the device since the last backup, and that must not be lost.
    p.limit("7");
    let r = p.write(&old, writer()).await;
    assert_eq!(r.status, 200, "{}", r.body);
    let job = p.job(&r.body["id"]).await;
    assert_eq!(job["state"], "done", "{job}");
    assert_eq!(job["result"]["end"], "done", "{job}");
    assert_eq!(job["result"]["check"], "same", "{job}");
    assert_eq!(job["result"]["before"], 3, "{job}");
    assert!(p.func().contains("> 6.5 "), "{}", p.func());

    let versions = p.versions().await;
    let told: Vec<_> = versions.iter().map(|v| &v["reason"]).collect();
    assert_eq!(told, ["restore", "before_restore", "manual", "manual"]);
    assert_eq!(versions[0]["note"], "Yeni sınır yanlış çıktı");
    let events = p.s.get(&format!("/events?device={}", p.device)).await.body;
    let kinds: Vec<_> = events["events"].as_array().unwrap().iter().collect();
    let has = |kind: &str| kinds.iter().any(|e| e["kind"] == kind);
    assert!(
        has("program.restored") && has("program.restore_failed"),
        "{events}"
    );

    // The second account was for this once.
    for path in ["/jobs", "/audit", "/devices"] {
        let all = p.s.get(path).await.body.to_string();
        assert!(!all.contains(WRITER.1), "{path}");
        assert!(!all.contains(WRITER.0), "{path}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_program_that_does_not_start_is_said_to_be_there_and_why() {
    let p = Plant::start().await;
    p.backup().await;
    let old = p.versions().await[0]["id"].clone();
    p.limit("9");
    p.sim.device.with(|r| {
        r.run = Run::Safe;
        r.never_starts = true;
    });
    let r = p.write(&old, writer()).await;
    assert_eq!(r.status, 200, "{}", r.body);
    let job = p.job(&r.body["id"]).await;
    // The right program is in the runtime, and that was read back. Only it does not run.
    assert_eq!(job["state"], "done", "{job}");
    let result = &job["result"];
    assert_eq!(
        (&result["end"], &result["check"]),
        (&json!("done"), &json!("same")),
        "{job}"
    );
    let after = result["after"]["en"].as_str().unwrap_or_default();
    assert!(after.contains("safe mode"), "{job}");
    p.told("program.restored").await;
}

/// A virtual S7-1500 behind its encryption.
struct Cpu {
    site: Site,
    sim: Sim<WebCpu>,
    _front: TlsFront,
}

impl std::ops::Deref for Cpu {
    type Target = Site;

    fn deref(&self) -> &Site {
        &self.site
    }
}

impl Cpu {
    async fn start(version: u8) -> Self {
        let all = ["read_diagnostics", "backup_plc", "restore_plc"];
        let state = State::new(Family::S71500, version)
            .with_user(READER.0, READER.1, &all[..2])
            .with_user(WRITER.0, WRITER.1, &all);
        let any = ([127, 0, 0, 1], 0);
        let sim = Sim::tcp(any, WebCpu::new(state)).await.unwrap();
        let own = rcgen::generate_simple_self_signed(vec!["127.0.0.1".into()]).unwrap();
        let (pem, key) = (own.cert.pem(), own.signing_key.serialize_pem());
        let front = TlsFront::start(any.into(), sim.addr, &pem, &key);
        let front = front.await.unwrap();
        let sha256 = otc_core::sha256_hex(own.cert.der());
        let input = json!({
            "model_id": "siemens.s7-1500.cpu-1516-3", "driver": "siemens-web",
            "port": front.addr.port(), "options": { "tls_sha256": sha256 },
        });
        let site = Site::start("Pres CPU", input, READER).await;
        Self {
            site,
            sim,
            _front: front,
        }
    }

    fn change(&self, f: impl FnOnce(&mut State)) {
        f(&mut self.sim.device.state());
    }

    fn block(&self) -> String {
        let state = self.sim.device.state();
        String::from_utf8_lossy(state.block("FB10").unwrap_or_default()).into_owned()
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_whole_cpu_goes_back_and_its_checksums_prove_it() {
    let p = Cpu::start(42).await;
    p.change(|s| s.mode = "stop".into());
    p.backup().await;
    p.change(State::edit_limit);
    let old = p.versions().await[0]["id"].clone();
    let look = format!("/versions/{}/restore", old.as_str().unwrap());
    let look = p.s.get(&look).await.body;
    assert_eq!(look["way"], "protocol", "{look}");
    assert_eq!(look["doubts"], json!([]), "{look}");

    // It runs: nothing begins.
    p.change(|s| s.mode = "run".into());
    let r = p.write(&old, writer()).await;
    let job = p.job(&r.body["id"]).await;
    assert_eq!(job["result"]["end"], "unchanged", "{job}");
    assert_eq!(p.block(), "limit := 1;");

    p.change(|s| s.mode = "stop".into());
    let r = p.write(&old, writer()).await;
    assert_eq!(r.status, 200, "{}", r.body);
    let job = p.job(&r.body["id"]).await;
    assert_eq!(job["result"]["end"], "done", "{job}");
    assert_eq!(job["result"]["check"], "same", "{job}");
    assert_eq!(job["result"]["before"], 2, "{job}");
    assert_eq!(p.block(), "FB10");
    let versions = p.versions().await;
    let told: Vec<_> = versions.iter().map(|v| &v["reason"]).collect();
    assert_eq!(told, ["restore", "before_restore", "manual"]);
    assert_eq!(versions[0]["content_hash"], versions[2]["content_hash"]);
    // One backup for the first version, one before the restore. None afterwards, because an
    // open one would keep the CPU out of RUN.
    assert_eq!(p.sim.device.count("Plc.CreateBackup"), 2);
    p.told("program.restored").await;
    let after = &job["result"]["after"]["en"];
    assert!(after.as_str().unwrap().contains("RUN"), "{job}");
    assert!(p.sim.device.state().strange.is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_schedule_reads_a_running_cpu_once_a_person_has_allowed_it() {
    let p = Cpu::start(42).await;
    let path = format!("/devices/{}", p.device);
    let mut input = p.s.get(&path).await.body;
    // Two rounds of the schedule: it leaves the CPU alone.
    tokio::time::sleep(std::time::Duration::from_secs(20)).await;
    assert_eq!(p.sim.device.count("Plc.CreateBackup"), 0);

    // Allowed, but the CPU stands: a backup would keep it there.
    p.change(|s| s.mode = "stop".into());
    p.check().await;
    input["options"]["backup_in_run"] = "on".into();
    let r = p.s.send("PUT", &path, input).await;
    assert_eq!(r.status, 200, "{}", r.body);
    tokio::time::sleep(std::time::Duration::from_secs(20)).await;
    assert_eq!(p.sim.device.count("Plc.CreateBackup"), 0);

    p.change(|s| s.mode = "run".into());
    p.check().await;
    let one = format!("/devices/{}/versions", p.device);
    let is_there = |v: &Value| v.as_array().is_some_and(|v| !v.is_empty());
    let versions = p.s.wait(&one, is_there).await;
    assert_eq!(versions[0]["reason"], "schedule", "{versions}");
    assert_eq!(p.sim.device.state().mode, "run");
    assert!(p.sim.device.state().strange.is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_old_cpu_without_checksums_is_not_called_proven() {
    let p = Cpu::start(41).await;
    p.change(|s| s.mode = "stop".into());
    p.backup().await;
    p.change(State::edit_limit);
    let old = p.versions().await[0]["id"].clone();
    let r = p.write(&old, writer()).await;
    let job = p.job(&r.body["id"]).await;
    assert_eq!(job["result"]["end"], "done", "{job}");
    assert_eq!(job["result"]["check"], "unclear", "{job}");
    assert_eq!(p.block(), "FB10");
    p.told("program.restored_open").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_cpu_that_an_earlier_restore_left_empty_gets_the_rest() {
    let p = Cpu::start(42).await;
    p.change(|s| s.mode = "stop".into());
    p.backup().await;
    let old = p.versions().await[0]["id"].clone();
    // The computer was switched off in between.
    p.change(|s| s.erase(WRITER.0));
    p.check().await;
    let status = p.s.get("/status").await.body;
    assert!(status.to_string().contains("restore_open"), "{status}");
    let r = p.write(&old, writer()).await;
    assert_eq!(r.status, 200, "{}", r.body);
    let job = p.job(&r.body["id"]).await;
    assert_eq!(job["result"]["end"], "done", "{job}");
    // There was nothing to save.
    assert_eq!(job["result"]["before"], Value::Null, "{job}");
    assert_eq!(p.block(), "FB10");
}

const APP: &str = "/usr/App/Application.app";

/// A virtual M241 whose application was changed after its backup.
async fn modicon() -> (Site, FtpSim, Value) {
    let own = rcgen::generate_simple_self_signed(vec!["127.0.0.1".into()]).unwrap();
    let (pem, key) = (own.cert.pem(), own.signing_key.serialize_pem());
    let device = FtpDevice::m241(&pem, &key).unwrap();
    let device = device.with_writer(WRITER.0, WRITER.1);
    {
        let mut state = device.state();
        state.user = READER.0.into();
        state.password = READER.1.into();
    }
    let sim = FtpSim::start(([127, 0, 0, 1], 0), device).await.unwrap();
    let input = json!({
        "model_id": "schneider.m241.tm241c24r", "driver": "schneider-ftp", "port": sim.addr.port(),
        "options": { "tls_sha256": otc_core::sha256_hex(own.cert.der()) },
    });
    let site = Site::start("Dolum PLC", input, READER).await;
    site.backup().await;
    let old = site.versions().await[0]["id"].clone();
    sim.device.edit_file(APP, &[7; 9000]);
    sim.device.edit_file("/usr/App/Application.crc", &[1, 2]);
    // A log goes on, whatever program there is.
    sim.device.edit_file("/usr/Syslog/PlcLog.txt", b"more");
    (site, sim, old)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_modicon_gets_its_application_back() {
    let (p, sim, old) = modicon().await;
    let look = format!("/versions/{}/restore", old.as_str().unwrap());
    let look = p.s.get(&look).await.body;
    assert_eq!(look["way"], "protocol", "{look}");
    assert_eq!(look["doubts"], json!([]), "{look}");
    // FTP does not tell the model.
    assert_eq!(look["ask_same_device"], true, "{look}");

    // The stored account may only read.
    let r = p.write(&old, json!({ "same_device": true })).await;
    let job = p.job(&r.body["id"]).await;
    assert_eq!(job["result"]["end"], "unchanged", "{job}");
    assert_eq!(sim.device.state().written, [""; 0]);

    let mut input = writer();
    input["same_device"] = true.into();
    let r = p.write(&old, input).await;
    assert_eq!(r.status, 200, "{}", r.body);
    let job = p.job(&r.body["id"]).await;
    assert_eq!(job["result"]["end"], "done", "{job}");
    assert_eq!(job["result"]["check"], "same", "{job}");
    let after = &job["result"]["after"]["en"];
    assert!(
        after.as_str().unwrap().contains("does not run yet"),
        "{job}"
    );
    assert_eq!(sim.device.state().files[APP].bytes.len(), 150_000);
    // What the reading account was refused before.
    assert_eq!(sim.device.state().harm, ["STOR Application.app"]);
    p.told("program.restored").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn half_an_application_is_told_as_unknown() {
    let (p, sim, old) = modicon().await;
    sim.device.state().accidents.push_back(Accident::Dead);
    let mut input = writer();
    input["same_device"] = true.into();
    let r = p.write(&old, input).await;
    let job = p.job(&r.body["id"]).await;
    assert_eq!(job["result"]["end"], "unknown", "{job}");
    assert!(job["error_text"].as_str().unwrap().contains("mixture"));
    p.told("program.restore_unknown").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_device_without_a_way_says_so() {
    let mut s = Server::start().await;
    s.set_up(false).await;
    let areas = s.get("/areas").await.body;
    let input = json!({
        "area_id": areas[0]["id"], "name": "Pres", "model_id": "delta.dvp-es2.dvp32es200r",
        "asset_tag": "", "note": "", "driver": null, "host": "", "port": null, "username": "",
        "options": {}, "poll_seconds": 30,
    });
    let d = s.send("POST", "/devices", input).await;
    assert!(d.status < 300, "{}", d.body);
    let path = format!("/devices/{}/versions", d.body["id"].as_str().unwrap());
    let r = s.upload(&path, &[("pres.dvp", b"\0\x01proje")], "").await;
    assert!(r.status < 300, "{}", r.body);
    let list = s.get(&path).await.body;
    let version = list[0]["id"].as_str().unwrap();
    let path = format!("/versions/{version}/restore");
    let look = s.get(&path).await.body;
    assert_eq!(look["way"], Value::Null, "{look}");
    assert_eq!(look["doubts"][0]["code"], "restore_no_way", "{look}");
    let input = json!({ "device_name": "Pres", "safety": true, "same_device": true });
    let r = s.send("POST", &path, input).await;
    assert_eq!((r.status, &r.body["code"]), (409, &json!("restore_no_way")));
}
