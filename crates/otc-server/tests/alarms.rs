//! An alarm from its beginning to its end, with everything between the sensor and the page
//! breaking down in the middle.

mod common;

use std::{sync::Arc, time::Duration};

use common::{Server, no_cards};
use otc_core::sha256_hex;
use otc_sim::{
    mqtt::{MqttBroker, Rules, VirtualZigbee, ZigbeeState},
    tls::TlsFront,
};
use rcgen::{CertifiedKey, generate_simple_self_signed};
use serde_json::{Value, json};

const LEAK: &str = "zigbee.alarm.water_leak";
const SENSOR: &str = "kompresör su";

/// A server that can be broken off like a process: nothing of it runs on.
struct Process(Option<tokio::runtime::Runtime>, Server);

impl Process {
    fn start(dir: &Arc<tempfile::TempDir>, cookie: &str) -> Self {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        let dir = dir.clone();
        let started = runtime.spawn(Server::start_in(dir, no_cards()));
        let mut server = tokio::task::block_in_place(|| runtime.block_on(started)).unwrap();
        server.cookie = cookie.into();
        Self(Some(runtime), server)
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        self.0.take().unwrap().shutdown_background();
    }
}

impl Server {
    async fn kinds(&self) -> Vec<String> {
        let mut page = self.get("/events").await.body;
        let all = page["events"].as_array_mut().unwrap();
        all.retain(|e| {
            ["device.", "way."]
                .iter()
                .any(|k| e["kind"].as_str().unwrap().starts_with(k))
        });
        all.reverse();
        all.iter()
            .map(|e| e["kind"].as_str().unwrap().into())
            .collect()
    }

    /// Asks the device until its state fits.
    async fn ask(&self, id: &str, fits: impl Fn(&Value) -> bool) -> Value {
        let mut last = Value::Null;
        for _ in 0..150 {
            last = self
                .send("POST", &format!("/devices/{id}/check"), json!({}))
                .await
                .body;
            if fits(&last) {
                return last;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!("{last}");
    }
}

/// An installation that says often enough that it is alive.
fn plant() -> ZigbeeState {
    let mut state = ZigbeeState::plant().with_availability();
    state.health_every = Some(Duration::from_millis(200));
    state.member(SENSOR).retain = true;
    state
}

fn leaks(s: &Value) -> bool {
    s["told"]["warnings"]
        .as_array()
        .is_some_and(|w| w.iter().any(|w| w["code"] == LEAK))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_leak_lasts_until_the_sensor_says_that_it_is_over() {
    let dir: Arc<tempfile::TempDir> = tempfile::tempdir().unwrap().into();
    let mut p = Process::start(&dir, "");
    p.1.set_up(false).await;
    let cookie = p.1.cookie.clone();
    let broker = MqttBroker::start(([127, 0, 0, 1], 0), Rules::default())
        .await
        .unwrap();
    let at = broker.addr;
    let zigbee = VirtualZigbee::start(at, "zigbee2mqtt", None, plant());

    let area = p.1.get("/areas").await.body[0]["id"].clone();
    let device = json!({ "area_id": area, "model_id": "generic.zigbee.leak", "name": "Su", "driver": "zigbee-device",
                         "host": "127.0.0.1", "port": at.port(), "poll_seconds": 86_400,
                         "options": { "device": "0xa4c13800000000b1" } });
    let id = p.1.send("POST", "/devices", device).await.body["id"]
        .as_str()
        .unwrap()
        .to_string();
    p.1.ask(&id, |s| s["condition"] == "ok").await;
    zigbee.set(|z| z.hear(SENSOR, json!({ "water_leak": true })));
    let wet = p.1.ask(&id, leaks).await;
    assert_eq!(wet["condition"], "warning");
    let since = wet["told"]["warnings"][0]["since"].clone();
    assert_eq!(p.1.kinds().await, ["device.warning"]);

    // The server stops, and the broker with it.
    drop(p);
    drop(zigbee);
    drop(broker);
    let name = format!("127.0.0.1:{}", at.port());
    for _ in 0..2 {
        let p = Process::start(&dir, &cookie);
        let dark = p.1.ask(&id, |s| s["condition"] == "unknown").await;
        assert_eq!(dark["told"]["warnings"][0]["since"], since, "{dark}");
        assert_eq!(p.1.get("/ways").await.body, json!([name]));
        assert_eq!(p.1.kinds().await, ["device.warning", "way.lost"]);
    }

    // Everything comes back, and the water is still there.
    let _broker = MqttBroker::start(at, Rules::default()).await.unwrap();
    let mut state = plant();
    state.hear(SENSOR, json!({ "water_leak": true }));
    let zigbee = VirtualZigbee::start(at, "zigbee2mqtt", None, state);
    let p = Process::start(&dir, &cookie);
    let wet = p.1.ask(&id, |s| s["condition"] == "warning").await;
    assert_eq!(wet["told"]["warnings"][0]["since"], since, "{wet}");
    assert_eq!(p.1.get("/ways").await.body, json!([]));
    let so_far = ["device.warning", "way.lost", "way.back"];
    assert_eq!(p.1.kinds().await, so_far);

    // It dries while nobody looks.
    drop(p);
    zigbee.set(|z| z.hear(SENSOR, json!({ "water_leak": false })));
    let p = Process::start(&dir, &cookie);
    let dry = p.1.ask(&id, |s| !leaks(s)).await;
    assert_eq!(dry["condition"], "ok", "{dry}");
    assert_eq!(
        p.1.kinds().await,
        [&so_far[..], &["device.cleared"]].concat()
    );

    // Another sensor answers for this device now, which says nothing about the water here.
    zigbee.set(|z| z.hear(SENSOR, json!({ "water_leak": true })));
    p.1.ask(&id, leaks).await;
    let path = format!("/devices/{id}");
    let mut other = p.1.get(&path).await.body;
    other["options"]["device"] = "0x0017880100000c01".into();
    assert_eq!(p.1.send("PUT", &path, other.clone()).await.status, 200);
    p.1.ask(&id, |s| !leaks(s)).await;
    let kinds = p.1.kinds().await;
    let ends = kinds.iter().filter(|k| *k == "device.cleared").count();
    assert_eq!(ends, 1, "nobody saw it end: {kinds:?}");
    other["options"]["device"] = "0xa4c13800000000b1".into();
    assert_eq!(p.1.send("PUT", &path, other).await.status, 200);

    // Whoever is deleted in the middle of a check leaves nothing behind.
    let check = format!("{path}/check");
    let (_, gone) = tokio::join!(
        p.1.send("POST", &check, json!({})),
        p.1.send("DELETE", &path, Value::Null)
    );
    assert_eq!(gone.status, 204, "{}", gone.body);
    assert_eq!(p.1.get("/status").await.body, json!([]));
    assert_eq!(p.1.kinds().await, ["way.lost", "way.back"]);
}

/// Nobody can see that the account works again when nobody signs in with it any more.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_account_that_nobody_uses_any_more_raises_no_alarm() {
    let mut s = Server::start().await;
    s.set_up(false).await;
    let rules = Rules {
        accounts: vec![("otc".into(), "dogru".into())],
        ..Rules::default()
    };
    let broker = MqttBroker::start(([127, 0, 0, 1], 0), rules).await.unwrap();
    let port = broker.addr.port();
    let area = s.get("/areas").await.body[0]["id"].clone();
    let add = async |name: &str| {
        let device = json!({ "area_id": area, "model_id": "generic.zigbee.leak", "name": name,
                             "driver": "zigbee-device", "host": "127.0.0.1", "port": port,
                             "poll_seconds": 86_400, "username": "otc",
                             "options": { "device": "0xa4c13800000000b1" } });
        let added = s.send("POST", "/devices", device).await.body;
        let path = format!("/devices/{}", added["id"].as_str().unwrap());
        let password = json!({ "password": "yanlis" });
        let r = s.send("PUT", &format!("{path}/password"), password).await;
        assert_eq!(r.status, 200, "{}", r.body);
        s.send("POST", &format!("{path}/check"), json!({})).await;
        path
    };
    let name = json!([format!("MQTT otc (127.0.0.1:{port})")]);
    let first = add("Su").await;
    assert_eq!(s.get("/ways").await.body, name);
    let r = s
        .send(
            "PUT",
            &format!("{first}/password"),
            json!({ "password": null }),
        )
        .await;
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(s.get("/ways").await.body, json!([]));
    assert_eq!(s.kinds().await, ["way.lost", "way.unused"]);

    s.send("DELETE", &first, Value::Null).await;
    let second = add("Su 2").await;
    assert_eq!(s.get("/ways").await.body, name);
    s.send("DELETE", &second, Value::Null).await;
    assert_eq!(s.get("/ways").await.body, json!([]));
}

/// The first look tells what is wrong, and a restart does not tell it again.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_new_device_that_does_not_answer_is_told_once() {
    let dir: Arc<tempfile::TempDir> = tempfile::tempdir().unwrap().into();
    let mut p = Process::start(&dir, "");
    p.1.set_up(false).await;
    let cookie = p.1.cookie.clone();
    let area = p.1.get("/areas").await.body[0]["id"].clone();
    // Nobody listens here any more.
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = closed.local_addr().unwrap().port();
    drop(closed);
    let add = async |s: &Server, model: &str, driver: &str, options: Value| {
        let device = json!({ "area_id": area, "model_id": model, "name": model, "driver": driver,
                             "host": "127.0.0.1", "port": port, "poll_seconds": 86_400,
                             "options": options });
        let added = s.send("POST", "/devices", device).await.body;
        added["id"].as_str().unwrap().to_string()
    };
    let gone = add(&p.1, "generic.plc.compact", "tcp", json!({})).await;
    p.1.ask(&gone, |s| s["condition"] == "offline").await;
    assert_eq!(p.1.kinds().await, ["device.offline"]);
    drop(p);
    let p = Process::start(&dir, &cookie);
    p.1.ask(&gone, |s| s["condition"] == "offline").await;
    assert_eq!(p.1.kinds().await, ["device.offline"]);

    // Two sensors at a broker that is not there are one alarm, and not theirs.
    for sensor in ["0xa4c13800000000b1", "0xa4c13800000000b2"] {
        let options = json!({ "device": sensor });
        let id = add(&p.1, "generic.zigbee.leak", "zigbee-device", options).await;
        p.1.ask(&id, |s| s["condition"] == "unknown").await;
    }
    assert_eq!(p.1.kinds().await, ["device.offline", "way.lost"]);
}

/// One sensor comes without encryption to a broker that asks for it. When the broker really
/// fails, the others still have to hear of it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_wrong_encryption_switch_is_not_the_broker() {
    let mut s = Server::start().await;
    s.set_up(false).await;
    let broker = MqttBroker::start(([127, 0, 0, 1], 0), Rules::default());
    let broker = broker.await.unwrap();
    let _zigbee = VirtualZigbee::start(broker.addr, "zigbee2mqtt", None, plant());
    let CertifiedKey { cert, signing_key } =
        generate_simple_self_signed(["127.0.0.1".to_owned()]).unwrap();
    let (pem, key) = (cert.pem(), signing_key.serialize_pem());
    let front = TlsFront::start(([127, 0, 0, 1], 0).into(), broker.addr, &pem, &key);
    let front = front.await.unwrap();
    let port = front.addr.port();
    let area = s.get("/areas").await.body[0]["id"].clone();
    let sealed = json!({ "device": "0xa4c13800000000b1", "tls": "on",
                         "tls_sha256": sha256_hex(cert.der()) });
    let open = json!({ "device": "0xa4c13800000000b1" });
    let add = async |name: &str, options: &Value| {
        let device = json!({ "area_id": area, "model_id": "generic.zigbee.leak", "name": name,
                             "driver": "zigbee-device", "host": "127.0.0.1", "port": port,
                             "poll_seconds": 86_400, "options": options });
        let added = s.send("POST", "/devices", device).await.body;
        added["id"].as_str().unwrap().to_string()
    };
    let (right, wrong) = (add("Su", &sealed).await, add("Su 2", &open).await);
    s.ask(&right, |s| s["condition"] == "ok").await;
    s.ask(&wrong, |s| s["condition"] == "unknown").await;
    let ways = async || s.get("/ways").await.body;
    let (plain, broker) = (
        format!("127.0.0.1:{port}"),
        format!("127.0.0.1:{port} (TLS)"),
    );
    assert_eq!(ways().await, json!([plain]));
    assert_eq!(s.kinds().await, ["way.lost"]);

    drop(front);
    s.ask(&right, |s| s["condition"] == "unknown").await;
    assert_eq!(ways().await, json!([plain, broker]));
    let path = format!("/devices/{wrong}");
    let mut device = s.get(&path).await.body;
    device["options"] = sealed;
    assert_eq!(s.send("PUT", &path, device).await.status, 200);
    assert_eq!(ways().await, json!([broker]));
    assert_eq!(s.kinds().await, ["way.lost", "way.lost", "way.unused"]);
}

/// The page says that nothing waits, so nothing may be left out.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_old_alarm_that_waits_for_a_person_comes_with_the_first_page() {
    let dir: Arc<tempfile::TempDir> = tempfile::tempdir().unwrap().into();
    let config = otc_server::Config {
        dir: dir.path().into(),
        loads: otc_server::LoadPace::default(),
    };
    let app = otc_server::App::open_with(config, no_cards())
        .await
        .unwrap();
    let mut s = Server::serve(app.clone(), dir).await;
    s.set_up(false).await;
    let old = app.db.run(|c| {
        let add = |severity| otc_store::add_event(c, None, "way.lost", severity, json!({}));
        let old = add(otc_core::Severity::Fault)?.id;
        for _ in 0..30 {
            add(otc_core::Severity::Info)?;
        }
        Ok(old)
    });
    let old = old.await.unwrap();
    let ids = |list: &Value| -> Vec<i64> {
        let all = list.as_array().unwrap().iter();
        all.map(|e| e["id"].as_i64().unwrap()).collect()
    };
    let first = s.get("/events?limit=10").await.body;
    assert_eq!(
        (ids(&first["events"]).len(), ids(&first["waiting"])),
        (10, vec![old])
    );
    assert_eq!(first["cut"], false);
    // Paging goes on where the page ended, and comes to it once more.
    let mut all = ids(&first["events"]);
    loop {
        let page = format!("/events?limit=10&before={}", all.last().unwrap());
        let page = s.get(&page).await.body;
        assert_eq!(page["waiting"], json!([]));
        let more = ids(&page["events"]);
        if more.is_empty() {
            break;
        }
        all.extend(more);
    }
    assert!(all.is_sorted_by(|a, b| a > b) && all.contains(&old));

    // Every open window hears that it was seen, and nothing when it was seen before.
    let mut feed = app.live.subscribe();
    for told in [1, 0] {
        let seen = s.send("POST", "/events/ack", json!([old])).await;
        assert_eq!(seen.status, 204);
        let heard = std::iter::from_fn(|| feed.try_recv().ok());
        let heard = heard.filter(|m| serde_json::to_value(m).unwrap() == json!({ "type": "seen" }));
        assert_eq!(heard.count(), told);
    }
    assert_eq!(s.get("/events?limit=10").await.body["waiting"], json!([]));
}
