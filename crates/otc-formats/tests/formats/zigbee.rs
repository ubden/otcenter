//! Zigbee2MQTT: nothing of its files may become readable text. Each secret of chapter 8 in
//! `docs/protokol/zigbee2mqtt.md` has a mark of its own here.

use otc_core::ArtifactClass;

use super::containers::zip_of;
use super::*;

const SETTINGS: &str = "mqtt:
  base_topic: zigbee2mqtt
  server: mqtt://MARK-name:MARK-pass@10.0.0.5:1883
  user: MARK-user
  password: '!secret.yaml MARK-ref'
frontend:
  auth_token: MARK-token
advanced:
  channel: 11
  network_key:
    - MARK-key
";
const SECRET: &str = "password: MARK-secret\n";
const DATABASE: &str = r#"{"id":1,"type":"Coordinator","ieeeAddr":"0x00124b0012345678"}
{"id":7,"type":"GreenPower","ieeeAddr":"0x0000000001719697","meta":{"gpSecurityKey":"MARK-gp"}}
"#;
const COORDINATOR: &str = r#"{
  "metadata": { "format": "zigpy/open-coordinator-backup", "version": 1 },
  "stack_specific": { "zstack": { "tclk_seed": "MARK-seed" } },
  "network_key": { "key": "MARK-key" },
  "devices": [{ "link_key": { "key": "MARK-link" } }]
}"#;
const STATES: &str = r#"{"0x00158d0001020304": {"pin_code": {"user1": "MARK-pin"}}}"#;

fn data(folder: &str) -> Vec<u8> {
    let name = |file: &str| format!("{folder}{file}");
    let files = [
        ("configuration.yaml", SETTINGS),
        ("secret.yaml", SECRET),
        ("database.db", DATABASE),
        ("coordinator_backup.json", COORDINATOR),
        ("state.json", STATES),
        ("zoh.save", "MARK-zoh"),
        ("external_converters/my.st", "MARK-code"),
    ];
    let files: Vec<_> = files.iter().map(|(n, c)| (name(n), c.as_bytes())).collect();
    let files: Vec<_> = files.iter().map(|(n, c)| (n.as_str(), *c)).collect();
    zip_of(&files)
}

#[track_caller]
fn is_withheld(path: &str, content: &[u8]) {
    let format = otc_formats::detect(path, content);
    assert_eq!(format.id, "zigbee2mqtt", "{path}");
    assert_eq!(format.class, ArtifactClass::SecurityMetadata);
    let reading = read(path, content);
    let expected = (
        "passwords.txt".into(),
        "holds passwords, content not shown\n".into(),
    );
    assert_eq!(texts(&reading), [expected], "{path}");
}

#[test]
fn a_backup_is_recognised_whatever_it_is_called() {
    for path in [
        "zigbee2mqtt.zip",
        "yedek.zip",
        "x/2026-12-29",
        "station.zef",
    ] {
        is_withheld(path, &data(""));
    }
    is_withheld("home.zip", &data("share/zigbee2mqtt/"));
    is_withheld("home.zip", &data("share\\zigbee2mqtt\\"));
    // As part of something larger only its name is listed.
    let outer = read("all.zip", zip_of(&[("z.zip", &data(""))]));
    assert_eq!(outer.texts.len(), 1);
    assert!(body(&outer, "contents.txt").starts_with("z.zip: "));
}

#[test]
fn single_files_are_recognised_by_their_content() {
    for (path, content) in [
        ("configuration.yaml", SETTINGS),
        ("configuration.yaml.bak", SETTINGS),
        ("ev.yml", SETTINGS),
        (
            "ev.yaml",
            "mqtt:\n  base_topic: ev\n  password: MARK-pass\n",
        ),
        ("ev.yaml", "frontend:\n  auth_token: MARK-token\n"),
        ("notlar.txt", "\"network_key\" : GENERATE"),
        ("secret.yaml", SECRET),
        ("database.db", DATABASE),
        ("database.db.backup", DATABASE),
        ("liste.scl", DATABASE),
        ("coordinator_backup.json", COORDINATOR),
        ("cubuk.json", COORDINATOR),
        ("state.json", STATES),
        ("durum.json", STATES),
        ("zoh.save", "MARK-zoh"),
    ] {
        is_withheld(path, content.as_bytes());
    }
    // The key stands behind a long list of devices.
    let names: String = (0..5000)
        .map(|i| format!("  '0x{i:016x}':\n    friendly_name: oda {i}\n"))
        .collect();
    let long = format!("devices:\n{names}{SETTINGS}");
    assert!(long.len() > 100_000);
    is_withheld("configuration.yaml", long.as_bytes());
}

/// An archive that lacks the settings is no backup, but its device list is still one.
#[test]
fn an_incomplete_or_damaged_archive_shows_no_secret() {
    let part = zip_of(&[("database.db", DATABASE.as_bytes()), ("a.txt", b"x")]);
    let whole = data("");
    for content in [
        &part[..],
        &whole[..whole.len() / 2],
        &whole[..whole.len() - 1],
    ] {
        let said = format!("{:?}", otc_formats::read("yedek.zip", content));
        assert!(!said.contains("MARK"), "{said}");
    }
}

#[test]
fn other_files_stay_readable() {
    let id = |path: &str, content: &str| otc_formats::detect(path, content.as_bytes()).id;
    assert_eq!(
        id("DB1.db", "DATA_BLOCK \"DB1\"\nBEGIN\nEND_DATA_BLOCK\n"),
        "db"
    );
    for (path, content) in [
        (
            "pump.yaml",
            "esphome:\n  name: pump\nmqtt:\n  broker: 10.0.0.5\n",
        ),
        ("list.json", r#"{"0x12": {"a": 1}}"#),
        ("list.json", r#"[{"id":1,"name":"pump"}]"#),
        // What our own driver writes next to the archive.
        (
            "zigbee2mqtt.txt",
            "[settings]\nadvanced.channel: 11\nmy.network_key: \"gizli\"\n",
        ),
    ] {
        assert_ne!(id(path, content), "zigbee2mqtt", "{path}");
    }
    let other = zip_of(&[
        ("a/configuration.yaml", b"homeassistant:\n"),
        ("b/database.db", b"x"),
    ]);
    assert_eq!(otc_formats::detect("ha.zip", &other).id, "zip");
}
