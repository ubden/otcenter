//! Files of Zigbee2MQTT. They are recognised only so that their content never becomes
//! readable text: settings, backups and even the device list hold the network key,
//! passwords or door codes.
//!
//! Layout after `docs/protokol/zigbee2mqtt.md`, chapter 8.

use std::{borrow::Cow, collections::HashSet, io::Cursor};

use zip::ZipArchive;

const COORDINATOR_FORMAT: &str = "zigpy/open-coordinator-backup";

/// A copy of the folder `data`, in whatever folder of the archive it lies.
pub(crate) fn is_backup(zip: &[u8]) -> bool {
    let Ok(archive) = ZipArchive::new(Cursor::new(zip)) else {
        return false;
    };
    let mut folders = HashSet::new();
    let (mut settings, mut devices) = (HashSet::new(), HashSet::new());
    for i in 0..archive.len() {
        let Ok(entry) = archive.by_index_data(i) else {
            continue;
        };
        let name = String::from_utf8_lossy(entry.name_raw()).replace('\\', "/");
        let (folder, file) = name.rsplit_once('/').unwrap_or(("", &name));
        match file {
            "configuration.yaml" => settings.insert(folder.to_owned()),
            "database.db" => devices.insert(folder.to_owned()),
            _ => continue,
        };
        folders.insert(folder.to_owned());
    }
    folders
        .iter()
        .any(|f| settings.contains(f) && devices.contains(f))
}

/// `head` is the start of the file, `whole` all of it.
pub(crate) fn is_secret(path: &str, head: &str, whole: impl FnOnce() -> String) -> bool {
    let file = path.rsplit(['/', '\\']).next().unwrap_or_default();
    let file = file.to_ascii_lowercase();
    if matches!(
        &*file,
        "coordinator_backup.json" | "secret.yaml" | "secrets.yaml" | "zoh.save"
    ) || head.contains(COORDINATOR_FORMAT)
        || head.lines().any(is_device)
        || is_states(head)
    {
        return true;
    }
    // Copies of the settings have all kinds of names, and the key may stand at the end.
    let is_yaml = file.contains(".yaml") || file.contains(".yml");
    let text = match is_yaml {
        true => Cow::Owned(whole()),
        false => Cow::Borrowed(head),
    };
    // A copy without the network key can still hold the password for the broker.
    let has = |key: &str| text.lines().any(|line| is_setting(line, key));
    has("network_key") || (is_yaml && (has("auth_token") || (has("mqtt") && has("base_topic"))))
}

/// A line of `database.db`.
fn is_device(line: &str) -> bool {
    line.starts_with(r#"{"id":"#)
        && (line.contains(r#""ieeeAddr":"0x"#) || line.contains(r#""gpSecurityKey""#))
}

/// `state.json`: the last values of every device, under its address.
fn is_states(head: &str) -> bool {
    let packed = head.chars().filter(|c| !c.is_whitespace());
    let start: String = packed.take(r#"{"0x0123456789abcdef":{"#.len()).collect();
    let address = start
        .strip_prefix(r#"{"0x"#)
        .and_then(|s| s.strip_suffix(r#"":{"#));
    address.is_some_and(|a| a.len() == 16 && a.bytes().all(|b| b.is_ascii_hexdigit()))
}

fn is_setting(line: &str, key: &str) -> bool {
    let setting = line.trim_start_matches([' ', '\t', '"', '\'', '{', '-']);
    let rest = setting.strip_prefix(key);
    rest.is_some_and(|r| r.trim_start_matches(['"', '\'', ' ']).starts_with(':'))
}
