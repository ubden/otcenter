//! Broken connections, wrong devices and answers made to do harm.

use std::time::{Duration, Instant};

use otc_core::{Driver, DriverError};
use otc_drivers::tasmota::TasmotaDriver;
use otc_sim::{Behavior, tasmota_http::Board};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    time::timeout,
};

use super::plant::*;
use crate::{
    common::endpoint,
    raw::{Speaker, http},
};

#[tokio::test]
async fn a_bad_line_gives_the_right_kind_of_error() {
    let (sim, ep) = relay().await;
    sim.set_behavior(Behavior::Truncated);
    // Half a head and no head at all look the same from here.
    for error in run_all(&ep).await {
        assert!(
            matches!(error, Some(DriverError::Precondition(_))),
            "{error:?}"
        );
    }
    let half = b"HTTP/1.1 200 OK\r\nContent-Length: 50\r\n\r\n{\"Status\":{";
    let other = Speaker::new(half).await;
    for error in run_all(&endpoint(other.port)).await {
        assert!(matches!(error, Some(DriverError::Protocol(_))), "{error:?}");
    }
    let free = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = free.local_addr().unwrap().port();
    drop(free);
    let mut ep = with_password(&endpoint(port), PASSWORD);
    ep.timeout = Duration::from_secs(5);
    let error = TasmotaDriver.health(&ep).await.unwrap_err();
    assert!(error.is_transient(), "{error:?}");
}

/// Since 15.5 this is how a new board starts: it lets us in and says nothing, and after a
/// few seconds it hangs up.
#[tokio::test]
async fn a_board_that_takes_no_commands_is_explained() {
    let (sim, ep) = relay().await;
    sim.device.with(|b| b.allows_commands = false);
    let started = Instant::now();
    let mut errors = run_all(&ep).await;
    assert!(started.elapsed() < Duration::from_secs(4));

    let mute = Speaker::new(b"").await;
    errors.extend(run_all(&with_password(&endpoint(mute.port), PASSWORD)).await);
    for error in errors {
        let Some(DriverError::Precondition(words)) = error else {
            panic!("{error:?}");
        };
        assert!(words.contains("SetOption128") && words.contains("15.5"));
    }
    // We do not claim to be a page of the board.
    assert!(
        sim.device
            .seen()
            .iter()
            .all(|s| s.header("referer").is_empty())
    );
}

#[tokio::test]
async fn another_device_behind_the_address_is_recognised() {
    let (sim, ep) = relay().await;
    sim.device.with(|b| b.only_pages = true);
    let mut errors = run_all(&ep).await;
    for bytes in [
        http("200 OK", "<html><title>PLC</title></html>"),
        http("200 OK", "[]"),
        http("200 OK", "null"),
        http("200 OK", r#"{"Command":"Unknown"}"#),
        http("200 OK", r#"{"StatusSTS":5,"StatusFWR":[],"Status":null}"#),
        http("404 Not Found", ""),
        http("500 Oops", r#"{"StatusSTS":{}}"#),
        b"SSH-2.0-OpenSSH_9.6\r\n".to_vec(),
        b"\x03\x00\x00\x13\x0e\xd0".to_vec(),
        vec![0xff; 5000],
    ] {
        let other = Speaker::new(&bytes).await;
        errors.extend(run_all(&with_password(&endpoint(other.port), PASSWORD)).await);
    }
    for error in errors {
        assert!(matches!(error, Some(DriverError::Protocol(_))), "{error:?}");
    }
}

#[tokio::test]
async fn oversized_answers_are_not_collected() {
    let deep = "{\"a\":".repeat(100_000);
    let wide = format!("[{}]", "{},".repeat(300_000));
    let chunk = format!("{:x}\r\n{}", 3 << 20, " ".repeat(3 << 20));
    for bytes in [
        b"HTTP/1.1 200 OK\r\nContent-Length: 99999999999\r\n\r\n{".to_vec(),
        format!("HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n{chunk}").into_bytes(),
        format!("HTTP/1.1 200 OK\r\nX: {}\r\n\r\n", "y".repeat(1 << 20)).into_bytes(),
        http("200 OK", &deep),
        http("200 OK", &wide),
    ] {
        let other = Speaker::new(&bytes).await;
        let started = Instant::now();
        for error in run_all(&endpoint(other.port)).await {
            assert!(matches!(error, Some(DriverError::Protocol(_))), "{error:?}");
        }
        assert!(started.elapsed() < Duration::from_secs(5));
    }
}

/// A few hundred kilobytes on the wire can be a hundred megabytes once they are taken apart.
#[tokio::test]
async fn a_good_answer_with_a_hidden_bulk_is_refused() {
    let (sim, ep) = start(Board::pump_relay(None)).await;
    let mut stream = TcpStream::connect(sim.addr).await.unwrap();
    let question = b"GET /cm?cmnd=Status%200 HTTP/1.1\r\nHost: x\r\n\r\n";
    stream.write_all(question).await.unwrap();
    let mut heard = Vec::new();
    let mut buf = [0; 4096];
    while let Ok(Ok(n @ 1..)) = timeout(Duration::from_millis(300), stream.read(&mut buf)).await {
        heard.extend(&buf[..n]);
    }
    let heard = String::from_utf8(heard).unwrap();
    let (_, status) = heard.split_once("\r\n\r\n").unwrap();
    for (bulk, is_fine) in [
        ("{}".to_owned(), true),
        (format!("\"{}\"", "y".repeat(360_000)), true),
        (format!("{}{{}}", "{},".repeat(120_000)), false),
    ] {
        let body = status.replacen('{', &format!(r#"{{"x":[{bulk}],"#), 1);
        sim.device
            .with(|b| b.raw.insert("Status 0".into(), http("200 OK", &body)));
        match TasmotaDriver.health(&ep).await {
            Ok(_) => assert!(is_fine),
            Err(error) => {
                assert!(
                    !is_fine && matches!(error, DriverError::Protocol(_)),
                    "{error:?}"
                );
            }
        }
    }
}

#[tokio::test]
async fn nonsense_between_good_answers_gives_no_points() {
    for (command, body) in [
        ("GPIO 255", "[]"),
        ("GPIO 255", r#"{"GPIO12":5}"#),
        ("GPIORead", "null"),
        ("GPIORead", r#"{"GPIORead":"x"}"#),
        (
            "GPIORead",
            r#"{"GPIORead":{"GPIO12":"on","GPIO999999":1,"x":1}}"#,
        ),
    ] {
        let (sim, ep) = relay().await;
        sim.device
            .with(|b| b.raw.insert(command.into(), http("200 OK", body)));
        // An error, or pins without a value; never an invented level.
        if let Ok(report) = TasmotaDriver.read_io(&ep, &[]).await {
            assert!(report.points.len() <= 7, "{body}: {report:?}");
            if command == "GPIORead" {
                assert!(
                    report.points.iter().all(|p| p.value.is_none()),
                    "{report:?}"
                );
            }
        }
    }
}
