//! Live inputs and outputs of a virtual controller, through the interface of the server.

mod common;

use common::Server;
use otc_sim::{Behavior, Sim, s7::S7Cpu};
use serde_json::{Value, json};

struct Plant {
    server: Server,
    plc: Sim<S7Cpu>,
    area: Value,
}

impl Plant {
    async fn new() -> Self {
        let mut server = Server::start().await;
        server.set_up(false).await;
        let area = server.get("/areas").await.body[0]["id"].clone();
        let plc = Sim::tcp(([127, 0, 0, 1], 0), S7Cpu::cpu_315("HAT-3"))
            .await
            .unwrap();
        Self { server, plc, area }
    }

    fn device(&self, io: &str) -> Value {
        json!({ "area_id": self.area, "model_id": "siemens.s7-300.cpu-315-2-pn-dp", "name": "Dolum",
                "driver": "s7", "host": "127.0.0.1", "port": self.plc.addr.port(), "poll_seconds": 3600,
                "options": { "slot": "2", "io": io } })
    }
}

fn values(r: &Value) -> Vec<(&str, f64)> {
    r["report"]["points"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p["address"].as_str().unwrap(), p["value"].as_f64().unwrap()))
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn terminals_are_read_once_for_everybody() {
    let p = Plant::new().await;
    let s = &p.server;
    p.plc.device.state.lock().unwrap().inputs[0] = 0b0000_0101;
    let d = s.send("POST", "/devices", p.device("I0.0:4, Q0.0:2")).await;
    assert_eq!(d.status, 200, "{}", d.body);
    let path = format!("/devices/{}/io", d.body["id"].as_str().unwrap());

    let first = s.get(&path).await;
    assert_eq!(first.status, 200, "{}", first.body);
    assert_eq!(first.body["report"]["source"], "process_image");
    assert_eq!(
        values(&first.body),
        [
            ("I0.0", 1.0),
            ("I0.1", 0.0),
            ("I0.2", 1.0),
            ("I0.3", 0.0),
            ("Q0.0", 0.0),
            ("Q0.1", 0.0)
        ]
    );

    // Ten windows at the same moment do not become ten conversations with the controller.
    let before = p.plc.requests();
    let same = futures_util::future::join_all((0..10).map(|_| s.get(&path))).await;
    assert!(same.iter().all(|r| r.status == 200));
    assert!(
        p.plc.requests() - before <= 10,
        "{}",
        p.plc.requests() - before
    );

    p.plc.device.state.lock().unwrap().inputs[0] = 0b0000_0010;
    s.wait(&path, |v| values(v)[1] == ("I0.1", 1.0)).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_device_says_why_there_is_nothing_to_show() {
    let p = Plant::new().await;
    let s = &p.server;
    let bad = s.send("POST", "/devices", p.device("motor")).await;
    assert_eq!(
        (bad.status, bad.body["code"].as_str()),
        (422, Some("invalid_io"))
    );

    let d = s.send("POST", "/devices", p.device("")).await.body;
    let id = d["id"].as_str().unwrap();
    let path = format!("/devices/{id}/io");
    let r = s.get(&path).await;
    assert_eq!(
        (r.status, r.body["code"].as_str()),
        (409, Some("io_unknown"))
    );

    // The answer to a correction does not wait until the device was left alone long enough.
    let path_device = format!("/devices/{id}");
    let r = s.send("PUT", &path_device, p.device("I0.0:8")).await;
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(s.get(&path).await.status, 200);

    p.plc.set_behavior(Behavior::Refusing);
    let r = s.send("PUT", &path_device, p.device("I0.0:9")).await;
    assert_eq!(r.status, 200);
    let r = s.get(&path).await;
    assert_eq!(r.status, 502, "{}", r.body);
    assert_eq!(s.get("/devices/none/io").await.status, 404);
}

/// The library names the terminals of a DVP for its own driver, which counts in octal.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn factory_addresses_belong_to_the_driver_of_the_library() {
    let p = Plant::new().await;
    let s = &p.server;
    let read = async |driver: &str, io: &str| {
        let device = json!({ "area_id": p.area, "model_id": "delta.dvp-es2.dvp32es200r",
            "name": "Etiket", "driver": driver, "host": "127.0.0.1", "port": 9,
            "poll_seconds": 3600, "options": { "io": io } });
        let d = s.send("POST", "/devices", device).await;
        assert_eq!(d.status, 200, "{}", d.body);
        let r = s
            .get(&format!("/devices/{}/io", d.body["id"].as_str().unwrap()))
            .await;
        (r.status, r.body["code"].as_str().unwrap().to_string())
    };
    assert_eq!(read("modbus", "").await, (409, "io_unknown".into()));
    // What a person typed is wrong instead of missing.
    assert_eq!(read("modbus", "X0:4").await.1, "device_precondition");
    // Its own driver goes on to the device, where nobody answers.
    assert_eq!(read("delta-dvp", "").await.0, 502);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn looking_never_writes() {
    let p = Plant::new().await;
    let s = &p.server;
    let d = s
        .send("POST", "/devices", p.device("I0.0:8, Q0.0:8"))
        .await
        .body;
    let path = format!("/devices/{}/io", d["id"].as_str().unwrap());
    assert_eq!(s.get(&path).await.status, 200);
    // Function 5 of a job is "write variable".
    let seen = p.plc.device.seen.lock().unwrap().clone();
    assert!(!seen.is_empty() && !seen.contains(&(1, 5)), "{seen:?}");
}
