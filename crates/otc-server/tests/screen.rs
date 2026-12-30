//! The screen of a virtual panel, from the browser's WebSocket to the buttons on it.

mod common;

use std::time::Duration;

use common::{Server, no_cards};
use futures_util::{SinkExt, StreamExt};
use otc_server::{App, Config, LoadPace};
use otc_sim::vnc::{JOG, PanelOptions, STOP, VncSim, middle};
use serde_json::{Value, json};
use tokio::{net::TcpStream, time::timeout};
use tokio_tungstenite::{
    WebSocketStream, client_async,
    tungstenite::{Message, client::IntoClientRequest},
};

const PASSWORD: &str = "panel-99";

struct Browser {
    ws: WebSocketStream<TcpStream>,
    data: Vec<u8>,
}

impl Server {
    async fn socket(&self, path: &str, origin: &str) -> Option<Browser> {
        let mut request = format!("ws://{}/api/v1{path}", self.addr)
            .into_client_request()
            .unwrap();
        let h = request.headers_mut();
        h.insert(
            "cookie",
            format!("otc_session={}", self.cookie).parse().unwrap(),
        );
        h.insert("origin", origin.parse().unwrap());
        let stream = TcpStream::connect(self.addr).await.unwrap();
        let (ws, _) = client_async(request, stream).await.ok()?;
        Some(Browser { ws, data: vec![] })
    }

    async fn screen(&self, device: &str, control: bool, reason: &str) -> Browser {
        let origin = format!("http://{}", self.addr);
        let path = format!("/devices/{device}/screen/live");
        let mut b = self.socket(&path, &origin).await.unwrap();
        let ask = json!({ "control": control, "reason": reason }).to_string();
        b.ws.send(Message::text(ask)).await.unwrap();
        b
    }

    /// A device whose screen is the given panel.
    async fn panel(&self, sim: &VncSim, password: &str, seats: u32) -> String {
        let area = self.get("/areas").await.body[0]["id"].clone();
        let d = self
            .send(
                "POST",
                "/devices",
                json!({ "area_id": area, "model_id": "siemens.unified-comfort.mtp1000", "name": "Panel",
                        "driver": "ping", "host": "127.0.0.1" }),
            )
            .await;
        assert_eq!(d.status, 200, "{}", d.body);
        let id = d.body["id"].as_str().unwrap().to_string();
        self.point(&id, sim.addr.port(), password, seats).await;
        id
    }

    async fn point(&self, id: &str, port: u16, password: &str, seats: u32) {
        let r = self
            .send(
                "PUT",
                &format!("/devices/{id}/screen"),
                json!({ "method": "vnc", "port": port, "seats": seats, "view_password": password }),
            )
            .await;
        assert_eq!(r.status, 204, "{}", r.body);
    }

    async fn finding(&self, id: &str) -> Value {
        let r = self
            .send("POST", &format!("/devices/{id}/screen/check"), json!({}))
            .await;
        assert_eq!(r.status, 200, "{}", r.body);
        r.body["finding"].clone()
    }
}

impl Browser {
    async fn next(&mut self) -> Message {
        loop {
            let m = timeout(Duration::from_secs(20), self.ws.next())
                .await
                .expect("the server went silent");
            match m {
                Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
                Some(Ok(m)) => return m,
                _ => return Message::Close(None),
            }
        }
    }

    async fn told(&mut self) -> Value {
        match self.next().await {
            Message::Text(t) => serde_json::from_str(&t).unwrap(),
            m => panic!("{m:?}"),
        }
    }

    /// Skips what is only progress and returns the answer.
    async fn answer(&mut self) -> Value {
        loop {
            let v = self.told().await;
            if v["type"] != "connecting" && v["type"] != "waiting" {
                return v;
            }
        }
    }

    async fn bytes(&mut self, n: usize) -> Vec<u8> {
        while self.data.len() < n {
            match self.next().await {
                Message::Binary(b) => self.data.extend(&b[..]),
                m => panic!("{m:?}"),
            }
        }
        self.data.drain(..n).collect()
    }

    async fn send(&mut self, data: &[u8]) {
        self.ws.send(Message::binary(data.to_vec())).await.unwrap();
    }

    /// The handshake of noVNC and one whole picture.
    async fn picture(&mut self) -> Vec<u8> {
        assert_eq!(self.bytes(12).await, b"RFB 003.008\n");
        self.send(b"RFB 003.008\n").await;
        assert_eq!(self.bytes(2).await, [1, 1]);
        self.send(&[1]).await;
        self.bytes(4).await;
        self.send(&[1]).await;
        let init = self.bytes(24).await;
        assert_eq!(init[..4], [3, 32, 1, 224], "800 x 480");
        let name = u32::from_be_bytes(init[20..24].try_into().unwrap());
        self.bytes(name as usize).await;
        self.send(&[3, 0, 0, 0, 0, 0, 3, 32, 1, 224]).await;
        self.bytes(16).await;
        self.bytes(800 * 480 * 4).await
    }

    async fn touch(&mut self, (x, y): (u16, u16), down: bool) {
        let mut m = vec![5, u8::from(down)];
        m.extend(x.to_be_bytes());
        m.extend(y.to_be_bytes());
        self.send(&m).await;
    }

    async fn close_code(&mut self) -> Option<u16> {
        loop {
            match self.next().await {
                Message::Close(f) => return f.map(|f| f.code.into()),
                _ => continue,
            }
        }
    }
}

async fn until(what: &str, check: impl Fn() -> bool) {
    for _ in 0..500 {
        if check() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("never happened: {what}");
}

async fn sim() -> VncSim {
    VncSim::start(([127, 0, 0, 1], 0), PanelOptions::new("Panel", PASSWORD))
        .await
        .unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nobody_takes_control_while_an_update_is_installed() {
    let sim = sim().await;
    let dir = std::sync::Arc::new(tempfile::tempdir().unwrap());
    let config = Config {
        dir: dir.path().into(),
        loads: LoadPace::default(),
    };
    let app = App::open_with(config, no_cards()).await.unwrap();
    let mut s = Server::serve(app.clone(), dir).await;
    s.set_up(false).await;
    let id = s.panel(&sim, PASSWORD, 2).await;
    let mut first = s.screen(&id, true, "Bakım").await;
    assert_eq!(first.answer().await["type"], "open");
    let mut waits = s.screen(&id, true, "Ben de").await;
    assert_eq!(waits.told().await["type"], "waiting");

    app.jobs.close();
    let denied = json!({ "type": "denied", "code": "update_installing" });
    // Whoever has waited gets the seat of the other, but not the screen.
    drop(first);
    assert_eq!(waits.answer().await, denied);
    assert_eq!(s.screen(&id, true, "Bakım").await.answer().await, denied);
    // Watching harms nobody.
    let mut viewer = s.screen(&id, false, "").await;
    assert_eq!(viewer.answer().await["type"], "open");

    app.jobs.open();
    let mut again = s.screen(&id, true, "Bakım").await;
    assert_eq!(again.answer().await["type"], "open");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn watching_controlling_and_playing_back() {
    let sim = sim().await;
    let mut s = Server::start().await;
    s.set_up(false).await;
    let id = s.panel(&sim, PASSWORD, 3).await;
    let path = format!("/devices/{id}/screen");

    // The password can be stored but never read back.
    let screen = s.get(&path).await;
    assert_eq!(screen.body["settings"]["has_view_password"], true);
    assert!(!String::from_utf8_lossy(&screen.bytes).contains(PASSWORD));

    // A viewer sees the picture; a touch does not reach the panel.
    let mut viewer = s.screen(&id, false, "").await;
    let open = viewer.answer().await;
    assert_eq!(
        (&open["type"], &open["recorded"]),
        (&json!("open"), &json!(false))
    );
    viewer.picture().await;
    viewer.touch(middle(STOP), true).await;
    viewer.touch(middle(STOP), false).await;

    // Control needs a reason.
    let mut denied = s.screen(&id, true, " ").await;
    assert_eq!(denied.answer().await["code"], "reason_needed");

    // With control the button works, and only one person may have it.
    let mut operator = s.screen(&id, true, "Bakım").await;
    let open = operator.answer().await;
    assert_eq!(open["recorded"], true);
    let live = operator.picture().await;
    assert!(
        sim.device.machine.lock().unwrap().running,
        "the viewer stopped the machine"
    );
    operator.touch(middle(STOP), true).await;
    operator.touch(middle(STOP), false).await;
    until("the machine stops", || {
        !sim.device.machine.lock().unwrap().running
    })
    .await;
    let mut second = s.screen(&id, true, "Ben de").await;
    let waiting = second.told().await;
    assert_eq!(waiting["type"], "waiting");
    assert_eq!(waiting["seats"].as_array().unwrap().len(), 3);

    // The jog button is let go when the session is ended from outside.
    operator.touch(middle(JOG), true).await;
    until("jogging", || sim.device.machine.lock().unwrap().jog).await;
    let seats = s.get(&path).await.body["seats"].clone();
    let seat = seats
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["control"] == true && x["active"] == true)
        .unwrap();
    let r = s
        .send(
            "DELETE",
            &format!("{path}/seats/{}", seat["id"].as_str().unwrap()),
            Value::Null,
        )
        .await;
    assert_eq!(r.status, 204, "{}", r.body);
    assert_eq!(operator.close_code().await, Some(4003));
    until("released", || !sim.device.machine.lock().unwrap().jog).await;
    // Now it is the turn of the one who waited.
    assert_eq!(second.answer().await["type"], "open");
    drop(second);

    let sessions = s
        .wait(&path, |v| {
            v["sessions"].as_array().is_some_and(|l| {
                l.iter()
                    .filter(|x| x["control"] == true && !x["ended_at"].is_null())
                    .count()
                    == 2
            })
        })
        .await["sessions"]
        .clone();
    let first = sessions
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["reason"] == "Bakım")
        .unwrap();
    assert_eq!(
        (&first["ending"], &first["user"]),
        (&json!("stopped"), &json!("admin"))
    );
    assert!(first["recording"].as_i64().unwrap() > 800 * 480 * 4);

    // The recording shows the same picture again.
    let origin = format!("http://{}", s.addr);
    let play = format!("/screens/{}/replay?speed=16", first["id"].as_str().unwrap());
    let mut replay = s.socket(&play, &origin).await.unwrap();
    assert!(
        replay.picture().await == live,
        "the recording shows something else"
    );
    assert_eq!(replay.close_code().await, Some(4001));

    let trail = s.get("/audit").await.body.to_string();
    for action in [
        "screen.settings",
        "screen.view",
        "screen.control",
        "screen.stop",
        "screen.end",
        "screen.replay",
    ] {
        assert!(
            trail.contains(action),
            "{action} is missing in the audit trail"
        );
    }
    assert!(!trail.contains(PASSWORD));

    // Another web site, or nobody at all, gets no picture.
    let live = format!("{path}/live");
    assert!(s.socket(&live, "http://evil.example").await.is_none());
    s.cookie.clear();
    assert!(s.socket(&live, &origin).await.is_none());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_check_tells_what_is_wrong() {
    let sim = sim().await;
    let mut s = Server::start().await;
    s.set_up(false).await;
    let id = s.panel(&sim, PASSWORD, 1).await;
    let port = sim.addr.port();

    assert_eq!(s.finding(&id).await, "ready");
    s.point(&id, port, "falsch", 1).await;
    assert_eq!(s.finding(&id).await, "wrong_password");
    s.point(&id, port, "", 1).await;
    assert_eq!(s.finding(&id).await, "password_needed");

    // The panel is on, its VNC server is off.
    sim.switch_off();
    let is_free = || std::net::TcpListener::bind(sim.addr).is_ok();
    until("the port is closed", is_free).await;
    assert_eq!(s.finding(&id).await, "off");
    // The same finding answers a user who wants to look.
    let mut b = s.screen(&id, false, "").await;
    let failed = b.answer().await;
    assert_eq!(
        (&failed["type"], &failed["check"]["finding"]),
        (&json!("failed"), &json!("off"))
    );

    // Nobody there at all: an address reserved for documentation.
    let r = s
        .send(
            "PUT",
            &format!("/devices/{id}/screen"),
            json!({ "method": "vnc", "host": "192.0.2.1", "port": 5900, "seats": 1 }),
        )
        .await;
    assert_eq!(r.status, 204);
    assert_eq!(s.finding(&id).await, "offline");

    // Going back to the library forgets the own settings and their passwords.
    let r = s
        .send("DELETE", &format!("/devices/{id}/screen"), Value::Null)
        .await;
    assert_eq!(r.status, 204);
    let screen = s.get(&format!("/devices/{id}/screen")).await.body;
    assert_eq!(
        (&screen["own"], &screen["settings"]["port"]),
        (&json!(false), &json!(5900))
    );
    assert_eq!(screen["settings"]["seats"], 3);

    for bad in [
        json!({ "method": "vnc", "port": 0, "seats": 1 }),
        json!({ "method": "vnc", "port": 5900, "seats": 0 }),
        json!({ "method": "web", "url": "javascript:alert(1)", "seats": 1 }),
        json!({ "method": "vnc", "host": "a b", "seats": 1 }),
    ] {
        let r = s
            .send("PUT", &format!("/devices/{id}/screen"), bad.clone())
            .await;
        assert_eq!(r.status, 422, "{bad}");
    }
}
