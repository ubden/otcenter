//! The whole server over real HTTP, with the virtual plant as its devices.

mod common;

use std::time::Duration;

use common::{Server, no_cards};
use serde_json::{Value, json};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};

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
        ("DELETE", "/users/x", Value::Null),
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
    let all = users.as_array().unwrap();
    assert!(all.iter().all(|u| u["last_login"].is_i64()), "{users}");
    let other = all.iter().find(|u| u["username"] == "izleyen").unwrap();
    let other = other["id"].as_str().unwrap();
    for (id, status, code) in [
        (me.as_str(), 409, "own_account"),
        ("yok", 404, "not_found"),
        (other, 204, ""),
    ] {
        let gone = s.send("DELETE", &format!("/users/{id}"), Value::Null).await;
        assert_eq!(
            (gone.status, gone.body["code"].as_str().unwrap_or_default()),
            (status, code),
            "{id}"
        );
    }
    assert_eq!(s.login("izleyen", "baska-bir-parola").await.status, 401);
    s.login("admin", "uzun-bir-parola").await;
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
    // Every machine is there before it is looked at for the first time.
    let events = s.get("/events?limit=500").await.body["events"].clone();
    let events = events.as_array().unwrap().iter();
    let mut offline = events.filter(|e| e["kind"] == "device.offline");
    assert_eq!(offline.next(), None);

    // The virtual machine runs, so its terminals change while somebody looks.
    let io = format!("/devices/{id}/io");
    let first = s.get(&io).await.body["report"]["points"].clone();
    assert_eq!(first.as_array().map(Vec::len), Some(32));
    s.wait(&io, |v| v["report"]["points"] != first).await;

    // So do those of the other brands, each read with its own protocol.
    for (host, points) in [
        ("127.77.0.14", 32),
        ("127.77.0.22", 32),
        ("127.77.0.25", 20),
        ("127.77.0.33", 30),
        ("127.77.0.34", 20),
    ] {
        let mut all = devices.as_array().unwrap().iter();
        let device = all.find(|d| d["host"] == host).unwrap();
        let io = format!("/devices/{}/io", device["id"].as_str().unwrap());
        let first = s.get(&io).await.body;
        let first = &first["report"]["points"];
        assert_eq!(first.as_array().map(Vec::len), Some(points), "{host}");
        s.wait(&io, |v| v["report"]["points"] != *first).await;
    }

    // Four sensors stand behind one wireless installation, and only one of them finds water.
    let behind = |name: &str| {
        let mut all = devices.as_array().unwrap().iter();
        let device = all.find(|d| d["name"] == name).unwrap();
        assert_eq!(device["host"], "127.77.0.45");
        device["id"].as_str().unwrap().to_owned()
    };
    let (store, leak) = (behind("Soğuk depo"), behind("Su sensörü"));
    let check = |id: &str| format!("/devices/{id}/check");
    let cold = s.send("POST", &check(&store), Value::Null).await.body;
    let mut metrics = cold["metrics"].as_array().unwrap().iter();
    let temperature = metrics.find(|m| m["id"] == "temperature").unwrap();
    assert!((3.0..6.0).contains(&temperature["value"].as_f64().unwrap()));
    s.send("POST", "/demo/127.77.0.45", json!("fault")).await;
    s.wait(&format!("/devices/{leak}/io"), |v| {
        let points = v["report"]["points"].as_array();
        points.is_some_and(|p| {
            p.iter()
                .any(|p| p["address"] == "water_leak" && p["value"] == 1.0)
        })
    })
    .await;
    s.wait("/status", condition(leak.clone(), "warning")).await;
    let cold = s.send("POST", &check(&store), Value::Null).await.body;
    assert_eq!(cold["condition"], "ok", "{cold}");
    s.send("POST", "/demo/127.77.0.45", json!("clear")).await;
    s.wait("/status", condition(leak, "ok")).await;

    // Its backup holds the keys of the network, so somebody has to allow it first.
    let net = behind("Zigbee ağı");
    let mut all = devices.as_array().unwrap().iter();
    let mut settings = all.find(|d| d["id"] == net.as_str()).unwrap().clone();
    let (path, backup) = (format!("/devices/{net}"), format!("/devices/{net}/backup"));
    settings["options"]["backup"] = json!("off");
    let saved = s.send("PUT", &path, settings.clone()).await;
    assert_eq!(saved.status, 200, "{}", saved.body);
    let refused = s.send("POST", &backup, json!({})).await;
    assert_eq!(refused.body["code"], "backup_held_back");
    settings["options"]["backup"] = json!("on");
    s.send("PUT", &path, settings).await;
    assert_eq!(s.send("POST", &backup, json!({})).await.status, 200);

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
    let kinds: Vec<_> = events["events"]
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

/// What the demo page offers for a machine is what OTCenter then sees.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_machines_of_the_demo_plant_obey() {
    let mut s = Server::start().await;
    s.set_up(true).await;
    let units = s.get("/demo").await.body;
    let devices = s.get("/devices").await.body;
    let mut driven = 0;
    for unit in units.as_array().unwrap() {
        let host = unit["host"].as_str().unwrap();
        let can = |action: &str| unit["actions"].as_array().unwrap().contains(&json!(action));
        let device = devices.as_array().unwrap().iter();
        let device = device.clone().find(|d| d["host"] == host).unwrap();
        let check = format!("/devices/{}/check", device["id"].as_str().unwrap());
        let after = async |action: &str| {
            let r = s
                .send("POST", &format!("/demo/{host}"), json!(action))
                .await;
            assert_eq!(r.status, 204, "{host} {action}: {}", r.body);
            let seen = s.send("POST", &check, Value::Null).await.body;
            (
                seen["condition"].as_str().unwrap_or_default().to_string(),
                seen["mode"].as_str().unwrap_or_default().to_string(),
            )
        };
        if !(can("stop") && can("fault")) {
            let r = s
                .send("POST", &format!("/demo/{host}"), json!("stop"))
                .await;
            assert_eq!(r.status, 422, "{host} takes what it does not offer");
            continue;
        }
        driven += 1;
        // A Logix with its key in REM runs, too, but its program can be changed meanwhile.
        let works = |(condition, mode): (String, String)| {
            assert_eq!(condition, "ok", "{host}");
            assert!(
                ["run", "monitor"].contains(&mode.as_str()),
                "{host}: {mode}"
            );
        };
        let stopped = after("stop").await;
        assert!(
            ["stop", "program"].contains(&stopped.1.as_str()),
            "{host}: {stopped:?}"
        );
        works(after("run").await);
        let failed = after("fault").await.0;
        assert!(
            ["fault", "warning"].contains(&failed.as_str()),
            "{host}: {failed}"
        );
        after("clear").await;
        works(after("run").await);
    }
    assert!(driven >= 9, "{driven} machines");
}

/// Each virtual device has an address of its own, and its program must come from there, too.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_program_of_the_demo_plant_can_be_read() {
    let mut s = Server::start().await;
    s.set_up(true).await;
    // This one gives its backup only in STOP.
    let r = s.send("POST", "/demo/127.77.0.23", json!("stop")).await;
    assert_eq!(r.status, 204, "{}", r.body);
    let mut read = vec![];
    for d in s.get("/devices").await.body.as_array().unwrap() {
        let path = format!("/devices/{}/backup", d["id"].as_str().unwrap());
        let name = d["name"].as_str().unwrap().to_string();
        let r = s.send("POST", &path, json!({})).await;
        match r.status {
            200 => read.push((d["id"].clone(), name)),
            _ => assert_eq!(r.body["code"], "program_not_read", "{name}"),
        }
    }
    let ended = |jobs: &Value| {
        let mut jobs = jobs.as_array().unwrap().iter();
        jobs.all(|j| !["queued", "running"].contains(&j["state"].as_str().unwrap()))
    };
    let jobs = s.wait("/jobs", ended).await;
    for (id, name) in &read {
        let mut jobs = jobs.as_array().unwrap().iter();
        let job = jobs.find(|j| j["device_id"] == *id).unwrap();
        assert_eq!(job["state"], "done", "{name}: {job}");
    }
    for name in ["Tartım PLC", "Koli PLC"] {
        assert!(read.iter().any(|(_, n)| n == name), "{name}: {read:?}");
    }
    assert!(read.len() >= 4, "{read:?}");
}

/// Every device must be heard on the port that is stored for it, and by its own plant only.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn several_plants_run_on_one_computer() {
    let (mut a, mut b) = (Server::start().await, Server::start().await);
    let mut ports = vec![];
    for s in [&mut a, &mut b] {
        assert_eq!(s.set_up(true).await.status, 200);
        ports.push(plant_ports(s).await);
    }
    // The same plant starts once more while its old ports are still taken.
    let mut again = Server::start_in(a.dir.clone(), no_cards()).await;
    again.cookie = a.cookie.clone();
    ports.push(plant_ports(&again).await);

    let all: Vec<_> = ports.concat();
    let different: std::collections::HashSet<_> = all.iter().collect();
    assert_eq!(different.len(), all.len(), "{all:?}");
}

/// Address and port of each virtual device, after all of them were started. A Zigbee device
/// has none of its own; it has to be asked where its installation speaks.
async fn plant_ports(s: &Server) -> Vec<(String, u64)> {
    let units = s.get("/demo").await.body.as_array().unwrap().len();
    let devices = s.get("/devices").await.body;
    let place = |d: &Value| (d["host"].clone(), d["port"].clone());
    let (wireless, devices): (Vec<&Value>, Vec<&Value>) = devices
        .as_array()
        .unwrap()
        .iter()
        .partition(|d| d["driver"] == "zigbee-device");
    assert_eq!(units, devices.len(), "a virtual device did not start");
    for w in &wireless {
        let mut behind = devices.iter().filter(|d| d["driver"] == "zigbee2mqtt");
        assert!(behind.any(|d| place(d) == place(w)), "{w}");
    }
    let mut out = vec![];
    for d in devices {
        let data = format!("/devices/{}/data", d["id"].as_str().unwrap());
        let data = s.get(&data).await.body["way"]["port"].as_u64();
        let port = match d["port"].as_u64().or(data) {
            Some(p) => p,
            None => {
                let screen = format!("/devices/{}/screen", d["id"].as_str().unwrap());
                s.get(&screen).await.body["settings"]["port"]
                    .as_u64()
                    .unwrap()
            }
        };
        let second = d["program"]["port"].as_u64();
        for port in [Some(port), second].into_iter().flatten() {
            out.push((d["host"].as_str().unwrap().into(), port));
        }
    }
    out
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
