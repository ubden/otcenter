//! Broken connections, wrong devices and answers made to do harm.

use std::time::{Duration, Instant};

use otc_core::DriverError;
use otc_sim::{Behavior, esphome::*};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    time::sleep,
};

use super::plant::*;
use crate::{common::endpoint, raw::Speaker};

#[tokio::test]
async fn a_bad_line_gives_the_right_kind_of_error() {
    for (sim, ep) in [boiler().await, open_boiler().await] {
        sim.set_behavior(Behavior::Silent);
        let started = Instant::now();
        for error in &run_all(&ep).await[..4] {
            assert_eq!(*error, Some(DriverError::Timeout));
        }
        assert!(started.elapsed() < Duration::from_secs(4));
        for behavior in [Behavior::Truncated, Behavior::Refusing] {
            sim.set_behavior(behavior);
            for error in &run_all(&ep).await[..4] {
                assert!(error.is_some(), "{behavior:?}");
            }
        }
        // A bad line says nothing about the key.
        sim.set_behavior(Behavior::Normal);
        assert_eq!(run_all(&ep).await[0], None);
    }
}

#[tokio::test]
async fn answers_that_make_no_sense_end_the_visit() {
    use Trouble::*;
    for trouble in [
        Garbage,
        BrokenSeal,
        EndlessList,
        Chatter,
        OtherVersion,
        Goodbye,
    ] {
        let (sim, ep) = boiler().await;
        sim.device.with(|b| b.trouble = trouble);
        let started = Instant::now();
        let error = run_all(&ep).await[1].clone();
        let fits = match trouble {
            OtherVersion => matches!(error, Some(DriverError::Unsupported(_))),
            Goodbye => matches!(error, Some(DriverError::Unreachable(_))),
            _ => matches!(error, Some(DriverError::Protocol(_))),
        };
        assert!(fits, "{trouble:?}: {error:?}");
        assert!(started.elapsed() < Duration::from_secs(4), "{trouble:?}");
    }
}

#[tokio::test]
async fn another_device_behind_the_address_is_recognised() {
    let key = Board::boiler_room(Some(KEY)).key_text();
    for bytes in [
        b"HTTP/1.1 400 Bad Request\r\n\r\n".to_vec(),
        b"SSH-2.0-OpenSSH_9.6\r\n".to_vec(),
        b"\x03\x00\x00\x13\x0e\xd0".to_vec(),
        vec![0xff; 5000],
        // Far too long, and a greeting of the wrong kind.
        vec![0, 0xff, 0xff, 0x7f, 2],
        vec![0, 0, 99],
        vec![0, 3, 2, 0xff, 0xff, 0xff],
        // Encrypted: another protocol number, no content, no proof of the key.
        vec![1, 0, 1, 7],
        vec![1, 0, 0],
        [&[1, 0, 1, 1, 1, 0, 49, 0][..], &[9; 48]].concat(),
    ] {
        for key in ["", key.as_str()] {
            let other = Speaker::new(&bytes).await;
            let ep = with_key(&endpoint(other.port), key);
            for error in &run_all(&ep).await[..4] {
                let fits = matches!(
                    error,
                    Some(
                        DriverError::Protocol(_) | DriverError::Precondition(_) | DriverError::Auth
                    )
                );
                assert!(fits, "{bytes:?}: {error:?}");
            }
            let heard = other.heard();
            assert!(!heard.windows(8).any(|w| w == &KEY[..8]), "{bytes:?}");
        }
    }
}

/// Each ping comes just in time, so no single wait is ever too long.
#[tokio::test]
async fn a_device_cannot_keep_us_waiting_with_small_talk() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ep = endpoint(listener.local_addr().unwrap().port());
    let device = tokio::spawn(async move {
        loop {
            let (mut stream, _) = listener.accept().await.unwrap();
            tokio::spawn(async move {
                let mut buf = [0; 256];
                let _ = stream.read(&mut buf).await;
                // Greeting, version 1.
                let _ = stream.write_all(&[0, 2, 2, 8, 1]).await;
                while stream.write_all(&[0, 0, 7]).await.is_ok() {
                    sleep(Duration::from_millis(150)).await;
                }
            });
        }
    });
    let started = Instant::now();
    for error in &run_all(&ep).await[..4] {
        assert_eq!(*error, Some(DriverError::Timeout));
    }
    assert!(started.elapsed() < Duration::from_secs(4));
    device.abort();
}
