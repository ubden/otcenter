//! Finding boards at an MQTT broker and trying a connection, through the interface of the
//! server.

mod common;

use common::Server;
use otc_sim::mqtt::{MqttBroker, NodePace, NodeState, Rules, Seen, VirtualNode};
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
