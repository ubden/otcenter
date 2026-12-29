//! What may leave towards a computer, and what did.

use otc_core::{Driver, DriverError, Progress};
use otc_drivers::raspberry::{Command, RaspberryDriver, send};
use otc_sim::raspberry::{RaspberryModel, Received};

use crate::start;

#[tokio::test]
async fn neighbours_of_the_allowed_commands_are_blocked_before_a_connection() {
    let (sim, ep) = start(RaspberryModel::Pi4).await;
    for line in [
        "",
        " ",
        "pinctrl",
        "pinctrl set 17 op dh",
        "pinctrl 17 dh",
        "pinctrl get 17",
        "pinctrl get; pinctrl set 17 op",
        "pinctrl get\npinctrl set 17 op",
        "pinctrl  get",
        "pinctrl poll",
        "gpioset gpiochip0 17=1",
        "gpioget gpiochip0 17",
        "gpiomon gpiochip0 17",
        "gpioinfo gpiochip0",
        "raspi-gpio set 17 op",
        "vcgencmd set_config x",
        "vcgencmd get_throttled 0xf",
        "vcgencmd bootloader_config x",
        "vcgencmd display_power 0",
        "vcgencmd otp_dump",
        "rpi-eeprom-update",
        "rpi-eeprom-update -a",
        "rpi-eeprom-config --edit",
        "reboot",
        "sudo reboot",
        "shutdown -h now",
        "systemctl restart ssh",
        "systemctl stop press-line.service",
        "systemctl reset-failed",
        "timedatectl set-ntp true",
        "timedatectl",
        "apt-get install x",
        "apt-mark hold bash",
        "dpkg --configure -a",
        "dpkg-query -W bash",
        "cat /etc/shadow",
        "grep -Has '' /etc/shadow",
        "ls /",
        "ls -1 /lib/modules /root",
        "tee /etc/hosts",
        "rm -rf /home/pi/line",
        "sh",
        "bash -c id",
        "python3",
        "uname -a",
    ] {
        assert!(
            matches!(send(&ep, line).await, Err(DriverError::Blocked(_))),
            "{line}"
        );
    }
    assert_eq!(sim.device.state().received, []);
}

#[tokio::test]
async fn a_full_run_sends_nothing_but_reading() {
    for model in [
        RaspberryModel::Pi4,
        RaspberryModel::Pi5,
        RaspberryModel::Debian,
    ] {
        let (sim, ep) = start(model).await;
        let ep = ep.with_option("folders", "/home/pi/line");
        let driver = RaspberryDriver;
        driver.identify(&ep).await.unwrap();
        driver.health(&ep).await.unwrap();
        driver.fingerprint(&ep).await.unwrap();
        let pins = driver.read_io(&ep, &[]).await;
        assert_eq!(pins.is_ok(), model != RaspberryModel::Debian);
        driver.capture(&ep, &Progress::silent()).await.unwrap();

        let mut lines = Vec::new();
        for request in sim.device.requests() {
            match request {
                Received::Command(line) => lines.push(line),
                Received::Subsystem(name) => assert_eq!(name, "sftp"),
                Received::File { kind: 3, flags } => assert_eq!(flags, Some(1)),
                Received::File { kind, .. } => {
                    assert!([1, 4, 5, 7, 11, 12, 19].contains(&kind), "packet {kind}");
                }
                other => panic!("{other:?}"),
            }
        }
        assert!(
            lines
                .iter()
                .all(|l| Command::ALL.iter().any(|c| c.line() == l))
        );
        // Together the three computers are asked everything that is on the list.
        let unused: Vec<_> = Command::ALL
            .iter()
            .filter(|c| !lines.iter().any(|l| l == c.line()))
            .collect();
        match model {
            RaspberryModel::Pi5 => assert_eq!(unused, [] as [&Command; 0]),
            RaspberryModel::Pi4 => assert_eq!(unused, [&Command::Supply]),
            RaspberryModel::Debian => assert!(!unused.contains(&&Command::Status)),
        }
        // All five functions over one connection.
        assert_eq!(sim.device.sign_ins(), 1);
    }
}

/// The script on the device and the driver must know the same commands.
#[test]
fn the_script_for_the_device_has_the_same_list() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tools/raspberry/otcenter-read"
    );
    let script = std::fs::read_to_string(path).expect("tools/raspberry/otcenter-read is missing");
    let mut listed = Vec::new();
    for line in script.lines().map(str::trim) {
        // "command") exec command ;;
        let Some((command, action)) = line.strip_prefix('"').and_then(|l| l.split_once("\") "))
        else {
            continue;
        };
        listed.push(command);
        if command == Command::Probe.line() {
            assert_eq!(action, "echo 'otcenter-read 1' ;;");
        } else {
            assert_eq!(action, format!("exec {command} ;;"));
        }
    }
    let known: Vec<&str> = Command::ALL.iter().map(|c| c.line()).collect();
    assert_eq!(listed, known);
}
