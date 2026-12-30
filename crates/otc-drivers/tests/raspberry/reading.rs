//! Identity, health and pins.

use otc_core::{Condition, Direction, Driver, DriverError, IoPoint, IoRange, IoSource};
use otc_drivers::raspberry::RaspberryDriver;
use otc_sim::raspberry::{RaspberryModel, Received};

use crate::start;

fn at<'a>(points: &'a [IoPoint], address: &str) -> &'a IoPoint {
    points.iter().find(|p| p.address == address).unwrap()
}

#[tokio::test]
async fn who_it_is() {
    let (_sim, ep) = start(RaspberryModel::Pi5).await;
    let id = RaspberryDriver.identify(&ep).await.unwrap();
    assert_eq!(id.vendor.as_deref(), Some("Raspberry Pi"));
    assert_eq!(id.model.as_deref(), Some("Raspberry Pi 5 Model B"));
    assert_eq!(id.name.as_deref(), Some("press-line"));
    assert_eq!(id.serial.as_deref(), Some("10000000a1b2c3d4"));
    assert_eq!(
        id.firmware.as_deref(),
        Some("Debian GNU/Linux 12 (bookworm)")
    );
    assert_eq!(id.extra["kernel"], "6.6.51+rpt-rpi-2712");

    let (_sim, ep) = start(RaspberryModel::Debian).await;
    let id = RaspberryDriver.identify(&ep).await.unwrap();
    assert_eq!(id.vendor.as_deref(), Some("Example Computers"));
    assert_eq!(id.model.as_deref(), Some("Box 7"));
    assert_eq!((id.hardware, id.serial), (None, None));
}

#[tokio::test]
async fn pins_of_both_generations() {
    for model in [RaspberryModel::Pi4, RaspberryModel::Pi5] {
        let (sim, ep) = start(model).await;
        let read = || async { RaspberryDriver.read_io(&ep, &[]).await.unwrap() };
        let report = read().await;
        assert_eq!(report.source, IoSource::Pin);
        let relay = at(&report.points, "GPIO17");
        assert_eq!(
            (relay.value, relay.direction),
            (Some(0.0), Direction::Output)
        );
        assert_eq!(relay.holder, "lg");
        assert_eq!(at(&report.points, "GPIO7").holder, "spi0 CS1");
        assert_eq!(at(&report.points, "GPIO22").holder, "");
        assert_eq!(at(&report.points, "GPIO0").label, "ID_SDA");
        for bus in ["GPIO2", "GPIO9", "GPIO14"] {
            let point = at(&report.points, bus);
            assert_eq!((point.value, point.direction), (None, Direction::Other));
        }
        assert_eq!(at(&report.points, "GPIO2").function, "SDA1");
        let free = at(&report.points, "GPIO25");
        match model {
            // The input stage is off: silent, never 0.
            RaspberryModel::Pi5 => assert_eq!(free.value, None),
            _ => assert_eq!(free.value, Some(0.0)),
        }

        sim.device.set_pin(17, true);
        sim.device.set_pin(23, true);
        let report = read().await;
        assert_eq!(at(&report.points, "GPIO17").value, Some(1.0));
        assert_eq!(at(&report.points, "GPIO23").value, Some(1.0));
        assert_eq!(at(&report.points, "GPIO24").value, Some(0.0));

        let some = [IoRange::new("GPIO23", 2)];
        let report = RaspberryDriver.read_io(&ep, &some).await.unwrap();
        assert_eq!(report.points.len(), 2);
        let wrong = [IoRange::new("I0.0", 1)];
        assert!(matches!(
            RaspberryDriver.read_io(&ep, &wrong).await,
            Err(DriverError::Precondition(_))
        ));
    }
}

#[tokio::test]
async fn pins_without_their_holders() {
    let (sim, ep) = start(RaspberryModel::Pi4).await;
    sim.device.state().absent_programs.insert("gpioinfo");
    for _ in 0..3 {
        let report = RaspberryDriver.read_io(&ep, &[]).await.unwrap();
        assert_eq!(at(&report.points, "GPIO17").value, Some(0.0));
        assert_eq!(at(&report.points, "GPIO17").holder, "");
    }
    // Asked once, then known to be absent.
    let asked = Received::Command("gpioinfo".into());
    let requests = sim.device.requests();
    assert_eq!(requests.iter().filter(|r| **r == asked).count(), 1);
}

#[tokio::test]
async fn pins_that_cannot_be_read_are_told() {
    let (sim, ep) = start(RaspberryModel::Pi4).await;
    sim.device.state().groups.remove("gpio");
    assert!(matches!(
        RaspberryDriver.read_io(&ep, &[]).await,
        Err(DriverError::Protected(why)) if why.contains("gpio")
    ));
    let (_sim, ep) = start(RaspberryModel::Debian).await;
    assert!(matches!(
        RaspberryDriver.read_io(&ep, &[]).await,
        Err(DriverError::Unsupported(_))
    ));
}

#[tokio::test]
async fn health_of_a_pi() {
    let (sim, ep) = start(RaspberryModel::Pi5).await;
    let read = || async {
        let report = RaspberryDriver.health(&ep).await.unwrap();
        let codes: Vec<String> = report.diagnostics.iter().map(|d| d.code.clone()).collect();
        (report, codes)
    };
    let (report, codes) = read().await;
    assert_eq!((report.condition, codes.len()), (Condition::Ok, 0));
    let ids: Vec<&str> = report.metrics.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "uptime",
            "load",
            "supply",
            "temperature",
            "memory_free",
            "disk"
        ]
    );

    sim.device.set_undervoltage(true);
    let (report, codes) = read().await;
    assert_eq!(report.condition, Condition::Fault);
    assert_eq!(codes, ["pi.undervoltage", "pi.throttled"]);
    sim.device.set_undervoltage(false);
    let (report, codes) = read().await;
    assert_eq!(report.condition, Condition::Warning);
    assert_eq!(codes, ["pi.undervoltage_since_start"]);

    {
        let mut state = sim.device.state();
        state.throttled = 0;
        state.root_read_only = true;
        state.disk_percent = 93;
        state.clock_set = false;
        state.restart_needed = true;
        state.failed_services.push("press-line.service".into());
    }
    let (_, codes) = read().await;
    let expected = [
        "linux.disk./",
        "linux.read_only",
        "linux.failed_services.press-line.service",
        "linux.clock",
        "linux.restart",
    ];
    assert_eq!(codes, expected);

    // What does not answer any more is not over.
    {
        let mut state = sim.device.state();
        state
            .absent_programs
            .extend(["df", "systemctl", "timedatectl", "vcgencmd"]);
        state.root_read_only = false;
    }
    let (report, codes) = read().await;
    assert!(!codes.iter().any(|c| expected[..4].contains(&c.as_str())));
    for code in [expected[0], expected[2], expected[3], "pi.throttled"] {
        assert!(report.leaves_open(code), "{code}");
    }
    assert!(!report.leaves_open("linux.read_only"));
}

#[tokio::test]
async fn health_of_another_computer_and_of_a_pi_without_rights() {
    let (sim, ep) = start(RaspberryModel::Debian).await;
    let report = RaspberryDriver.health(&ep).await.unwrap();
    assert_eq!(report.condition, Condition::Ok);
    assert!(report.metrics.iter().all(|m| m.id != "supply"));
    let asked = sim.device.requests();
    assert!(!asked.contains(&Received::Command("vcgencmd get_throttled".into())));

    // Without the group the kernel still tells about the supply.
    let (sim, ep) = start(RaspberryModel::Pi4).await;
    sim.device.state().groups.remove("video");
    let report = RaspberryDriver.health(&ep).await.unwrap();
    assert_eq!(report.condition, Condition::Ok);
    sim.device.set_undervoltage(true);
    let report = RaspberryDriver.health(&ep).await.unwrap();
    assert_eq!(report.diagnostics[0].code, "pi.undervoltage");
}

#[tokio::test]
async fn an_account_limited_to_the_script_works_as_well() {
    let (sim, ep) = start(RaspberryModel::Pi4).await;
    sim.device.state().limited = true;
    let d = RaspberryDriver;
    let id = d.identify(&ep).await.unwrap();
    assert_eq!(id.extra["access"], "otcenter-read 1");
    assert_eq!(d.health(&ep).await.unwrap().condition, Condition::Ok);
    assert_eq!(d.read_io(&ep, &[]).await.unwrap().points.len(), 58);
    d.capture(&ep, &otc_core::Progress::silent()).await.unwrap();

    // An older script that does not know a command yet.
    let line = "pinctrl get";
    let refusal = otc_sim::raspberry::Answer {
        status: 77,
        ..Default::default()
    };
    sim.device.state().answers.insert(line.into(), refusal);
    assert!(matches!(
        d.read_io(&ep, &[]).await,
        Err(DriverError::Protected(_))
    ));
}
