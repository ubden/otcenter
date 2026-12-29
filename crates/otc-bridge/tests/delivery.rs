//! The bridge and the server together, over the encrypted listener.

use std::{net::SocketAddr, path::Path, time::Duration};

use otc_bridge::{Bridge, Client, Config};
use otc_core::bridge::Pairing;
use otc_server::{App, Config as ServerConfig, router};
use serde_json::{Value, json};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

struct Server {
    addr: SocketAddr,
    cookie: String,
    _dir: tempfile::TempDir,
}

impl Server {
    async fn start() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let app = App::open(ServerConfig {
            dir: dir.path().into(),
            loads: Default::default(),
        })
        .await
        .unwrap();
        app.start().await;
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let service = router(app).into_make_service_with_connect_info::<SocketAddr>();
        tokio::spawn(async move { axum::serve(listener, service).await });
        let mut s = Self {
            addr,
            cookie: String::new(),
            _dir: dir,
        };
        let owner = json!({ "username": "admin", "name": "A", "password": "uzun-bir-parola", "plant": "P",
                            "areas": [], "storage": "", "demo": false });
        let (_, head, _) = s.send("POST", "/setup", owner).await;
        let cookie = head.split("otc_session=").nth(1).unwrap();
        s.cookie = cookie.split(';').next().unwrap().into();
        s
    }

    async fn send(&self, method: &str, path: &str, body: Value) -> (u16, String, Value) {
        let body = if body.is_null() {
            String::new()
        } else {
            body.to_string()
        };
        let request = format!(
            "{method} /api/v1{path} HTTP/1.0\r\nHost: {}\r\nX-OTC: 1\r\nCookie: otc_session={}\r\n\
             Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            self.addr,
            self.cookie,
            body.len()
        );
        let mut c = TcpStream::connect(self.addr).await.unwrap();
        c.set_zero_linger().unwrap();
        c.write_all(request.as_bytes()).await.unwrap();
        let mut out = String::new();
        c.read_to_string(&mut out).await.unwrap();
        let (head, body) = out.split_once("\r\n\r\n").unwrap();
        let status = head.split(' ').nth(1).unwrap().parse().unwrap();
        let body = serde_json::from_str(body).unwrap_or(Value::Null);
        (status, head.into(), body)
    }

    async fn get(&self, path: &str) -> Value {
        self.send("GET", path, Value::Null).await.2
    }
}

fn write_old(path: &Path, text: &str) {
    std::fs::write(path, text).unwrap();
    let file = std::fs::File::options().write(true).open(path).unwrap();
    let old = std::time::SystemTime::now() - Duration::from_secs(3600);
    file.set_modified(old).unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_project_folder_reaches_the_history() {
    let s = Server::start().await;
    let (status, _, _) = s
        .send("POST", "/bridges", json!({ "name": "MUH-PC" }))
        .await;
    assert_eq!(status, 409, "no bridge without an encrypted listener");

    let port = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let (_, _, net) = s
        .send(
            "PUT",
            "/network",
            json!({ "enabled": true, "port": port, "address": "127.0.0.1" }),
        )
        .await;
    assert_eq!(net["running"], true, "{net}");
    let (_, _, new) = s
        .send("POST", "/bridges", json!({ "name": "MUH-PC" }))
        .await;
    let pairing = Pairing::decode(new["code"].as_str().unwrap()).unwrap();
    assert_eq!(pairing.urls, [format!("https://127.0.0.1:{port}")]);

    let wrong = Pairing {
        fingerprint: "00".repeat(32),
        ..pairing.clone()
    };
    let e = Client::new(&wrong).unwrap().work().await.unwrap_err();
    assert!(e.to_string().contains("another certificate"), "{e}");
    let stranger = Pairing {
        key: "x".into(),
        ..pairing.clone()
    };
    let e = Client::new(&stranger).unwrap().work().await.unwrap_err();
    assert!(e.to_string().contains("pair it again"), "{e}");
    let plain = Pairing {
        urls: vec!["http://127.0.0.1:1".into()],
        ..pairing.clone()
    };
    assert!(Client::new(&plain).is_err());

    let area = s.get("/areas").await[0]["id"].clone();
    let device = json!({ "area_id": area, "model_id": "generic.plc.compact", "name": "Pres" });
    let (_, _, device) = s.send("POST", "/devices", device).await;
    let device = device["id"].as_str().unwrap().to_string();
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("Pres hattı");
    std::fs::create_dir(&folder).unwrap();
    write_old(&folder.join("main.scl"), "A := 1;");
    let watch = json!({ "bridge_id": new["bridge"]["id"], "path": folder, "pattern": "" });
    let (status, _, w) = s
        .send("POST", &format!("/devices/{device}/watches"), watch)
        .await;
    assert_eq!(status, 200, "{w}");

    let mut config = Config {
        server: pairing,
        allowed: vec![],
    };
    let mut bridge = Bridge::new(config.clone()).unwrap();
    assert_eq!(bridge.round().await.unwrap(), 0);
    let state = s.get("/watches").await;
    assert_eq!(
        (&state[0]["state"], &state[0]["detail"]),
        (&json!("error"), &json!("not_allowed"))
    );

    config.allow(home.path()).unwrap();
    let mut bridge = Bridge::new(config).unwrap();
    assert_eq!(bridge.round().await.unwrap(), 1);
    assert_eq!(bridge.round().await.unwrap(), 0);
    let versions = s.get(&format!("/devices/{device}/versions")).await;
    assert_eq!(
        (&versions[0]["number"], &versions[0]["reason"]),
        (&json!(1), &json!("folder"))
    );
    assert!(versions[0]["actor"].as_str().unwrap().contains('@'));
    let detail = s
        .get(&format!(
            "/versions/{}",
            versions[0]["id"].as_str().unwrap()
        ))
        .await;
    assert_eq!(detail["files"][0]["path"], "Pres hattı/main.scl");
    assert_eq!(s.get("/watches").await[0]["state"], "ok");
    assert_eq!(
        s.get("/bridges").await[0]["version"],
        env!("CARGO_PKG_VERSION")
    );

    let (_, _, net) = s
        .send("PUT", "/network", json!({ "enabled": false, "port": port }))
        .await;
    assert_eq!(net["running"], false);
    assert!(bridge.round().await.is_err());
}
