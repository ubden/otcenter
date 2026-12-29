//! The whole server over real HTTP, with the virtual plant as its devices.

use std::{net::SocketAddr, time::Duration};

use otc_server::{App, Config, router};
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

struct Reply {
    status: u16,
    head: String,
    body: Value,
}

impl Server {
    async fn start() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let app = App::open(Config {
            dir: dir.path().into(),
        })
        .await
        .unwrap();
        app.start().await;
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(
                listener,
                router(app).into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await
            .unwrap();
        });
        Self {
            addr,
            cookie: String::new(),
            _dir: dir,
        }
    }

    async fn raw(&self, request: String) -> Reply {
        let mut s = TcpStream::connect(self.addr).await.unwrap();
        s.write_all(request.as_bytes()).await.unwrap();
        let mut out = Vec::new();
        let complete = |out: &[u8]| {
            let text = String::from_utf8_lossy(out);
            let Some((head, _)) = text.split_once("\r\n\r\n") else {
                return false;
            };
            let length = head
                .to_lowercase()
                .split("content-length: ")
                .nth(1)
                .and_then(|l| l.lines().next()?.parse::<usize>().ok());
            length.is_some_and(|n| out.len() >= head.len() + 4 + n)
        };
        let _ = tokio::time::timeout(Duration::from_secs(20), async {
            while !complete(&out) && s.read_buf(&mut out).await.is_ok_and(|n| n > 0) {}
        })
        .await;
        let text = String::from_utf8_lossy(&out).into_owned();
        let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
        Reply {
            status: head
                .split(' ')
                .nth(1)
                .and_then(|s| s.parse().ok())
                .unwrap_or(0),
            head: head.to_lowercase(),
            body: serde_json::from_str(body).unwrap_or(Value::Null),
        }
    }

    async fn send(&self, method: &str, path: &str, body: Value) -> Reply {
        let body = if body.is_null() {
            String::new()
        } else {
            body.to_string()
        };
        self.raw(format!(
            "{method} /api/v1{path} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\nX-OTC: 1\r\nCookie: otc_session={}\r\n\
             Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            self.addr,
            self.cookie,
            body.len()
        ))
        .await
    }

    async fn get(&self, path: &str) -> Reply {
        self.send("GET", path, Value::Null).await
    }

    fn keep_cookie(&mut self, r: &Reply) {
        self.cookie = r
            .head
            .split("otc_session=")
            .nth(1)
            .and_then(|c| c.split(';').next())
            .unwrap_or_default()
            .into();
    }

    async fn set_up(&mut self, demo: bool) -> Reply {
        let r = self
            .send(
                "POST",
                "/setup",
                json!({ "username": "admin", "name": "Yönetici", "password": "uzun-bir-parola", "plant": "Fabrika",
                        "areas": ["Hat 1", " "], "storage": "", "demo": demo }),
            )
            .await;
        self.keep_cookie(&r);
        r
    }

    async fn login(&mut self, username: &str, password: &str) -> Reply {
        let r = self
            .send(
                "POST",
                "/auth/login",
                json!({ "username": username, "password": password }),
            )
            .await;
        self.keep_cookie(&r);
        r
    }

    /// Polls until `test` accepts the reply, for state that the monitor changes on its own.
    async fn wait(&self, path: &str, test: impl Fn(&Value) -> bool) -> Value {
        for _ in 0..80 {
            let r = self.get(path).await;
            if test(&r.body) {
                return r.body;
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
        panic!("{path} never reached the expected state");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn setup_happens_once_and_protects_everything_else() {
    let mut s = Server::start().await;
    assert_eq!(s.get("/state").await.body["setup_needed"], true);
    assert_eq!(s.get("/devices").await.status, 401);
    let short = s
        .send("POST", "/setup", json!({ "username": "admin", "name": "A", "password": "kisa", "plant": "F", "areas": [], "storage": "", "demo": false }))
        .await;
    assert_eq!(
        (short.status, short.body["code"].as_str()),
        (422, Some("invalid_password_too_short"))
    );

    let r = s.set_up(false).await;
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(r.body["recovery_code"].as_str().unwrap().len(), 47);
    assert!(r.head.contains("httponly; samesite=strict"));
    assert_eq!(s.get("/areas").await.body.as_array().unwrap().len(), 2);
    assert_eq!(s.set_up(false).await.status, 409);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn foreign_pages_cannot_act() {
    let mut s = Server::start().await;
    s.set_up(false).await;
    let request = |host: &str, extra: &str| {
        format!(
            "POST /api/v1/areas HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\nCookie: otc_session={}\r\n{extra}\
             Content-Type: application/json\r\nContent-Length: 28\r\n\r\n{{\"name\":\"x\",\"parent_id\":null}}",
            s.cookie
        )
    };
    let own = s.addr.to_string();
    assert_eq!(
        s.raw(request(&own, "")).await.status,
        403,
        "the custom header is required"
    );
    assert_eq!(
        s.raw(request("evil.example", "X-OTC: 1\r\n")).await.status,
        421,
        "rebound names are refused"
    );

    let ws = |origin: &str| {
        format!(
            "GET /api/v1/live HTTP/1.1\r\nHost: {own}\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nOrigin: {origin}\r\n\
             Sec-WebSocket-Version: 13\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nCookie: otc_session={}\r\n\r\n",
            s.cookie
        )
    };
    assert_eq!(s.raw(ws("http://evil.example")).await.status, 403);
    let good = tokio::time::timeout(Duration::from_secs(3), async {
        let mut c = TcpStream::connect(s.addr).await.unwrap();
        c.write_all(ws(&format!("http://{own}")).as_bytes())
            .await
            .unwrap();
        let mut b = [0u8; 12];
        c.read_exact(&mut b).await.unwrap();
        b
    });
    assert_eq!(&good.await.unwrap(), b"HTTP/1.1 101");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn roles_limit_what_a_user_can_do() {
    let mut s = Server::start().await;
    s.set_up(false).await;
    let area = s.get("/areas").await.body[0]["id"].clone();
    let device = json!({ "area_id": area, "model_id": "generic.plc.compact", "name": "P1", "host": "", "driver": null });
    let viewer = json!({ "username": "izleyen", "name": "İzleyen", "password": "baska-bir-parola", "role": "viewer" });
    assert_eq!(s.send("POST", "/users", viewer).await.status, 200);
    let id = s.send("POST", "/devices", device.clone()).await.body["id"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(
        s.send(
            "POST",
            "/devices",
            json!({ "area_id": area, "model_id": "yok", "name": "x" })
        )
        .await
        .status,
        422
    );

    assert_eq!(s.login("izleyen", "yanlis-parola-1").await.status, 401);
    assert_eq!(s.login("izleyen", "baska-bir-parola").await.status, 200);
    assert_eq!(s.get("/devices").await.body.as_array().unwrap().len(), 1);
    for (method, path, body) in [
        ("POST", "/devices", device),
        ("DELETE", &*format!("/devices/{id}"), Value::Null),
        ("POST", &*format!("/devices/{id}/check"), Value::Null),
        ("GET", "/audit", Value::Null),
        ("GET", "/users", Value::Null),
        ("POST", "/recovery-code", Value::Null),
        ("POST", "/demo", Value::Null),
    ] {
        assert_eq!(
            s.send(method, path, body).await.status,
            403,
            "{method} {path}"
        );
    }

    s.login("admin", "uzun-bir-parola").await;
    let users = s.get("/users").await.body;
    let me = users
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["username"] == "admin")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let demoted = s
        .send(
            "PATCH",
            &format!("/users/{me}"),
            json!({ "role": "viewer", "disabled": false }),
        )
        .await;
    assert_eq!(
        (demoted.status, demoted.body["code"].as_str()),
        (409, Some("last_admin"))
    );
    assert_eq!(s.get("/audit/verify").await.body["broken_at"], Value::Null);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_demo_plant_is_monitored_live() {
    let mut s = Server::start().await;
    assert_eq!(s.set_up(true).await.status, 200);
    let devices = s.get("/devices").await.body;
    let plc = devices
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["driver"] == "s7")
        .expect("an S7 device")
        .clone();
    let (id, host) = (
        plc["id"].as_str().unwrap().to_string(),
        plc["host"].as_str().unwrap().to_string(),
    );
    let condition = |id: String, want: &'static str| {
        move |v: &Value| {
            v.as_array().is_some_and(|l| {
                l.iter()
                    .any(|x| x["device_id"] == *id && x["condition"] == want)
            })
        }
    };

    let list = s.wait("/status", condition(id.clone(), "ok")).await;
    let seen = list
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["device_id"] == *id)
        .unwrap();
    assert_eq!(seen["mode"], "run");
    assert_eq!(seen["identity"]["order_code"], "6ES7 315-2EH14-0AB0");
    s.wait("/status", |v| {
        v.as_array()
            .is_some_and(|l| l.len() == devices.as_array().unwrap().len())
    })
    .await;

    s.send("POST", &format!("/demo/{host}"), json!("stop"))
        .await;
    s.wait("/status", condition(id.clone(), "warning")).await;
    s.send("POST", &format!("/demo/{host}"), json!("fault"))
        .await;
    let checked = s
        .send("POST", &format!("/devices/{id}/check"), Value::Null)
        .await;
    assert_eq!(checked.body["condition"], "fault");
    let events = s.get(&format!("/events?device={id}")).await.body;
    let kinds: Vec<_> = events
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["kind"].as_str().unwrap())
        .collect();
    assert!(
        kinds.contains(&"device.mode") && kinds.contains(&"device.fault"),
        "{kinds:?}"
    );

    let test =
        json!({ "driver": "s7", "host": host, "port": plc["port"], "options": { "slot": "2" } });
    let r = s.send("POST", "/devices/test", test).await;
    assert_eq!(r.body["identity"]["model"], "CPU 315-2 PN/DP", "{}", r.body);
    let closed = json!({ "driver": "modbus", "host": "127.77.0.99", "port": 9 });
    let r = s.send("POST", "/devices/test", closed).await;
    assert_eq!(r.status, 502);
    assert!(
        r.body["code"].as_str().unwrap().starts_with("device_"),
        "{}",
        r.body
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn plans_accept_pictures_only() {
    let mut s = Server::start().await;
    s.set_up(false).await;
    let area = s.get("/areas").await.body[0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let put = |body: &str| {
        format!(
            "PUT /api/v1/areas/{area}/plan?width=4000&height=2500 HTTP/1.1\r\nHost: {}\r\nConnection: close\r\nX-OTC: 1\r\n\
             Cookie: otc_session={}\r\nContent-Length: {}\r\n\r\n{body}",
            s.addr,
            s.cookie,
            body.len()
        )
    };
    assert_eq!(s.raw(put("<svg onload=alert(1)>")).await.status, 422);
    let r = s.raw(put("RIFF0000WEBPVP8 ")).await;
    assert_eq!(r.status, 200, "{}", r.body);
    // A scanned plan is larger than anything else the API accepts.
    let large = format!("RIFF0000WEBPVP8 {}", "x".repeat(3 * 1024 * 1024));
    assert_eq!(s.raw(put(&large)).await.status, 200);
    let hash = r.body["plan_image"].as_str().unwrap().to_string();
    let r = s.get(&format!("/plans/{hash}")).await;
    assert!(r.status == 200 && r.head.contains("content-type: image/webp"));
    assert_eq!(s.get("/plans/..%2F..%2Fmaster.key").await.status, 404);
}
