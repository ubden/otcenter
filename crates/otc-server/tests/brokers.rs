//! Finding boards at an MQTT broker and trying a connection, through the interface of the
//! server.

mod common;

use common::Server;
use std::time::Duration;

use otc_sim::mqtt::{
    MqttBroker, NodePace, NodeState, Rules, Seen, VirtualNode, VirtualZigbee, ZigbeeState,
};
use serde_json::{Value, json};

const BOARD: (&str, &str) = ("dolum-1", "parola-kart");
const OWN: (&str, &str) = ("otcenter", "parola-sunucu");

struct Plant {
    server: Server,
    broker: MqttBroker,
    /// Another broker that asks for the same account.
    stranger: MqttBroker,
    _board: VirtualNode,
}

impl Plant {
    async fn new() -> Self {
        let mut server = Server::start().await;
        server.set_up(false).await;
        let guarded = async || {
            let accounts = [BOARD, OWN].map(|(u, p)| (u.into(), p.into())).into();
            let rules = Rules {
                accounts,
                ..Rules::default()
            };
            MqttBroker::start(([127, 0, 0, 1], 0), rules).await.unwrap()
        };
        let (broker, stranger) = (guarded().await, guarded().await);
        let board = VirtualNode::start(
            broker.addr,
            BOARD.0,
            Some((BOARD.0.into(), BOARD.1.into())),
            NodeState::filling(),
            NodePace::default(),
        );
        Self {
            server,
            broker,
            stranger,
            _board: board,
        }
    }

    fn address(&self, port: u16, more: Value) -> Value {
        let mut a = json!({ "host": "127.0.0.1", "port": port, "options": {}, "username": OWN.0 });
        a.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        a
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_search_lists_the_boards_and_knows_the_ones_already_added() {
    let p = Plant::new().await;
    let (s, port) = (&p.server, p.broker.addr.port());
    let search = async |more| {
        s.send("POST", "/brokers/search", p.address(port, more))
            .await
    };

    let refused = search(json!({ "password": "yanlis" })).await;
    assert_eq!(refused.status, 502, "{}", refused.body);
    assert_eq!(refused.body["code"], "device_auth", "{}", refused.body);

    let found = search(json!({ "password": OWN.1 })).await;
    assert_eq!(found.status, 200, "{}", found.body);
    let boards = found.body["boards"].as_array().unwrap();
    assert_eq!(boards.len(), 1, "{}", found.body);
    assert_eq!(boards[0]["claim"]["driver"], "otc-node");
    assert_eq!(boards[0]["claim"]["options"]["device"], BOARD.0);
    assert_eq!(boards[0]["device_id"], Value::Null);

    let area = s.get("/areas").await.body[0]["id"].clone();
    let device = json!({ "area_id": area, "model_id": "espressif.esp32-s3.devkitc-1", "name": "Dolum",
                         "driver": "otc-node", "host": "127.0.0.1", "port": port, "poll_seconds": 3600,
                         "username": OWN.0, "options": { "device": BOARD.0 } });
    let added = s.send("POST", "/devices", device).await;
    assert_eq!(added.status, 200, "{}", added.body);
    let id = added.body["id"].as_str().unwrap();
    let path = format!("/devices/{id}/password");
    let kept = s.send("PUT", &path, json!({ "password": OWN.1 })).await;
    assert_eq!(kept.status, 200, "{}", kept.body);

    // The password stays in the vault and is taken from there.
    let again = search(json!({ "device_id": id })).await;
    assert_eq!(again.status, 200, "{}", again.body);
    assert_eq!(again.body["boards"][0]["device_id"], id);

    let test = async |port, more: Value| {
        let mut t = p.address(port, more);
        t["driver"] = "otc-node".into();
        t["options"] = json!({ "device": BOARD.0 });
        s.send("POST", "/devices/test", t).await
    };
    let tried = test(port, json!({ "device_id": id })).await;
    assert_eq!(tried.status, 200, "{}", tried.body);
    assert_eq!(tried.body["identity"]["model"], "esp32s3", "{}", tried.body);
    let other_account = test(port, json!({ "device_id": id, "username": BOARD.0 })).await;
    assert_ne!(other_account.body["health"]["contact"], "device");

    // The next board of this broker takes it over, a device with another account does not.
    let add = async |name: &str, user: &str| {
        let next = json!({ "area_id": area, "model_id": "espressif.esp32-s3.devkitc-1", "name": name,
                           "driver": "otc-node", "host": "127.0.0.1", "port": port, "poll_seconds": 3600,
                           "username": user, "options": { "device": name } });
        let next = s.send("POST", "/devices", next).await.body;
        let path = format!("/devices/{}/password", next["id"].as_str().unwrap());
        s.send("PUT", &path, json!({ "from": id })).await
    };
    let same = add("dolum-2", OWN.0).await;
    assert_eq!(same.body["has_password"], true, "{}", same.body);
    let other = add("dolum-3", BOARD.0).await;
    assert_eq!(other.body["code"], "password_elsewhere", "{}", other.body);

    // The other broker would accept the password, but it was not entered for that one.
    let stranger = p.stranger.addr.port();
    let elsewhere = test(stranger, json!({ "device_id": id })).await;
    assert_ne!(
        elsewhere.body["health"]["contact"], "device",
        "{}",
        elsewhere.body
    );
    let seen = p.stranger.seen();
    let let_in = |s: &Seen| matches!(s, Seen::Connect { accepted: true, .. });
    assert!(!seen.is_empty() && !seen.iter().any(let_in), "{seen:?}");

    // From here on the password is meant for an encrypted connection only.
    let mut sealed = added.body.clone();
    sealed["options"]["tls"] = "on".into();
    let path = format!("/devices/{id}");
    assert_eq!(s.send("PUT", &path, sealed).await.status, 200);
    let open = add("dolum-4", OWN.0).await;
    assert_eq!(open.body["code"], "password_elsewhere", "{}", open.body);
}

/// The same two rooms at one broker: only the base topic tells them apart.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn two_zigbee_installations_at_one_broker_are_kept_apart() {
    let mut s = Server::start().await;
    s.set_up(false).await;
    let broker = MqttBroker::start(([127, 0, 0, 1], 0), Rules::default()).await;
    let broker = broker.unwrap();
    let port = broker.addr.port();
    let hall = VirtualZigbee::start(broker.addr, "zigbee2mqtt", None, ZigbeeState::plant());
    let store = VirtualZigbee::start(broker.addr, "depo", None, ZigbeeState::plant());

    let area = s.get("/areas").await.body[0]["id"].clone();
    let add = async |name: &str, model: &str, driver: &str, options: Value| {
        let device = json!({ "area_id": area, "model_id": model, "name": name, "driver": driver,
                             "host": "127.0.0.1", "port": port, "poll_seconds": 86_400,
                             "options": options });
        let added = s.send("POST", "/devices", device).await;
        assert_eq!(added.status, 200, "{}", added.body);
        added.body["id"].as_str().unwrap().to_string()
    };
    let leak = "0xa4c13800000000b1";
    // Nobody typed the usual base topic, the search names it.
    let first = add(
        "Salon ağı",
        "zigbee2mqtt.bridge.runtime",
        "zigbee2mqtt",
        json!({ "backup": "on" }),
    )
    .await;
    let sensor = add(
        "Depo su",
        "generic.zigbee.leak",
        "zigbee-device",
        json!({ "base_topic": "depo", "device": leak }),
    )
    .await;

    let search = json!({ "host": "127.0.0.1", "port": port, "options": {} });
    let found = s.send("POST", "/brokers/search", search).await;
    assert_eq!(found.status, 200, "{}", found.body);
    let known = |driver: &str, base: &str, device: Option<&str>| {
        let boards = found.body["boards"].as_array().unwrap();
        let fits = |b: &&Value| {
            let c = &b["claim"];
            c["driver"] == driver
                && c["options"]["base_topic"] == base
                && c["options"]["device"].as_str() == device
        };
        let board = boards.iter().find(fits);
        board.unwrap_or_else(|| panic!("{}", found.body))["device_id"].clone()
    };
    assert_eq!(known("zigbee2mqtt", "zigbee2mqtt", None), first);
    assert_eq!(known("zigbee2mqtt", "depo", None), Value::Null);
    assert_eq!(known("zigbee-device", "depo", Some(leak)), sensor);
    assert_eq!(
        known("zigbee-device", "zigbee2mqtt", Some(leak)),
        Value::Null
    );

    // Settings that change in between are no reason to ask for the archive again.
    let asked = |z: &ZigbeeState| z.obeyed.len();
    hall.set(|z| z.backup_takes = Duration::from_millis(500));
    let path = format!("/devices/{first}/backup");
    assert_eq!(s.send("POST", &path, json!({})).await.status, 200);
    while hall.get(asked) == 0 {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    hall.set(|z| z.config["advanced"]["log_level"] = "debug".into());
    let mine = |b: &Value| b["device_id"] == first && !b["verified_at"].is_null();
    let done = |b: &Value| b.as_array().unwrap().iter().any(mine);
    s.wait("/backups", done).await;
    assert_eq!((hall.get(asked), store.get(asked)), (1, 0));

    // The broker runs on, so the alarm names what really stopped.
    drop(store);
    let check = format!("/devices/{sensor}/check");
    let told = async |kind: &str| {
        let events = s.get("/events").await.body;
        let of_kind = |e: &&Value| e["kind"] == kind;
        let mut events = events["events"].as_array().unwrap().iter();
        let event = events.find(of_kind).cloned();
        event.map(|e| e["data"]["way"].as_str().unwrap().to_string())
    };
    let mut lost = None;
    for _ in 0..50 {
        s.send("POST", &check, json!({})).await;
        lost = told("way.lost").await;
        if lost.is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let name = format!("depo (127.0.0.1:{port})");
    assert_eq!(lost.as_ref(), Some(&name));
    assert_eq!(s.get("/ways").await.body, json!([name]));

    // The only one behind it moves to the other installation. Nobody looks at the old one any
    // more, so nobody can say that it is back.
    let d = s.get(&format!("/devices/{sensor}")).await.body;
    let mut moved = d.clone();
    moved["options"]["base_topic"] = "zigbee2mqtt".into();
    let r = s.send("PUT", &format!("/devices/{sensor}"), moved).await;
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(told("way.unused").await, Some(name));
    assert_eq!(told("way.back").await, None);
    assert_eq!(s.get("/ways").await.body, json!([]));
    s.send("POST", &check, json!({})).await;
    assert_eq!(s.get("/ways").await.body, json!([]));
    drop(hall);
}

#[tokio::test]
async fn only_engineers_search() {
    let mut s = Server::start().await;
    s.set_up(false).await;
    let viewer = json!({ "username": "izleyen", "name": "İzleyen", "password": "baska-bir-parola", "role": "viewer" });
    assert_eq!(s.send("POST", "/users", viewer).await.status, 200);
    s.login("izleyen", "baska-bir-parola").await;
    let r = s
        .send(
            "POST",
            "/brokers/search",
            json!({ "host": "127.0.0.1", "port": 1 }),
        )
        .await;
    assert_eq!(r.status, 403, "{}", r.body);
}
