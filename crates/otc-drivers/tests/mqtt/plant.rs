//! A broker with boards behind it, and what the driver did to it.

use std::time::Duration;

use otc_core::{Condition, Contact, Credentials, Endpoint, HealthReport, IoReport};
use otc_sim::mqtt::*;

pub async fn broker(rules: Rules) -> MqttBroker {
    MqttBroker::start(([127, 0, 0, 1], 0), rules).await.unwrap()
}

pub async fn open_broker() -> MqttBroker {
    broker(Rules::default()).await
}

pub fn endpoint(broker: &MqttBroker, device: &str) -> Endpoint {
    let mut ep = Endpoint::new("127.0.0.1")
        .with_port(broker.addr.port())
        .with_option("device", device);
    ep.timeout = Duration::from_millis(800);
    ep
}

pub fn login(ep: &Endpoint, user: &str, password: &str) -> Endpoint {
    let mut ep = ep.clone();
    ep.credentials = Some(Credentials {
        username: user.into(),
        password: password.into(),
    });
    ep
}

/// A board on the network, waited for until the broker knows it.
pub async fn node(broker: &MqttBroker, name: &str, state: NodeState) -> VirtualNode {
    let node = VirtualNode::start(broker.addr, name, None, state, NodePace::default());
    known(broker, &format!("otc/v1/{name}/health")).await;
    node
}

pub async fn tasmota(broker: &MqttBroker, topic: &str, state: TasmotaState) -> VirtualTasmota {
    let board = VirtualTasmota::start(broker.addr, topic, FULL_TOPIC, None, state);
    known(broker, &format!("tele/{topic}/LWT")).await;
    board
}

pub async fn known(broker: &MqttBroker, topic: &str) {
    until(|| broker.retained(topic).is_some()).await;
}

pub async fn until(mut done: impl FnMut() -> bool) {
    for _ in 0..250 {
        if done() {
            return;
        }
        pause(20).await;
    }
    panic!("it did not happen within five seconds");
}

/// Asks until the answer is right: a busy computer delivers a message later than a quiet one.
pub async fn answer<T>(mut ask: impl AsyncFnMut() -> T, right: impl Fn(&T) -> bool) -> T {
    for _ in 0..100 {
        let got = ask().await;
        if right(&got) {
            return got;
        }
        pause(50).await;
    }
    panic!("the right answer did not come within five seconds");
}

pub async fn pause(ms: u64) {
    tokio::time::sleep(Duration::from_millis(ms)).await;
}

/// What the program under test did; the virtual boards have other names.
pub fn ours(broker: &MqttBroker) -> Vec<Seen> {
    let id = |c: &str| c.strip_prefix("otc").is_some_and(|rest| rest.len() == 16);
    let mut seen = broker.seen();
    seen.retain(|s| id(s.client()));
    seen
}

pub fn published(broker: &MqttBroker) -> Vec<(String, String)> {
    ours(broker)
        .into_iter()
        .filter_map(|s| match s {
            Seen::Publish { topic, payload, .. } => {
                Some((topic, String::from_utf8(payload).unwrap()))
            }
            _ => None,
        })
        .collect()
}

pub fn sign_ins(broker: &MqttBroker) -> usize {
    let connects = |s: &Seen| matches!(s, Seen::Connect { .. });
    ours(broker).into_iter().filter(connects).count()
}

pub fn codes(report: &HealthReport) -> Vec<&str> {
    report.diagnostics.iter().map(|d| d.code.as_str()).collect()
}

/// The way is broken and nothing is claimed about the device.
pub fn is_broker_trouble(report: &HealthReport, code: &str) {
    assert_eq!(report.condition, Condition::Unknown, "{report:?}");
    assert_eq!(report.contact, Contact::WayLost);
    assert_eq!(codes(report), [code]);
    assert!(report.metrics.is_empty());
    let text = &report.diagnostics[0].text;
    assert!(!text.tr.is_empty() && !text.en.is_empty());
}

pub fn value(report: &IoReport, address: &str) -> Option<f64> {
    let point = report.points.iter().find(|p| p.address == address);
    point
        .unwrap_or_else(|| panic!("{address} is missing"))
        .value
}
