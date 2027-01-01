//! Searching for devices through the interface of the server.

mod common;

use common::Server;
use otc_sim::{Sim, modbus::ModbusDevice};
use serde_json::{Value, json};

async fn lines(s: &Server, input: Value) -> Vec<Value> {
    let answer = s.send("POST", "/discovery", input).await;
    assert_eq!(answer.status, 200);
    // Between them are the sizes of the pieces in which the answer comes.
    let text = String::from_utf8(answer.bytes).unwrap();
    let lines = text.lines().filter(|l| l.starts_with('{'));
    lines.map(|l| serde_json::from_str(l).unwrap()).collect()
}

#[tokio::test]
async fn a_search_reports_each_device_and_what_is_known_already() {
    let mut s = Server::start().await;
    s.set_up(false).await;
    let meter = ModbusDevice::with_identification(&[(0, "Örnek"), (1, "PM-1"), (2, "V2.1")]);
    let meter = Sim::tcp(([127, 99, 0, 1], 0), meter).await.unwrap();
    let port = meter.addr.port();
    let input = json!({ "range": "127.99.0.1-3", "driver": "modbus", "port": port });
    let found = lines(&s, input).await;
    let kinds: Vec<_> = found.iter().map(|l| l["kind"].as_str().unwrap()).collect();
    assert_eq!(kinds.iter().filter(|k| **k == "progress").count(), 3);
    assert_eq!(kinds.last(), Some(&"finished"));
    let devices: Vec<_> = found.iter().filter(|l| l["kind"] == "device").collect();
    assert_eq!(devices.len(), 1);
    assert_eq!(devices[0]["address"], "127.99.0.1");
    assert_eq!(devices[0]["ways"][0]["driver"], "modbus");
    assert_eq!(devices[0]["ways"][0]["port"], port);
    assert_eq!(devices[0]["ways"][0]["identity"]["model"], "PM-1");
    assert_eq!(devices[0]["known"], json!([]));

    // Nothing is added by itself, and a person can see later who searched where.
    let get = async |path| s.send("GET", path, Value::Null).await.body;
    assert_eq!(get("/devices").await, json!([]));
    let entries = get("/audit").await;
    let entry = &entries.as_array().unwrap()[0];
    assert_eq!(
        (&entry["action"], &entry["target"]),
        (&json!("network.search"), &json!("127.99.0.1-3"))
    );
}

#[tokio::test]
async fn a_wrong_range_searches_nothing() {
    let mut s = Server::start().await;
    s.set_up(false).await;
    for (range, code) in [
        ("fabrika", "invalid_range"),
        ("10.0.0.0/8", "range_too_large"),
        ("8.8.8.0/24", "range_public"),
    ] {
        let answer = s
            .send("POST", "/discovery", json!({ "range": range }))
            .await;
        assert_eq!((answer.status, &answer.body["code"]), (422, &json!(code)));
    }
    let input = json!({ "range": "127.99.1.1", "driver": "telnet" });
    let answer = s.send("POST", "/discovery", input).await;
    assert_eq!(answer.body["code"], "invalid_driver");
}
