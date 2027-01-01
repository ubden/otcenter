//! A server of its own for one test.

use std::net::SocketAddr;

use otc_core::bridge::Pairing;
use otc_server::{App, Config as ServerConfig, router};
use serde_json::{Value, json};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

pub struct Server {
    addr: SocketAddr,
    cookie: String,
    /// Not every test looks into it.
    #[allow(dead_code)]
    pub dir: tempfile::TempDir,
}

impl Server {
    pub async fn start() -> Self {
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
            dir,
        };
        let owner = json!({ "username": "admin", "name": "A", "password": "uzun-bir-parola", "plant": "P",
                            "areas": [], "storage": "", "demo": false });
        let (_, head, _) = s.send("POST", "/setup", owner).await;
        let cookie = head.split("otc_session=").nth(1).unwrap();
        s.cookie = cookie.split(';').next().unwrap().into();
        s
    }

    pub async fn send(&self, method: &str, path: &str, body: Value) -> (u16, String, Value) {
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

    pub async fn get(&self, path: &str) -> Value {
        self.send("GET", path, Value::Null).await.2
    }

    /// Opens the encrypted listener and returns its port.
    pub async fn open_network(&self) -> u16 {
        let port = TcpListener::bind("127.0.0.1:0")
            .await
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let how = json!({ "enabled": true, "port": port, "address": "127.0.0.1" });
        let (_, _, net) = self.send("PUT", "/network", how).await;
        assert_eq!(net["running"], true, "{net}");
        port
    }

    /// The id of a new bridge and the code for its computer.
    pub async fn new_bridge(&self) -> (String, Pairing) {
        let (_, _, new) = self
            .send("POST", "/bridges", json!({ "name": "MUH-PC" }))
            .await;
        let pairing = Pairing::decode(new["code"].as_str().unwrap()).unwrap();
        (new["bridge"]["id"].as_str().unwrap().into(), pairing)
    }
}
