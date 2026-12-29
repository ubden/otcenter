//! Silence, cut-off, oversized and senseless answers, and other devices at the address.

use std::time::{Duration, Instant};

use otc_core::{Driver, DriverError, Endpoint, Progress};
use otc_drivers::raspberry::RaspberryDriver;
use otc_sim::{
    Behavior,
    raspberry::{Answer, Raspberry, RaspberryModel, RaspberrySim, TransferTrouble},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

use crate::{endpoint, sign_with, start};

fn says(out: impl Into<Vec<u8>>) -> Answer {
    Answer {
        out: out.into(),
        ..Answer::default()
    }
}

#[tokio::test]
async fn silence_ends_in_time() {
    let (sim, ep) = start(RaspberryModel::Pi4).await;
    sim.set_behavior(Behavior::Silent);
    let begun = Instant::now();
    assert_eq!(
        RaspberryDriver.identify(&ep).await,
        Err(DriverError::Timeout)
    );
    assert!(begun.elapsed() < Duration::from_secs(3));
    sim.set_behavior(Behavior::Refusing);
    assert!(matches!(
        RaspberryDriver.identify(&ep).await,
        Err(DriverError::Unreachable(_))
    ));
    // Signed in, and then no more answers.
    sim.set_behavior(Behavior::Normal);
    RaspberryDriver.identify(&ep).await.unwrap();
    sim.set_behavior(Behavior::Silent);
    let begun = Instant::now();
    assert_eq!(RaspberryDriver.health(&ep).await, Err(DriverError::Timeout));
    assert!(begun.elapsed() < Duration::from_secs(4));
    // And it recovers by itself.
    sim.set_behavior(Behavior::Normal);
    RaspberryDriver.health(&ep).await.unwrap();
}

#[tokio::test]
async fn a_restarted_computer_is_found_again_without_an_error() {
    let (sim, ep) = start(RaspberryModel::Pi4).await;
    RaspberryDriver.identify(&ep).await.unwrap();
    let addr = sim.addr;
    drop(sim);
    let mut again = None;
    for _ in 0..100 {
        // The port is free as soon as the task of the first one has ended.
        if let Ok(sim) = RaspberrySim::start(addr, Raspberry::new(RaspberryModel::Pi4)).await {
            again = Some(sim);
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let sim = again.unwrap();
    RaspberryDriver.identify(&ep).await.unwrap();
    assert_eq!(sim.device.sign_ins(), 1);
}

#[tokio::test]
async fn half_answers_are_errors() {
    let (sim, ep) = start(RaspberryModel::Pi4).await;
    RaspberryDriver.identify(&ep).await.unwrap();
    sim.set_behavior(Behavior::Truncated);
    assert!(matches!(
        RaspberryDriver.read_io(&ep, &[]).await,
        Err(DriverError::Protocol(_))
    ));
    assert!(matches!(
        RaspberryDriver.health(&ep).await,
        Err(DriverError::Protocol(_))
    ));
}

#[tokio::test]
async fn senseless_pins_never_become_levels() {
    let (sim, ep) = start(RaspberryModel::Pi4).await;
    for out in [
        vec![],
        b"\xff\xfe\x00\x01".to_vec(),
        b"GPIO 17: level=1 fsel=1 func=OUTPUT\n".to_vec(),
        b"17: op -- pn | hi // GPIO17 = output\n".to_vec(),
        vec![b'x'; 300 * 1024],
    ] {
        sim.device
            .state()
            .answers
            .insert("pinctrl get".into(), says(out));
        assert!(matches!(
            RaspberryDriver.read_io(&ep, &[]).await,
            Err(DriverError::Protocol(_))
        ));
    }
}

#[tokio::test]
async fn senseless_health_gives_no_values() {
    let (sim, ep) = start(RaspberryModel::Pi4).await;
    let status = otc_drivers::raspberry::Command::Status.line();
    let set = |out: Vec<u8>| {
        sim.device.state().answers.insert(status.into(), says(out));
    };
    for out in [vec![], b"hello".to_vec(), vec![b'\n'; 200_000]] {
        set(out);
        assert!(matches!(
            RaspberryDriver.health(&ep).await,
            Err(DriverError::Protocol(_))
        ));
    }
    set(b"/proc/uptime:many days\n/proc/loadavg:NaN\n/proc/meminfo:MemTotal: -5 kB\n".to_vec());
    let report = RaspberryDriver.health(&ep).await.unwrap();
    let ids: Vec<&str> = report.metrics.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(ids, ["disk"]);
}

#[tokio::test]
async fn a_file_transfer_that_misbehaves() {
    use TransferTrouble as T;
    let (sim, ep) = start(RaspberryModel::Pi4).await;
    let look = |trouble| {
        sim.device.state().transfer = trouble;
        RaspberryDriver.fingerprint(&ep)
    };
    assert!(matches!(
        look(T::Refused).await,
        Err(DriverError::Protected(_))
    ));
    assert!(matches!(
        look(T::NotInstalled).await,
        Err(DriverError::Unsupported(why)) if why.contains("sftp-server")
    ));
    assert_eq!(look(T::Silent).await, Err(DriverError::Timeout));
    for trouble in [T::HugePacket, T::CutOff, T::WrongNumber, T::BadNames] {
        assert!(
            matches!(look(trouble).await, Err(DriverError::Protocol(_))),
            "{trouble:?}"
        );
    }
    // These have no end of their own; ours holds.
    look(T::Bottomless).await.unwrap();
    look(T::EndlessFolder).await.unwrap();

    sim.device.state().transfer = T::EndlessFile;
    let c = RaspberryDriver
        .capture(&ep, &Progress::silent())
        .await
        .unwrap();
    let files = c.artifacts.iter().filter(|a| a.path.starts_with("files/"));
    assert_eq!(files.count(), 0);
}

/// A computer allows ten channels at a time. Refused and abandoned ones must not use
/// them up on the connection that is kept.
#[tokio::test]
async fn refused_channels_do_not_pile_up() {
    let (sim, ep) = start(RaspberryModel::Pi4).await;
    for trouble in [TransferTrouble::Refused, TransferTrouble::NotInstalled] {
        sim.device.state().transfer = trouble;
        for _ in 0..12 {
            RaspberryDriver.fingerprint(&ep).await.unwrap_err();
        }
    }
    RaspberryDriver.health(&ep).await.unwrap();
    assert_eq!(sim.device.sign_ins(), 1);
}

/// The names of the holders are an extra, so an endless wait for them keeps the levels.
#[tokio::test]
async fn abandoned_commands_do_not_pile_up() {
    let (sim, ep) = start(RaspberryModel::Pi4).await;
    sim.device.state().unanswered.insert("gpioinfo".into());
    let mut ep = ep;
    ep.timeout = Duration::from_millis(100);
    for _ in 0..12 {
        let report = RaspberryDriver.read_io(&ep, &[]).await.unwrap();
        assert!(report.points.iter().all(|p| p.holder.is_empty()));
    }
    // Pins and holders are asked for at the same time, which takes two channels.
    sim.device.state().unanswered.clear();
    let report = RaspberryDriver.read_io(&ep, &[]).await.unwrap();
    assert!(report.points.iter().any(|p| p.holder == "lg"));
    assert_eq!(sim.device.sign_ins(), 1);
}

#[tokio::test]
async fn other_devices_at_the_address() {
    // Another system behind a real SSH server.
    let (sim, ep) = start(RaspberryModel::Pi4).await;
    for name in [
        "Darwin\n",
        "MINGW64_NT-10.0\n",
        "RouterOS bad command\n",
        "",
        "Linux\nLinux\n",
    ] {
        sim.device
            .state()
            .answers
            .insert("uname -s".into(), says(name));
        let Err(DriverError::Unsupported(why)) = RaspberryDriver.identify(&ep).await else {
            panic!("{name:?} passed for Linux");
        };
        assert!(!why.contains("RouterOS"));
    }
    sim.device
        .state()
        .answers
        .insert("uname -s".into(), says("otcenter-read 2\n"));
    assert!(matches!(
        RaspberryDriver.identify(&ep).await,
        Err(DriverError::Unsupported(why)) if why.contains("version")
    ));

    // No SSH server at all.
    for greeting in [
        &b"HTTP/1.1 400 Bad Request\r\n\r\n"[..],
        b"\xff\xfd\x18\xff\xfd\x20",
        b"SSH-2.0-x\r\nnonsense that is no packet at all, but long enough to look like one",
        &[b'a'; 100_000],
    ] {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let greeting = greeting.to_vec();
        let task = tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let _ = stream.write_all(&greeting).await;
                let mut rest = Vec::new();
                let _ = stream.read_to_end(&mut rest).await;
            }
        });
        let mut ep = Endpoint::new("127.0.0.1")
            .with_port(port)
            .with_option("host_key", endpoint(&sim).options["host_key"].clone());
        ep.timeout = Duration::from_millis(200);
        let ep = sign_with(ep, "never leaves");
        let begun = Instant::now();
        let error = RaspberryDriver.identify(&ep).await.unwrap_err();
        assert!(
            matches!(
                error,
                DriverError::Protocol(_) | DriverError::Timeout | DriverError::Unreachable(_)
            ),
            "{error:?}"
        );
        assert!(begun.elapsed() < Duration::from_secs(2));
        task.abort();
    }
}
