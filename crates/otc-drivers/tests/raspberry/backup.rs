//! The files of a backup, what is left out, and the sign that something changed.

use otc_core::{Artifact, ArtifactClass, Capture, Confidence, Driver, DriverError, Progress};
use otc_drivers::raspberry::RaspberryDriver;
use otc_sim::raspberry::{RaspberryModel, SimFile};

use crate::start;

const FOLDER: &str = "/home/pi/line";

fn file<'a>(c: &'a Capture, path: &str) -> Option<&'a Artifact> {
    c.artifacts.iter().find(|a| a.path == path)
}

fn manifest(c: &Capture) -> serde_json::Value {
    serde_json::from_slice(&file(c, "manifest.json").unwrap().bytes).unwrap()
}

#[tokio::test]
async fn a_backup_holds_the_files_and_names_what_it_left_out() {
    let (sim, ep) = start(RaspberryModel::Pi4).await;
    let ep = ep.with_option("folders", format!("{FOLDER}, /home/pi/absent"));
    let c = RaspberryDriver
        .capture(&ep, &Progress::silent())
        .await
        .unwrap();
    let main = file(&c, "files/home/pi/line/main.py").unwrap();
    assert_eq!(main.class, ArtifactClass::EditableSource);
    assert_eq!(
        main.bytes,
        sim.device.state().files["/home/pi/line/main.py"].bytes
    );
    for path in [
        "files/boot/firmware/config.txt",
        "files/boot/firmware/cmdline.txt",
        "files/etc/hosts",
        "files/etc/ssh/sshd_config",
        "files/etc/ssh/ssh_host_ed25519_key.pub",
        "files/etc/systemd/system/press-line.service",
        "files/opt/scales/read.py",
        "files/home/pi/line/settings.json",
        "system/packages.txt",
        "system/chosen-packages.txt",
        "system/enabled-services.txt",
        "system/boot-loader.txt",
        "system/boot-loader-settings.txt",
    ] {
        assert!(file(&c, path).is_some(), "{path}");
    }
    let manifest = manifest(&c);
    let left = |why: &str| -> Vec<&str> {
        let list = manifest["left_out"][why].as_array().unwrap();
        list.iter().filter_map(|v| v.as_str()).collect()
    };
    assert_eq!(
        left("secret"),
        [
            "/etc/line-broker.conf",
            "/etc/shadow",
            "/etc/ssh/ssh_host_ed25519_key",
            "/etc/wpa_supplicant",
            "/home/pi/line/.env",
        ]
    );
    assert_eq!(left("from_packages"), ["/boot/firmware/kernel8.img"]);
    assert_eq!(left("changing"), ["/home/pi/line/press.log*"]);
    assert_eq!(left("no_right"), ["/etc/sudoers"]);
    assert_eq!(
        manifest["links"]["/etc/localtime"],
        "/usr/share/zoneinfo/Europe/Istanbul"
    );
    assert_eq!(manifest["system"]["model"], "Raspberry Pi 4 Model B");
    assert!(c.missing.iter().any(|t| t.en.contains("/home/pi/absent")));
    assert!(!c.restorable);

    // Not one word of a secret is in any file.
    for secret in [
        "wifi-of-the-hall",
        "broker-of-the-hall",
        "token-of-the-line",
        "never sent",
        crate::PASSWORD,
    ] {
        for a in &c.artifacts {
            let text = String::from_utf8_lossy(&a.bytes);
            assert!(!text.contains(secret), "{} holds {secret}", a.path);
        }
    }
}

#[tokio::test]
async fn an_unchanged_computer_gives_the_same_backup() {
    let (_sim, ep) = start(RaspberryModel::Pi5).await;
    let take = || async {
        let c = RaspberryDriver
            .capture(&ep, &Progress::silent())
            .await
            .unwrap();
        c.artifacts
            .iter()
            .map(|a| (a.path.clone(), a.sha256()))
            .collect::<Vec<_>>()
    };
    assert_eq!(take().await, take().await);
}

#[tokio::test]
async fn the_fingerprint_moves_with_the_files() {
    let (sim, ep) = start(RaspberryModel::Pi4).await;
    let ep = ep.with_option("folders", FOLDER);
    let look = || async { RaspberryDriver.fingerprint(&ep).await.unwrap() };
    let first = look().await;
    assert_eq!(first.confidence, Confidence::Hint);
    assert_eq!(look().await, first);
    // Pins, load and records say nothing about the program.
    sim.device.set_pin(17, true);
    sim.device
        .write("/home/pi/line/press.log", "another line\n");
    assert_eq!(look().await, first);

    sim.device.load_program("1.1.0");
    let second = look().await;
    assert_ne!(second.value, first.value);
    let changed: Vec<&String> = second
        .parts
        .iter()
        .filter(|(k, v)| first.parts.get(*k) != Some(v))
        .map(|(k, _)| k)
        .collect();
    assert_eq!(changed, [FOLDER]);
    sim.device.write("/var/lib/dpkg/status", "Package: new\n");
    assert_ne!(look().await.parts["packages"], second.parts["packages"]);
}

#[tokio::test]
async fn unusual_names_and_large_files() {
    let (sim, ep) = start(RaspberryModel::Pi4).await;
    sim.device.write("/opt/a:b/%x?.txt", "one");
    sim.device.write("/opt/.git/config", "two");
    sim.device.write("/opt/big.bin", vec![0; 200_000]);
    sim.device.write("/opt/huge.bin", vec![0; 9 << 20]);
    let c = RaspberryDriver
        .capture(&ep, &Progress::silent())
        .await
        .unwrap();
    assert_eq!(
        file(&c, "files/opt/a%3Ab/%25x%3F.txt").unwrap().bytes,
        b"one"
    );
    assert_eq!(file(&c, "files/opt/big.bin").unwrap().bytes.len(), 200_000);
    assert!(c.artifacts.iter().all(|a| !a.path.contains(".git")));
    let left = &manifest(&c)["left_out"];
    assert_eq!(left["too_large"][0], "/opt/huge.bin");
}

/// A folder that a person names does not open what is closed by its name.
#[tokio::test]
async fn a_named_folder_of_secrets_stays_closed() {
    let (sim, ep) = start(RaspberryModel::Pi4).await;
    sim.device.write("/home/pi/.ssh/id_ed25519", "a key");
    sim.device.write("/home/pi/.ssh/config", "Host x");
    let ep = ep.with_option("folders", "/home/pi/.ssh, /etc/wpa_supplicant");
    let c = RaspberryDriver
        .capture(&ep, &Progress::silent())
        .await
        .unwrap();
    assert!(c.artifacts.iter().all(|a| !a.path.contains("pi/.ssh")));
    let left = manifest(&c)["left_out"]["secret"].to_string();
    assert!(left.contains("/home/pi/.ssh") && left.contains("/etc/wpa_supplicant"));

    for wrong in ["../etc", "/etc/../root", "/proc", "$(reboot)"] {
        let ep = ep.clone().with_option("folders", wrong);
        assert!(matches!(
            RaspberryDriver.fingerprint(&ep).await,
            Err(DriverError::Precondition(_))
        ));
    }
}

#[tokio::test]
async fn links_are_not_followed() {
    let (sim, ep) = start(RaspberryModel::Pi4).await;
    let link = |target: &str| SimFile {
        bytes: Vec::new(),
        mode: 0o777,
        owner: 0,
        modified: 1,
        link: Some(target.into()),
    };
    sim.device
        .state()
        .files
        .insert("/opt/door".into(), link("/etc/shadow"));
    let c = RaspberryDriver
        .capture(&ep, &Progress::silent())
        .await
        .unwrap();
    assert!(file(&c, "files/opt/door").is_none());
    assert_eq!(manifest(&c)["links"]["/opt/door"], "/etc/shadow");
}
