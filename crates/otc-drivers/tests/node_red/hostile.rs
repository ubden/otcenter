//! Broken connections, wrong devices and answers made to do harm.

use std::time::{Duration, Instant};

use otc_core::{Driver, DriverError, Endpoint, Progress};
use otc_drivers::node_red::{NodeRedDriver, QUESTIONS};
use otc_sim::{Behavior, Sim, node_red::*};
use tokio::{io::AsyncWriteExt, net::TcpListener};

use super::plant::*;
use crate::common::endpoint;

/// The errors of all functions. None of them may show the password.
async fn run_all(ep: &Endpoint) -> Vec<Option<DriverError>> {
    let errors = vec![
        NodeRedDriver.identify(ep).await.err(),
        NodeRedDriver.health(ep).await.err(),
        NodeRedDriver.fingerprint(ep).await.err(),
        NodeRedDriver.capture(ep, &Progress::silent()).await.err(),
    ];
    let shown = format!("{errors:?}");
    assert!(
        !shown.contains("gizli") && !shown.contains("Bearer"),
        "{shown}"
    );
    errors
}

fn answer(head: &str, body: &[u8]) -> Vec<u8> {
    let mut out = format!("HTTP/1.1 {head}\r\n\r\n").into_bytes();
    out.extend(body);
    out
}

fn ok(body: &str) -> Vec<u8> {
    let head = format!("200 OK\r\nContent-Length: {}", body.len());
    answer(&head, body.as_bytes())
}

fn put(sim: &Sim<NodeRed>, request: &str, raw: Vec<u8>) {
    sim.device.with(|r| r.raw.insert(request.into(), raw));
}

#[tokio::test]
async fn a_bad_line_gives_the_right_kind_of_error() {
    let (sim, ep) = line().await;
    sim.set_behavior(Behavior::Silent);
    let started = Instant::now();
    assert!(
        run_all(&ep)
            .await
            .iter()
            .all(|e| *e == Some(DriverError::Timeout))
    );
    assert!(started.elapsed() < Duration::from_secs(4));

    sim.set_behavior(Behavior::Truncated);
    for error in run_all(&ep).await {
        assert!(matches!(error, Some(DriverError::Protocol(_))), "{error:?}");
    }
    sim.set_behavior(Behavior::Refusing);
    assert!(run_all(&ep).await.iter().all(Option::is_some));

    let free = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = free.local_addr().unwrap().port();
    drop(free);
    let mut ep = endpoint(port);
    ep.timeout = Duration::from_secs(5);
    let error = NodeRedDriver.health(&ep).await.unwrap_err();
    assert!(error.is_transient(), "{error:?}");
    ep.host = "gibt-es-nicht.invalid".into();
    let error = NodeRedDriver.health(&ep).await.unwrap_err();
    assert!(error.is_transient(), "{error:?}");
}

#[tokio::test]
async fn another_device_behind_the_address_never_gets_the_password() {
    for raw in [
        ok("<html><title>PLC</title></html>"),
        ok("[]"),
        ok("null"),
        ok("\"credentials\""),
        ok(r#"{"type":["credentials"]}"#),
        answer("404 Not Found\r\nContent-Length: 0", b""),
        answer("204 No Content", b""),
        answer(
            "302 Found\r\nLocation: http://127.0.0.1:9/\r\nContent-Length: 0",
            b"",
        ),
        b"SSH-2.0-OpenSSH_9.6\r\n".to_vec(),
        b"\x03\x00\x00\x13\x0e\xd0".to_vec(),
        vec![0xff; 5000],
    ] {
        let (sim, ep) = line().await;
        put(&sim, "GET /auth/login", raw.clone());
        for error in run_all(&ep).await {
            let shown = String::from_utf8_lossy(&raw).into_owned();
            assert!(
                matches!(error, Some(DriverError::Protocol(_))),
                "{shown}: {error:?}"
            );
        }
        assert_eq!(count(&sim, "POST /auth/token"), 0);
    }
    // It has a page without sign-in, but it is not Node-RED.
    let (sim, ep) = line().await;
    put(&sim, "GET /auth/login", ok("{}"));
    put(&sim, "GET /settings", ok(r#"{"language":"tr"}"#));
    let error = NodeRedDriver.health(&ep).await.unwrap_err();
    assert!(matches!(error, DriverError::Protocol(_)), "{error:?}");
}

#[tokio::test]
async fn oversized_answers_are_not_collected() {
    let (sim, ep) = line().await;
    let claimed = answer("200 OK\r\nContent-Length: 99999999999", b"{");
    // Without a length, 17 MB in one piece.
    let size = 17 << 20;
    let mut endless = answer("200 OK\r\nTransfer-Encoding: chunked", b"");
    endless.extend(format!("{size:x}\r\n").into_bytes());
    endless.resize(endless.len() + size, b' ');
    // Two megabytes that would take several hundred when parsed.
    let flood = ok(&format!("[{}1]", "{\"a\":1},".repeat(450_000)));
    let deep = ok(&"[".repeat(200_000));
    for raw in [claimed, endless, flood, deep] {
        for request in ["GET /flows", "GET /settings"] {
            sim.device.with(|r| r.raw.clear());
            put(&sim, request, raw.clone());
            let error = NodeRedDriver.fingerprint(&ep).await.unwrap_err();
            assert!(
                matches!(error, DriverError::Protocol(_)),
                "{request}: {error:?}"
            );
        }
    }
    let header = format!(
        "200 OK\r\nX: {}\r\nContent-Length: 2",
        "x".repeat(2_000_000)
    );
    sim.device.with(|r| r.raw.clear());
    put(&sim, "GET /flows", answer(&header, b"{}"));
    assert!(NodeRedDriver.fingerprint(&ep).await.is_err());
}

#[tokio::test]
async fn an_answer_that_trickles_in_is_given_up() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut ep = endpoint(listener.local_addr().unwrap().port());
    ep.timeout = Duration::from_millis(100);
    let server = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let head = b"HTTP/1.1 200 OK\r\nContent-Length: 100000\r\n\r\n";
        stream.write_all(head).await.unwrap();
        while stream.write_all(b" ").await.is_ok() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    });
    let started = Instant::now();
    assert_eq!(NodeRedDriver.identify(&ep).await, Err(DriverError::Timeout));
    assert!(started.elapsed() < Duration::from_secs(3));
    server.abort();
}

/// Nothing here may panic, hang or be taken for a healthy runtime with numbers.
#[tokio::test]
async fn nonsense_in_every_place_is_survived() {
    let nonsense = [
        "",
        "null",
        "{}",
        "[]",
        "[{}]",
        "[[]]",
        "{\"rev\":\"\",\"flows\":[]}",
        "{\"rev\":\"a\\nb\",\"flows\":[]}",
        "{\"rev\":1,\"flows\":{}}",
        "{\"rev\":\"a\",\"flows\":[1]}",
        "{\"rev\":\"a\",\"flows\":[{\"type\":{},\"id\":[]}]}",
        "{\"state\":\"\\u202e\"}",
        "{\"state\":null}",
        "{\"version\":null}",
        "{\"version\":\"\\u0000\",\"user\":{\"permissions\":{}}}",
        "{\"nodejs\":{},\"os\":{\"freemem\":1e308,\"totalmem\":-1}}",
        "{\"nodejs\":{\"version\":\"v99999999999\"},\"os\":{\"freemem\":0,\"totalmem\":0}}",
        "{\"access_token\":\"a\\r\\nX: y\"}",
        "{\"access_token\":\"\",\"expires_in\":0}",
        "{\"access_token\":\"x\",\"expires_in\":18446744073709551615}",
        "{\"a\":\"\\ud800\"}",
        "[{\"types\":\"inject\"}]",
        "[{\"module\":1}]",
    ];
    let questions = QUESTIONS.iter().map(|path| format!("GET {path}"));
    for request in questions.chain(["POST /auth/token".into()]) {
        let (sim, ep) = line().await;
        for (n, body) in nonsense.iter().enumerate() {
            put(&sim, &request, ok(body));
            // Another password each time, so that the sign-in is really tried.
            let ep = match request.as_str() {
                "POST /auth/token" => with_password(ep.clone(), &format!("gizli{n}")),
                _ => ep.clone(),
            };
            run_all(&ep).await;
        }
    }
}

#[tokio::test]
async fn names_from_the_runtime_cannot_play_tricks() {
    let (sim, ep) = line().await;
    let kind = format!("a\u{202e}b\n{}", "x".repeat(500));
    sim.device
        .with(|r| r.edit("d100000000000003", "type", kind));
    let report = NodeRedDriver.health(&ep).await.unwrap();
    let [found] = &report.diagnostics[..] else {
        panic!("{:?}", codes(&report));
    };
    assert!(found.code.starts_with("nodered.missing_types.abx"));
    let text = &found.text.en;
    assert!(text.contains("abx") && text.len() < 300, "{text}");
}
