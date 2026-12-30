//! The one-time address of a program file: who gets the file, and where the address is not.

use std::time::Duration;

use otc_sim::mqtt::{LoadTrouble, NodeState};
use tokio::time::sleep;

use crate::plant::*;

// The recommended provider needs a C tool chain to build; this one does not.
#[allow(deprecated)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_address_of_a_file_works_once_in_time_and_encrypted() {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let client = reqwest::Client::builder().tls_danger_accept_invalid_certs(true);
    let client = client.no_proxy().build().unwrap();
    let get = async |url: &str| {
        let answer = client.get(url).send().await.unwrap();
        let status = answer.status().as_u16();
        (status, answer.bytes().await.unwrap())
    };
    let mut pace = quick();
    pace.address = Duration::from_secs(3);
    let mut p = Plant::new(NodeState::filling(), pace).await;
    // It takes the job and fetches nothing, so that the address is left to the test.
    p.board.set(|s| s.loading = LoadTrouble::Stalls);
    async fn offered(p: &Plant) -> (String, String) {
        let job = p.begin().await;
        p.job(&job, |j| j["done"].as_u64() > Some(0)).await;
        (job, p.address())
    }

    let (job, url) = offered(&p).await;
    assert!(url.starts_with(&format!("https://127.0.0.1:{}/", p.port)));
    let early = p.say("restart", &job).await;
    assert_eq!(early.body["code"], "load_not_ready", "{}", early.body);
    let plain = url.replace("https", "http");
    let plain = plain.replace(&p.port.to_string(), &p.server.addr.port().to_string());
    assert_eq!(get(&plain).await.0, 404, "the open port hands out nothing");
    let (status, file) = get(&url).await;
    assert_eq!((status, &file[..]), (200, &program("esp32s3", NEW)[..]));
    assert_eq!(get(&url).await.0, 404, "twice");

    // Nobody can read the address anywhere, or the key that has signed it.
    let token = url.rsplit('/').next().unwrap();
    for path in ["/jobs", "/audit", "/events", "/network", "/load/trust"] {
        let text = p.server.get(path).await.body.to_string();
        assert!(!text.contains(token), "{path}");
        assert!(!text.contains("PRIVATE KEY"), "{path}");
    }
    let data = on_disk(p.server.dir.path());
    let holds = |text: &str| {
        let is_there = |f: &Vec<u8>| f.windows(text.len()).any(|w| w == text.as_bytes());
        data.iter().any(is_there)
    };
    assert!(holds(NAME) && !holds(token) && !holds("PRIVATE KEY"));
    p.say("stop", &job).await;
    p.ended(&job).await;
    p.replug().await;

    let (job, url) = offered(&p).await;
    p.say("stop", &job).await;
    p.ended(&job).await;
    assert_eq!(get(&url).await.0, 404, "the load is over");
    p.replug().await;

    let (job, url) = offered(&p).await;
    sleep(Duration::from_secs(3)).await;
    assert_eq!(get(&url).await.0, 404, "late");
    let ended = p.ended(&job).await;
    assert_eq!(ended["result"]["code"], "load_stalled", "{ended}");
    assert_eq!(p.topics(), ["cmd/load"; 3]);
}

/// Everything that lies in the data folder of the server.
fn on_disk(dir: &std::path::Path) -> Vec<Vec<u8>> {
    let entries = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path());
    let read = |path: std::path::PathBuf| match path.is_dir() {
        true => on_disk(&path),
        false => vec![std::fs::read(&path).unwrap()],
    };
    entries.flat_map(read).collect()
}
