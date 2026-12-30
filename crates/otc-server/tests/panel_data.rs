//! Recipes and logs of a panel over FTP: they come in by themselves, stay as long as they
//! should, and never pass for a backup.

mod common;

use std::sync::Arc;

use common::{Reply, Server, no_cards};
use otc_sim::ftp::{Drip, FtpDevice, FtpSim};
use otc_store::Db;
use serde_json::{Value, json};

const PASSWORD: &str = "Gizli parola 1";
const RECIPE: &str = "/RECIPE/Ekmek.csv";
const LOG: &str = "/ALARM/20261228.csv";

fn code(r: &Reply) -> (u16, &str) {
    (r.status, r.body["code"].as_str().unwrap_or_default())
}

fn list(v: &Value) -> &Vec<Value> {
    v.as_array().unwrap_or_else(|| panic!("no list: {v}"))
}

async fn panel() -> FtpSim {
    let device = FtpDevice::dop100();
    device.state().files.remove("/holiday.mp4");
    device.edit_file(RECIPE, "sıcaklık;180\r\nsüre;40\r\n".as_bytes());
    FtpSim::start(([127, 0, 0, 1], 0), device).await.unwrap()
}

fn way(sim: &FtpSim) -> Value {
    json!({
        "driver": "hmi-ftp", "port": sim.addr.port(), "options": { "panel": "dop100" }, "username": "otc-oku",
        "password": PASSWORD, "enabled": true, "every_hours": 24, "keep_days": 365,
        "recipe_words": ["recipe", "reçete"], "log_events": false,
    })
}

async fn device(s: &Server, name: &str) -> String {
    let areas = s.get("/areas").await.body;
    let input = json!({
        "area_id": areas[0]["id"], "name": name, "model_id": "delta.dop-107.dop-107eg",
        "driver": null, "host": "127.0.0.1", "port": null, "poll_seconds": 5,
    });
    let r = s.send("POST", "/devices", input).await;
    assert!(r.status < 300, "{}", r.body);
    r.body["id"].as_str().unwrap().into()
}

struct Plant {
    s: Server,
    sim: FtpSim,
    id: String,
    recovery_code: String,
}

impl Plant {
    async fn new() -> Self {
        let mut s = Server::start().await;
        let r = s.set_up(false).await;
        let recovery_code = r.body["recovery_code"].as_str().unwrap().into();
        let id = device(&s, "Fırın paneli").await;
        Self {
            s,
            sim: panel().await,
            id,
            recovery_code,
        }
    }

    fn path(&self, what: &str) -> String {
        format!("/devices/{}/data{what}", self.id)
    }

    async fn turn_on(&self) {
        let r = self.s.send("PUT", &self.path(""), way(&self.sim)).await;
        assert_eq!(r.status, 200, "{}", r.body);
    }

    async fn fetch(&self) -> Value {
        fetch(&self.s, &self.id).await
    }

    async fn look(&self) -> Value {
        self.s.get(&self.path("")).await.body
    }

    /// The file with this path, and everything that it held.
    async fn file(&self, path: &str) -> Value {
        file(&self.s, &self.id, path).await
    }

    async fn events(&self, kind: &str) -> Vec<Value> {
        let all = self.s.get("/events").await.body;
        let of_kind = list(&all["events"]).iter().filter(|e| e["kind"] == kind);
        of_kind.cloned().collect()
    }

    fn sql(&self, sql: &str) {
        let db = Db::open(&self.s.dir.path().join("otcenter.db")).unwrap();
        db.run_blocking(|c| Ok(c.execute_batch(sql)?)).unwrap();
    }
}

/// Fetches as a person does and waits for the end.
async fn fetch(s: &Server, id: &str) -> Value {
    let path = format!("/devices/{id}/data/fetch");
    // A round that begins by itself may be there already.
    let job = loop {
        let r = s.send("POST", &path, Value::Null).await;
        assert_eq!(r.status, 200, "{}", r.body);
        assert_eq!(r.body["kind"], "data");
        if r.body["actor"] != "" {
            break r.body["id"].clone();
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    };
    let is_it = |j: &&Value| j["id"] == job && !j["finished_at"].is_null();
    let jobs = s.wait("/jobs", |v| list(v).iter().any(|j| is_it(&j))).await;
    list(&jobs).iter().find(is_it).unwrap().clone()
}

async fn file(s: &Server, id: &str, path: &str) -> Value {
    let all = s.get(&format!("/devices/{id}/data/files?limit=200")).await;
    let found = list(&all.body["files"]).iter().find(|f| f["path"] == path);
    let Some(found) = found else {
        return Value::Null;
    };
    let id = found["id"].as_str().unwrap();
    s.get(&format!("/data-files/{id}")).await.body
}

fn gap(job: &Value, reason: &str) -> Value {
    let mut gaps = list(&job["result"]["gaps"]).iter();
    gaps.find(|g| g["reason"] == reason)
        .cloned()
        .unwrap_or_default()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn recipes_and_logs_come_in_and_are_no_backup() {
    let p = Plant::new().await;
    let before = p.look().await;
    assert_eq!(
        (&before["way"], &before["panel"]),
        (&Value::Null, &json!("dop100"))
    );
    let r = p.s.send("POST", &p.path("/fetch"), Value::Null).await;
    assert_eq!(code(&r), (409, "data_off"));

    // Tried before it is saved: nothing is fetched, and nothing is remembered.
    let mut input = way(&p.sim);
    input["options"]["panel"] = json!("");
    for method in [("POST", "/test"), ("PUT", "")] {
        let r = p.s.send(method.0, &p.path(method.1), input.clone()).await;
        assert_eq!(code(&r), (422, "data_settings"));
    }
    let r = p.s.send("POST", &p.path("/test"), way(&p.sim)).await;
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(
        (&r.body["recipes"], &r.body["logs"]),
        (&json!(1), &json!(2))
    );
    assert_eq!(r.body["first_recipes"], json!(["RECIPE/Ekmek.csv"]));
    assert_eq!(p.look().await["way"], Value::Null);
    let has_fetched = |sim: &FtpSim| {
        let state = sim.device.state();
        state.seen.iter().any(|l| l.starts_with("RETR"))
    };
    assert!(!has_fetched(&p.sim));

    p.turn_on().await;
    let job = p.fetch().await;
    assert_eq!(job["state"], "done", "{job}");
    let after = p.look().await;
    assert_eq!(
        (
            &after["totals"]["recipes"],
            &after["totals"]["logs"],
            &after["totals"]["contents"]
        ),
        (&json!(1), &json!(2), &json!(3))
    );
    assert!(after["way"]["done_at"].is_i64() && after["way"]["due_at"].is_i64());
    assert_eq!(after["way"]["has_password"], true);
    let recipe = p.file("RECIPE/Ekmek.csv").await;
    assert_eq!(recipe["file"]["kind"], "recipe");
    assert_eq!(p.file("ALARM/20261228.csv").await["file"]["kind"], "log");
    assert!(
        p.events("data.recipe_changed").await.is_empty(),
        "the first one is no change"
    );

    // The same again is nothing new, and an unchanged log is not even read.
    p.sim.device.state().seen.clear();
    let job = p.fetch().await;
    assert_eq!(job["result"]["files"], 1, "only the recipe is read: {job}");
    assert_eq!(p.look().await["totals"], after["totals"]);

    // Somebody changes a value at the panel.
    let changed = "sıcaklık;190\r\nsüre;40\r\n".as_bytes();
    p.sim.device.edit_file(RECIPE, changed);
    p.sim.device.edit_file(LOG, b"1,2\r\n3,4\r\n");
    let job = p.fetch().await;
    assert_eq!(
        (&job["result"]["recipes"], &job["result"]["logs"]),
        (&json!(1), &json!(1))
    );
    let events = p.events("data.recipe_changed").await;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["data"]["files"], json!(["RECIPE/Ekmek.csv"]));
    assert_eq!(events[0]["severity"], "warning");
    assert!(
        p.events("data.logs_fetched").await.is_empty(),
        "logs are quiet"
    );
    let recipe = p.file("RECIPE/Ekmek.csv").await;
    let contents = list(&recipe["contents"]);
    assert_eq!(contents.len(), 2);
    let (new, old) = (&contents[0]["id"], &contents[1]["id"]);
    let change = &events[0]["data"]["changes"][0];
    assert_eq!((&change["content"], &change["older"]), (new, old));
    assert_eq!(change["file"], recipe["file"]["id"]);
    let dates = json!([contents[0]["at"], contents[1]["at"]]);
    assert_eq!(recipe["file"]["dates"], dates, "the newest first");
    let r =
        p.s.get(&format!("/data-contents/{new}/text?older={old}"))
            .await;
    let rows = r.body["rows"].to_string();
    assert_eq!(r.body["type"], "lines", "{}", r.body);
    assert!(
        rows.contains("sıcaklık;180") && rows.contains("sıcaklık;190"),
        "{rows}"
    );
    let r = p.s.get(&format!("/data-contents/{new}/file")).await;
    assert_eq!((r.status, &*r.bytes), (200, changed), "byte for byte");
    let log = p.file("ALARM/20261228.csv").await;
    assert_eq!(list(&log["contents"]).len(), 1, "it only grew");
    let r =
        p.s.get(&format!(
            "/data-contents/{new}/text?older={}",
            log["contents"][0]["id"]
        ))
        .await;
    assert_eq!(code(&r), (422, "data_other_file"));
    let picture = p.file("HMI-000/screen.bmp").await;
    let r =
        p.s.get(&format!(
            "/data-contents/{}/text",
            picture["contents"][0]["id"]
        ))
        .await;
    assert_eq!(code(&r), (409, "data_not_text"));

    // A recipe that somebody deletes at the panel stays here.
    p.sim.device.state().files.remove(RECIPE);
    p.fetch().await;
    let events = p.events("data.recipe_changed").await;
    assert_eq!(events.len(), 2);
    let gone = p.file("RECIPE/Ekmek.csv").await;
    assert!(gone["file"]["gone_at"].is_i64());
    let change = &events[0]["data"]["changes"][0];
    assert_eq!(
        (&change["change"], &change["content"]),
        (&json!("removed"), new)
    );
    assert_eq!(list(&gone["contents"]).len(), 2);

    // None of this is a backup.
    let versions = p.s.get(&format!("/devices/{}/versions", p.id)).await.body;
    assert_eq!(versions, json!([]));
    let states = p.s.get("/backups").await.body;
    let state = list(&states)
        .iter()
        .find(|b| b["device_id"] == p.id.as_str());
    assert!(
        state.is_none_or(|b| b["verified_at"].is_null()),
        "{state:?}"
    );
    let events = p.s.get("/events").await.body.to_string();
    assert!(!events.contains("program.") && !events.contains("project."));

    let audit = p.s.get("/audit").await.body.to_string();
    for action in ["data.settings", "data.fetch", "data.download"] {
        assert!(audit.contains(action), "{action}");
    }
    for path in [
        p.path(""),
        "/audit".into(),
        "/events".into(),
        "/jobs".into(),
    ] {
        assert!(
            !p.s.get(&path).await.body.to_string().contains(PASSWORD),
            "{path}"
        );
    }
    let state = p.sim.device.state();
    assert_eq!((state.harm.len(), state.open), (0, 0), "{:?}", state.harm);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_refused_password_is_tried_once_and_stays_where_it_belongs() {
    let p = Plant::new().await;
    let mut wrong = way(&p.sim);
    wrong["password"] = json!("yanlış parola");
    p.s.send("PUT", &p.path(""), wrong.clone()).await;
    // The first try comes by itself.
    let state = p.s.wait(&p.path(""), |d| d["way"]["failures"] == 1).await;
    assert_eq!(state["way"]["error_code"], "device_auth", "{state}");
    assert_eq!(state["way"]["due_at"], Value::Null, "a person has to act");
    assert_eq!(p.sim.device.state().sign_ins, 1);
    tokio::time::sleep(std::time::Duration::from_secs(16)).await;
    assert_eq!(p.sim.device.state().sign_ins, 1);
    let job = p.fetch().await;
    assert_eq!(
        (&job["state"], &job["error_kind"]),
        (&json!("failed"), &json!("auth"))
    );
    assert_eq!(
        p.sim.device.state().sign_ins,
        2,
        "once for each person who asks"
    );
    assert_eq!(p.events("data.failed").await.len(), 1, "told once");

    p.turn_on().await;
    assert_eq!(p.fetch().await["state"], "done");
    assert_eq!(p.look().await["way"]["error_code"], Value::Null);

    // The stored password is good for its own port and nothing else.
    let other = panel().await;
    let mut input = way(&other);
    input["password"] = Value::Null;
    let r = p.s.send("POST", &p.path("/test"), input.clone()).await;
    assert!(r.status >= 400, "{}", r.body);
    assert_eq!(other.device.state().sign_ins, 0);
    let r = p.s.send("PUT", &p.path(""), input.clone()).await;
    assert_eq!(code(&r), (409, "password_elsewhere"));
    input["port"] = json!(p.sim.addr.port());
    let r = p.s.send("POST", &p.path("/test"), input.clone()).await;
    assert_eq!(r.status, 200, "{}", r.body);

    // Without its card the panel has nothing to show. That is no wrong password.
    p.sim.device.state().closed.insert("/".into());
    let r = p.s.send("POST", &p.path("/test"), input.clone()).await;
    assert_eq!(code(&r), (502, "data_not_ready"));
    let job = p.fetch().await;
    assert_eq!(job["error_kind"], "precondition", "{job}");
    let state = p.look().await;
    assert_eq!(state["way"]["error_code"], "data_not_ready");
    assert!(state["way"]["due_at"].is_i64(), "it is tried again later");
    assert_eq!(state["totals"]["recipes"], 1, "nothing counts as deleted");
    assert_eq!(
        p.file("RECIPE/Ekmek.csv").await["file"]["gone_at"],
        Value::Null
    );

    // Switched off, everything that was fetched stays.
    input["enabled"] = json!(false);
    p.s.send("PUT", &p.path(""), input).await;
    let r = p.s.send("POST", &p.path("/fetch"), Value::Null).await;
    assert_eq!(code(&r), (409, "data_off"));
    assert_eq!(p.look().await["totals"]["recipes"], 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn files_that_make_trouble_do_not_stop_the_others() {
    let p = Plant::new().await;
    {
        let mut state = p.sim.device.state();
        let mut large = state.files[LOG].clone();
        large.announced = Some(33 << 20);
        state.files.insert("/ALARM/large.csv".into(), large.clone());
        large.announced = None;
        state.files.insert("/ALARM/gone.csv".into(), large.clone());
        state.vanishing.insert("/ALARM/gone.csv".into());
        // A recipe that is being saved, and names that are not easy.
        state.files.insert("/RECIPE/busy.csv".into(), large.clone());
        state.growing.insert("/RECIPE/busy.csv".into());
        for (name, content) in [
            ("Şurup 1;2 'x'.csv", "a"),
            ("ekmek.csv", "b"),
            ("EKMEK.csv", "c"),
        ] {
            large.bytes = content.into();
            state.files.insert(format!("/RECIPE/{name}"), large.clone());
        }
    }
    p.turn_on().await;
    let job = p.fetch().await;
    assert_eq!(job["state"], "done", "{job}");
    // A round of its own may have been the first one; what stays out is the same in each.
    let gaps = p.look().await["way"]["gaps"].clone();
    let job = json!({ "result": { "gaps": gaps } });
    assert_eq!(gap(&job, "too_large")["files"], json!(["ALARM/large.csv"]));
    assert_eq!(gap(&job, "changing")["files"], json!(["RECIPE/busy.csv"]));
    assert_eq!(gap(&job, "refused"), Value::Null, "{job}");
    assert_eq!(p.file("ALARM/gone.csv").await, Value::Null);
    assert_eq!(
        p.file("RECIPE/busy.csv").await,
        Value::Null,
        "never half of one"
    );
    for (name, content) in [
        ("Şurup 1;2 'x'.csv", "a"),
        ("ekmek.csv", "b"),
        ("EKMEK.csv", "c"),
    ] {
        let file = p.file(&format!("RECIPE/{name}")).await;
        let id = &file["contents"][0]["id"];
        let r = p.s.get(&format!("/data-contents/{id}/file")).await;
        assert_eq!(r.bytes, content.as_bytes(), "{name}");
    }
    assert!(p.events("data.failed").await.is_empty());

    // More than one round holds: the rest comes with the next one, recipes always first.
    {
        let mut state = p.sim.device.state();
        state.growing.clear();
        let small = state.files[LOG].clone();
        for n in 0..510 {
            state.files.insert(format!("/LOGS/{n}.csv"), small.clone());
        }
    }
    let job = p.fetch().await;
    let later = gap(&job, "later")["count"].as_u64().unwrap();
    assert!((10..30).contains(&later), "{later}");
    assert_eq!(list(&p.file("RECIPE/busy.csv").await["contents"]).len(), 1);
    let job = p.fetch().await;
    assert_eq!(gap(&job, "later"), Value::Null, "{job}");
    assert_eq!(p.look().await["totals"]["logs"], 512);
}

/// The paths of an event with a sign for what happened, and the word for all of them.
fn told(event: &Value) -> (Vec<String>, &Value) {
    let changes = list(&event["data"]["changes"]).iter();
    let one = |c: &Value| {
        let sign = match c["change"].as_str().unwrap() {
            "added" => '+',
            "removed" => '-',
            _ => '~',
        };
        format!("{sign}{}", c["path"].as_str().unwrap())
    };
    (changes.map(one).collect(), &event["data"]["all"])
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn recipes_that_did_not_fit_into_a_round_are_not_new_later() {
    let p = Plant::new().await;
    for n in 0..410 {
        let path = format!("/RECIPE/{n:03}.csv");
        p.sim.device.edit_file(&path, b"1;2\r\n");
    }
    p.turn_on().await;
    let state =
        p.s.wait(&p.path(""), |d| d["way"]["done_at"].is_i64())
            .await;
    let later = json!({ "result": { "gaps": state["way"]["gaps"] } });
    assert_eq!(gap(&later, "later")["count"], 11, "{state}");
    assert_eq!(state["totals"]["recipes"], 400, "only what is here");
    // The next round begins with the rest. Together with it comes a real change.
    p.sim.device.edit_file("/RECIPE/new.csv", b"3");
    let job = p.fetch().await;
    assert_eq!(job["state"], "done", "{job}");
    let events = p.events("data.recipe_changed").await;
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(
        told(&events[0]),
        (vec!["+RECIPE/new.csv".into()], &json!("added"))
    );
    let mut rounds = 0;
    while p.look().await["totals"]["recipes"] != 412 {
        p.fetch().await;
        rounds += 1;
        assert!(rounds < 3);
    }
    assert_eq!(p.events("data.recipe_changed").await.len(), 1);
    // A deleted one is told as such, and two kinds of changes have no common word.
    p.sim.device.state().files.remove("/RECIPE/000.csv");
    p.fetch().await;
    let events = p.events("data.recipe_changed").await;
    assert_eq!(
        told(&events[0]),
        (vec!["-RECIPE/000.csv".into()], &json!("removed"))
    );
    p.sim.device.state().files.remove("/RECIPE/001.csv");
    p.sim.device.edit_file("/RECIPE/newer.csv", b"3");
    p.fetch().await;
    let events = p.events("data.recipe_changed").await;
    assert_eq!(told(&events[0]).1, &Value::Null, "{}", events[0]);
    assert_eq!(told(&events[0]).0.len(), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn other_words_or_another_folder_are_no_change_at_the_panel() {
    let p = Plant::new().await;
    p.turn_on().await;
    p.s.wait(&p.path(""), |d| d["way"]["done_at"].is_i64())
        .await;
    let set = async |change: &dyn Fn(&mut Value)| {
        let mut input = way(&p.sim);
        change(&mut input);
        let r = p.s.send("PUT", &p.path(""), input).await;
        assert_eq!(r.status, 200, "{}", r.body);
        p.fetch().await
    };
    // Logs become recipes, and a recipe becomes a log.
    let job = set(&|w| w["recipe_words"] = json!(["alarm"])).await;
    assert_eq!(job["state"], "done", "{job}");
    let kind = async |path: &str| p.file(path).await["file"]["kind"].clone();
    assert_eq!(kind("ALARM/20261228.csv").await, "recipe");
    assert_eq!(kind("RECIPE/Ekmek.csv").await, "log");
    assert!(p.events("data.recipe_changed").await.is_empty());

    // From then on every change counts again.
    p.sim.device.edit_file(LOG, b"1,2\r\n9,9\r\n");
    p.fetch().await;
    let events = p.events("data.recipe_changed").await;
    assert_eq!(told(&events[0]).0, ["~ALARM/20261228.csv"]);

    // Everything lies elsewhere now, as after a change of the folder or a new card.
    {
        let mut state = p.sim.device.state();
        let recipe = state.files.remove(RECIPE).unwrap();
        state.files.insert("/RECIPE2/Ekmek.csv".into(), recipe);
    }
    let before = p.look().await["totals"]["contents"].clone();
    let job = set(&|w| w["recipe_words"] = json!(["recipe"])).await;
    assert_eq!(job["state"], "done", "{job}");
    assert_eq!(p.events("data.recipe_changed").await.len(), 1);
    let after = p.look().await["totals"]["contents"].clone();
    assert!(after.as_u64() > before.as_u64(), "nothing is lost");
    assert_eq!(
        list(&p.file("ALARM/20261228.csv").await["contents"]).len(),
        2
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_recipe_that_drips_costs_seconds_and_not_the_others() {
    let p = Plant::new().await;
    let slow = "/RECIPE/Yavas.csv";
    {
        let mut state = p.sim.device.state();
        let drip = Drip::of(1, std::time::Duration::from_secs(1));
        state.dripping.insert(slow.into(), drip);
    }
    p.sim.device.edit_file(slow, &[b'7'; 2000]);
    p.turn_on().await;
    let began = std::time::Instant::now();
    let state =
        p.s.wait(&p.path(""), |d| {
            d["way"]["done_at"].is_i64() || d["way"]["failures"] == 1
        })
        .await;
    // Not the 2000 seconds of this file, and not the 5 minutes of a round either.
    assert!(began.elapsed().as_secs() < 60);
    assert_eq!(state["way"]["error_code"], Value::Null, "{state}");
    let job = json!({ "result": { "gaps": state["way"]["gaps"] } });
    assert_eq!(gap(&job, "slow")["files"], json!(["RECIPE/Yavas.csv"]));
    let totals = (&state["totals"]["recipes"], &state["totals"]["logs"]);
    assert_eq!(totals, (&json!(1), &json!(2)));
    let state = p.sim.device.state();
    assert_eq!((state.harm.len(), state.open), (0, 0), "{:?}", state.harm);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn old_logs_go_and_everything_else_stays() {
    let p = Plant::new().await;
    p.turn_on().await;
    p.fetch().await;
    p.sql("UPDATE data_content SET at = at - 400 * 86400000");
    p.sim.device.edit_file("/ALARM/20261229.csv", b"5,6\r\n");
    p.fetch().await;
    // It looks for old logs when it starts.
    let mut again = Server::start_in(p.s.dir.clone(), no_cards()).await;
    again.login("admin", "uzun-bir-parola").await;
    let path = p.path("");
    let state = again.wait(&path, |d| d["totals"]["contents"] == 2).await;
    assert_eq!(state["totals"]["recipes"], 1);
    let old = file(&again, &p.id, "ALARM/20261228.csv").await;
    assert_eq!(
        (&old["contents"], &old["file"]["latest"]),
        (&json!([]), &Value::Null)
    );
    let recipe = file(&again, &p.id, "RECIPE/Ekmek.csv").await;
    assert_eq!(list(&recipe["contents"]).len(), 1);
    // The panel still has it, but it was here long enough.
    fetch(&again, &p.id).await;
    assert_eq!(again.get(&path).await.body["totals"]["contents"], 2);
}

/// Starts a round and waits until it reads files.
async fn begin(p: &Plant) {
    let r = p.s.send("POST", &p.path("/fetch"), Value::Null).await;
    assert_eq!(r.status, 200, "{}", r.body);
    let has_begun = || {
        let state = p.sim.device.state();
        state.seen.iter().any(|l| l.starts_with("RETR"))
    };
    for _ in 0..200 {
        if has_begun() {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    panic!("no file was read");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_bad_place_on_the_card_costs_one_file_and_not_the_others() {
    let p = Plant::new().await;
    {
        let mut state = p.sim.device.state();
        let file = state.files[LOG].clone();
        for path in ["/ALARM/00.csv", "/RECIPE/00.csv"] {
            state.files.insert(path.into(), file.clone());
            state.damaged.insert(path.into());
        }
    }
    p.turn_on().await;
    // Each round learns about one of them, the recipe first.
    let state = p.s.wait(&p.path(""), |d| d["way"]["failures"] == 1).await;
    assert_eq!(state["way"]["error_code"], "device_io", "{state}");
    let text = state["way"]["error_text"].as_str().unwrap();
    assert!(text.ends_with("(RECIPE/00.csv)"), "{text}");
    let job = p.fetch().await;
    assert_eq!(job["state"], "failed", "{job}");
    assert_eq!(
        p.look().await["totals"]["recipes"],
        1,
        "the good one is here"
    );
    let job = p.fetch().await;
    assert_eq!(job["state"], "done", "{job}");
    let broken = json!(["ALARM/00.csv", "RECIPE/00.csv"]);
    assert_eq!(gap(&job, "broken")["files"], broken);
    let state = p.look().await;
    assert_eq!(state["totals"]["logs"], 2, "{state}");
    assert_eq!(state["way"]["error_code"], Value::Null);
    assert_eq!(state["way"]["gaps"], job["result"]["gaps"]);
    assert_eq!(p.events("data.failed").await.len(), 1);

    // A new card.
    p.sim.device.state().damaged.clear();
    let job = p.fetch().await;
    assert_eq!(gap(&job, "broken"), Value::Null, "{job}");
    let state = p.look().await;
    let totals = (&state["totals"]["recipes"], &state["totals"]["logs"]);
    assert_eq!(totals, (&json!(2), &json!(3)));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn hostile_names_and_contents_stay_plain_data() {
    let p = Plant::new().await;
    let harm = b"=cmd|' /C calc'!A0;<script>alert(1)</script>\r\n";
    let odd = ["CON.csv", "a';DROP TABLE event;--.csv", "%2e%2e%2fx.csv"];
    {
        let mut state = p.sim.device.state();
        for name in ["../../x.csv", "c:\\x.csv", "a:b.csv", "<img src=x>.csv"] {
            let line = format!("-rw-r--r-- 1 7 Dec 28 12:00 {name}");
            state.extra_lines.push(("/RECIPE".into(), line));
        }
    }
    for name in odd {
        p.sim.device.edit_file(&format!("/RECIPE/{name}"), harm);
    }
    p.turn_on().await;
    p.s.wait(&p.path(""), |d| d["way"]["done_at"].is_i64())
        .await;
    assert!(p.sim.device.state().harm.is_empty());
    let state = p.look().await;
    let job = json!({ "result": { "gaps": state["way"]["gaps"] } });
    assert_eq!(gap(&job, "unknown")["count"], 4, "{state}");
    assert_eq!(state["totals"]["recipes"], 4, "{state}");
    for name in odd {
        let file = p.file(&format!("RECIPE/{name}")).await;
        let path = format!("/data-contents/{}/file", file["contents"][0]["id"]);
        let head = p.s.get(&path).await.head.to_lowercase();
        // The browser saves it and never opens it as a page.
        assert!(
            head.contains("content-type: application/octet-stream"),
            "{head}"
        );
        assert!(head.contains("content-disposition: attachment;"), "{head}");
        assert!(head.contains("x-content-type-options: nosniff"), "{head}");
    }
    // On the disk everything is called by its checksum.
    let mut dirs = vec![p.s.dir.path().to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let name = entry.file_name().to_string_lossy().to_lowercase();
            assert!(!name.ends_with(".csv"), "{name}");
            if entry.file_type().unwrap().is_dir() {
                dirs.push(entry.path());
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_name_that_turns_the_text_is_kept_as_it_is_and_shown_with_a_mark() {
    let p = Plant::new().await;
    let name = "fiyat\u{202e}exe.csv";
    let path = format!("/RECIPE/{name}");
    p.sim.device.edit_file(&path, b"1");
    p.turn_on().await;
    p.s.wait(&p.path(""), |d| d["way"]["done_at"].is_i64())
        .await;
    // What is stored and what the API gives is the name of the panel; the pages mark it.
    let own = format!("RECIPE/{name}");
    let file = p.file(&own).await;
    assert_eq!(file["file"]["path"], own.as_str());
    p.sim.device.edit_file(&path, b"2");
    p.fetch().await;
    let events = p.events("data.recipe_changed").await;
    assert_eq!(events[0]["data"]["files"], json!([own]));

    let id = &file["contents"][0]["id"];
    let r = p.s.get(&format!("/data-contents/{id}/file")).await;
    let safe = "filename*=utf-8''fiyat_exe.csv";
    assert!(r.head.to_lowercase().contains(safe), "{}", r.head);
    // Nobody marks it on the page of the audit log, so it is written down with its mark.
    let audit = p.s.get("/audit").await.body.to_string();
    assert!(audit.contains("RECIPE/fiyat[U+202E]exe.csv"), "{audit}");
    assert!(!audit.contains('\u{202e}'));
    // The same for the words about a failure.
    p.sim.device.state().damaged.insert(path);
    let job = p.fetch().await;
    let text = job["error_text"].as_str().unwrap();
    assert!(text.ends_with("(RECIPE/fiyat[U+202E]exe.csv)"), "{text}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_panel_that_only_shows_names_has_given_nothing() {
    let p = Plant::new().await;
    {
        let mut state = p.sim.device.state();
        let all: Vec<_> = state.files.keys().cloned().collect();
        state.closed.extend(all);
    }
    p.turn_on().await;
    let job = p.fetch().await;
    assert_eq!(job["state"], "failed", "{job}");
    let state = p.look().await;
    assert_eq!(state["way"]["error_code"], "data_refused", "{state}");
    assert_eq!(state["way"]["done_at"], Value::Null);
    assert!(state["way"]["due_at"].is_i64(), "the right can be given");
    assert_eq!(p.events("data.failed").await.len(), 1);
    // With one of them it is a round with gaps.
    p.sim.device.state().closed.remove(LOG);
    assert_eq!(p.fetch().await["state"], "done");
    let job = p.fetch().await;
    assert_eq!(job["state"], "done", "the log is known: {job}");
    assert_eq!(gap(&job, "refused")["count"], 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn recipes_in_a_folder_that_stays_shut_are_not_called_deleted() {
    let p = Plant::new().await;
    p.turn_on().await;
    p.s.wait(&p.path(""), |d| d["way"]["done_at"].is_i64())
        .await;
    p.sim.device.state().closed.insert("/RECIPE".into());
    let job = p.fetch().await;
    assert_eq!(job["state"], "done", "{job}");
    let shut = gap(&job, "refused")["files"][0].to_string();
    assert!(shut.starts_with("\"RECIPE (550"), "{job}");
    let file = p.file("RECIPE/Ekmek.csv").await;
    assert_eq!(file["file"]["gone_at"], Value::Null, "{file}");
    assert!(p.events("data.recipe_changed").await.is_empty());

    // Open again, and this time it is really gone.
    {
        let mut state = p.sim.device.state();
        state.closed.clear();
        state.files.remove(RECIPE);
        state.folders.insert("/RECIPE".into());
    }
    p.fetch().await;
    let file = p.file("RECIPE/Ekmek.csv").await;
    assert!(file["file"]["gone_at"].is_i64(), "{file}");
    assert_eq!(p.events("data.recipe_changed").await.len(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_recipe_without_its_second_look_is_missed_aloud() {
    let p = Plant::new().await;
    p.sim.device.state().shutting.insert("/RECIPE".into());
    p.turn_on().await;
    let state =
        p.s.wait(&p.path(""), |d| d["way"]["done_at"].is_i64())
            .await;
    let job = json!({ "result": { "gaps": state["way"]["gaps"] } });
    assert_eq!(gap(&job, "refused")["files"], json!(["RECIPE/Ekmek.csv"]));
    assert_eq!(state["totals"]["recipes"], 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn what_somebody_changes_during_a_round_is_not_called_done() {
    let p = Plant::new().await;
    p.sim.device.state().delay = std::time::Duration::from_millis(700);
    p.turn_on().await;
    begin(&p).await;
    // Another address in the middle of it. The old one says nothing about the new one.
    let mut d = p.s.get(&format!("/devices/{}", p.id)).await.body;
    d["host"] = json!("127.0.0.9");
    let to = format!("/devices/{}", p.id);
    let r = p.s.send("PUT", &to, d.clone()).await;
    assert_eq!(r.status, 200, "{}", r.body);
    let state = p.s.wait(&p.path(""), |d| d["way"]["failures"] == 1).await;
    assert_eq!(state["way"]["error_code"], "device_unreachable", "{state}");
    assert_eq!(state["way"]["done_at"], Value::Null, "{state}");
    p.sim.device.state().delay = std::time::Duration::ZERO;
    d["host"] = json!("127.0.0.1");
    p.s.send("PUT", &to, d).await;
    p.s.wait(&p.path(""), |d| d["way"]["done_at"].is_i64())
        .await;

    // Another account in the middle of it.
    p.sim.device.state().delay = std::time::Duration::from_millis(700);
    p.sim.device.state().seen.clear();
    begin(&p).await;
    let mut input = way(&p.sim);
    input["username"] = json!("baska");
    p.s.send("PUT", &p.path(""), input).await;
    let state = p.s.wait(&p.path(""), |d| d["way"]["failures"] == 1).await;
    assert_eq!(state["way"]["error_code"], "device_auth", "{state}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_panel_that_was_entered_twice_has_one_visitor() {
    let p = Plant::new().await;
    let twin = device(&p.s, "Aynı panel").await;
    {
        let mut state = p.sim.device.state();
        state.places = 1;
        state.delay = std::time::Duration::from_millis(200);
    }
    p.turn_on().await;
    let path = format!("/devices/{twin}/data");
    assert_eq!(p.s.send("PUT", &path, way(&p.sim)).await.status, 200);
    let (one, two) = tokio::join!(p.fetch(), fetch(&p.s, &twin));
    let trial = p.s.send("POST", &p.path("/test"), way(&p.sim)).await;
    assert_eq!(
        (&one["state"], &two["state"]),
        (&json!("done"), &json!("done"))
    );
    assert_eq!(trial.status, 200);
    assert_eq!(p.sim.device.state().most_open, 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn bytes_leave_the_disk_only_when_nothing_holds_them() {
    let p = Plant::new().await;
    p.sim.device.edit_file("/ALARM/eski.csv", b"old log");
    p.sim
        .device
        .edit_file("/ALARM/program.csv", b"also in a program");
    p.turn_on().await;
    p.fetch().await;
    let sha = |file: &Value| file["contents"][0]["sha256"].as_str().unwrap().to_owned();
    let log = sha(&p.file("ALARM/eski.csv").await);
    let shared = sha(&p.file("ALARM/program.csv").await);
    let recipe = sha(&p.file("RECIPE/Ekmek.csv").await);
    let young = sha(&p.file("ALARM/20261228.csv").await);
    let path = format!("/devices/{}/versions", p.id);
    let program: &[(&str, &[u8])] = &[("p.csv", b"also in a program")];
    let r = p.s.upload(&path, program, "").await;
    assert_eq!(r.status, 200, "{}", r.body);

    // More than a year later, except for one of them.
    let objects = p.s.dir.path().join("backups/objects");
    let at = |sha: &str| objects.join(&sha[..2]).join(&sha[2..4]).join(sha);
    let all = [&log, &shared, &recipe, &young];
    assert!(all.iter().all(|s| at(s).is_file()), "{objects:?}");
    let long_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(400 * 86_400);
    for sha in all {
        let file = std::fs::File::options().write(true).open(at(sha)).unwrap();
        file.set_modified(long_ago).unwrap();
    }
    p.sql(&format!(
        "UPDATE data_content SET at = at - 400 * 86400000 WHERE sha256 <> '{young}'"
    ));
    let there = || all.map(|s| at(s).is_file());
    let look = async |contents: u32| {
        let mut s = Server::start_in(p.s.dir.clone(), no_cards()).await;
        s.login("admin", "uzun-bir-parola").await;
        s.wait(&p.path(""), |d| d["totals"]["contents"] == contents)
            .await;
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    };
    // The picture of the panel goes as well.
    look(2).await;
    assert_eq!(there(), [true; 4], "it could still be wanted for a day");
    p.sql("UPDATE data_trash SET at = at - 2 * 86400000");
    look(2).await;
    assert_eq!(there(), [false, true, true, true]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_device_that_is_deleted_during_a_round_leaves_nothing() {
    let p = Plant::new().await;
    p.sim.device.state().delay = std::time::Duration::from_millis(500);
    p.turn_on().await;
    begin(&p).await;
    let r =
        p.s.send("DELETE", &format!("/devices/{}", p.id), Value::Null)
            .await;
    assert_eq!(r.status, 204, "{}", r.body);
    for _ in 0..100 {
        if p.sim.device.state().open == 0 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    let db = Db::open(&p.s.dir.path().join("otcenter.db")).unwrap();
    for table in ["data_way", "data_file", "data_content", "job", "secret"] {
        let sql = format!("SELECT count(*) FROM {table}");
        let count = db.run_blocking(|c| Ok(c.query_row(&sql, [], |r| r.get::<_, i64>(0))?));
        assert_eq!(count.unwrap(), 0, "{table}");
    }
    assert!(p.events("data.failed").await.is_empty());
    assert_eq!(p.s.get("/devices").await.status, 200);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn they_travel_into_the_second_copy_and_back() {
    let mut p = Plant::new().await;
    p.turn_on().await;
    p.fetch().await;
    // A second panel with the same recipe.
    let twin = device(&p.s, "İkinci panel").await;
    let other = panel().await;
    let path = format!("/devices/{twin}/data");
    assert_eq!(p.s.send("PUT", &path, way(&other)).await.status, 200);
    fetch(&p.s, &twin).await;

    // Who only looks changes nothing.
    let viewer = json!({ "username": "izleyen", "name": "İ", "password": "baska-bir-parola", "role": "viewer" });
    p.s.send("POST", "/users", viewer).await;
    let admin = p.s.cookie.clone();
    p.s.login("izleyen", "baska-bir-parola").await;
    assert_eq!(p.s.get(&p.path("")).await.status, 200);
    let recipe = p.file("RECIPE/Ekmek.csv").await;
    let content = recipe["contents"][0]["id"].clone();
    assert_eq!(
        p.s.get(&format!("/data-contents/{content}/text"))
            .await
            .status,
        200
    );
    assert_eq!(
        p.s.get(&format!("/data-contents/{content}/file"))
            .await
            .status,
        403
    );
    for (method, what, body) in [
        ("PUT", "", way(&p.sim)),
        ("POST", "/test", way(&p.sim)),
        ("POST", "/fetch", Value::Null),
    ] {
        assert_eq!(
            p.s.send(method, &p.path(what), body).await.status,
            403,
            "{what}"
        );
    }
    p.s.cookie = admin;

    let disk = tempfile::tempdir().unwrap();
    let target = json!({ "name": "Disk", "kind": "folder", "path": disk.path(), "daily_at": 180, "enabled": true });
    assert_eq!(p.s.send("POST", "/copies", target).await.status, 200);
    p.s.wait("/copies", |v| v[0]["done_at"].is_i64()).await;

    // One panel goes with everything it had. The other one still needs the shared recipe.
    let r =
        p.s.send("DELETE", &format!("/devices/{}", p.id), Value::Null)
            .await;
    assert_eq!(r.status, 204);
    assert_eq!(p.s.get(&p.path("")).await.status, 404);
    let of_twin = file(&p.s, &twin, "RECIPE/Ekmek.csv").await;
    let url = format!("/data-contents/{}/file", of_twin["contents"][0]["id"]);
    let original = p.s.get(&url).await;
    assert_eq!(original.status, 200);

    let mut new = Server::start().await;
    let look = new
        .send("POST", "/restore/look", json!({ "path": disk.path() }))
        .await;
    let input = json!({
        "path": disk.path(), "installation": look.body[0]["installation"], "recovery_code": p.recovery_code,
    });
    let r = new.send("POST", "/restore", input).await;
    assert_eq!(r.status, 200, "{}", r.body);
    let state = new.wait("/restore", |s| s["phase"] != "running").await;
    assert_eq!(
        (&state["phase"], &state["missing"]),
        (&json!("done"), &json!(0)),
        "{state}"
    );
    new.login("admin", "uzun-bir-parola").await;
    // As it was when the copy was made, with both panels, and the password works.
    for id in [&p.id, &twin] {
        let found = file(&new, id, "RECIPE/Ekmek.csv").await;
        let url = format!("/data-contents/{}/file", found["contents"][0]["id"]);
        let r = new.get(&url).await;
        assert_eq!((r.status, &r.bytes), (200, &original.bytes));
        assert_eq!(fetch(&new, id).await["state"], "done");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_virtual_plant_shows_it() {
    let mut s = Server::start_in(Arc::new(tempfile::tempdir().unwrap()), no_cards()).await;
    s.set_up(true).await;
    let devices = s.get("/devices").await.body;
    let panel = list(&devices)
        .iter()
        .find(|d| d["host"] == "127.77.0.28")
        .unwrap();
    let id = panel["id"].as_str().unwrap();
    let path = format!("/devices/{id}/data");
    let state = s.wait(&path, |d| d["way"]["done_at"].is_i64()).await;
    assert_eq!(state["totals"]["recipes"], 2, "{state}");
    assert!(state["totals"]["logs"].as_u64() >= Some(2));
    let r = s
        .send("POST", "/demo/127.77.0.28", json!("edit_recipe"))
        .await;
    assert_eq!(r.status, 204, "{}", r.body);
    let is_change = |e: &Value| e["kind"] == "data.recipe_changed";
    let has_changed = |v: &Value| list(&v["events"]).iter().any(is_change);
    s.wait("/events", has_changed).await;
    let recipe = file(&s, id, "RECIPE/surup.csv").await;
    let (new, old) = (&recipe["contents"][0]["id"], &recipe["contents"][1]["id"]);
    let r = s
        .get(&format!("/data-contents/{new}/text?older={old}"))
        .await;
    assert!(
        r.body.to_string().contains("Limon;120;400;67"),
        "{}",
        r.body
    );
}
