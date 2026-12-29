//! What a device can be set up again from: settings, scripts and schedules. The files go
//! into git, so passwords are taken out, and a file that still seems to hold one is left
//! out and named.

use std::{
    collections::{BTreeMap, HashSet},
    time::Duration,
};

use otc_core::{Artifact, ArtifactClass, DriverError, DriverResult, Progress, Text};
use serde_json::{Map, Value, json};
use tokio::time::timeout;

use super::{
    link::{Link, foreign},
    permit::{CODE, CONFIG, SCHEDULES, SCRIPTS},
};
use crate::{
    boards::{some_of, text::clean},
    // Written for the files of a Raspberry Pi; the content is judged in the same way.
    raspberry::secrets,
};

const MAX_SCRIPTS: usize = 32;
const MAX_CODE: usize = 256 * 1024;
/// The vendor's own tool moves scripts in pieces of 1024 bytes.
const PIECE: usize = 1024;
/// Questions for the code of all scripts together, so a device cannot keep us busy with
/// crumbs.
const MAX_PIECES: usize = 1024;
/// The whole backup gets this many times the time of one answer.
const PATIENCE: u32 = 100;

/// Settings that hold a password, a key or a door code.
const SECRETS: [&str; 10] = [
    "pass", "password", "passwd", "psk", "key", "pin_code", "secret", "token", "ha1", "auth",
];
/// Present state of an output between its settings in the first generation. It would make
/// every backup look like a change.
const STATE: [&str; 21] = [
    "ison",
    "has_timer",
    "timer_started",
    "timer_duration",
    "timer_remaining",
    "overpower",
    "is_valid",
    "state",
    "source",
    "stop_reason",
    "last_direction",
    "current_pos",
    "calibrating",
    "brightness",
    "red",
    "green",
    "blue",
    "white",
    "gain",
    "temp",
    "effect",
];

pub struct Program {
    pub files: Vec<Artifact>,
    /// Hashes of all files, also of those left out: a change in them has to be noticed.
    pub hashes: BTreeMap<String, String>,
    pub missing: Vec<Text>,
}

/// `wait` is the time for one answer.
pub async fn read(
    link: &Link<'_>,
    generation: u8,
    wait: Duration,
    progress: &Progress,
) -> DriverResult<Program> {
    timeout(wait * PATIENCE, collect(link, generation, progress))
        .await
        .map_err(|_| DriverError::Timeout)?
}

async fn collect(link: &Link<'_>, generation: u8, progress: &Progress) -> DriverResult<Program> {
    let mut files = Vec::new();
    if generation < 2 {
        let mut settings = link.page("/settings").await?;
        remove(&mut settings, &|key| SECRETS.contains(&key));
        remove_state(&mut settings);
        files.push(json_file("settings.json", &settings)?);
        progress.step(1, 1, "settings.json");
    } else {
        let is_secret = |key: &str| SECRETS.contains(&key);
        let mut config = link.call(CONFIG, Value::Null).await?.ok_or_else(foreign)?;
        remove(&mut config, &is_secret);
        files.push(json_file("config.json", &config)?);

        let schedules = link.call(SCHEDULES, Value::Null).await?;
        if let Some(jobs) = schedules.and_then(|mut s| s.get_mut("jobs").map(Value::take)) {
            files.push(json_file("schedules.json", &jobs)?);
        }
        let scripts = link.call(SCRIPTS, Value::Null).await?;
        let scripts = scripts.and_then(|mut s| s.get_mut("scripts").map(Value::take));
        if let Some(Value::Array(mut scripts)) = scripts {
            if scripts.len() > MAX_SCRIPTS {
                return Err(DriverError::protocol("the device names too many scripts"));
            }
            let mut ids = HashSet::new();
            let mut pieces = MAX_PIECES;
            let total = scripts.len() as u32 + 1;
            for (done, script) in (1..).zip(&mut scripts) {
                let id = script["id"].as_u64().ok_or_else(foreign)?;
                if !ids.insert(id) {
                    return Err(DriverError::protocol("two scripts have the same number"));
                }
                let path = format!("scripts/{id}.js");
                progress.step(done, total, &path);
                let code = code(link, id, &mut pieces).await?;
                files.push(Artifact::new(path, ArtifactClass::SourceExport, code));
                // Whether it runs right now is no setting.
                if let Some(script) = script.as_object_mut() {
                    script.remove("running");
                }
            }
            files.push(json_file("scripts.json", &Value::Array(scripts))?);
        }
    }
    files.sort_by(|a, b| a.path.cmp(&b.path));
    let hashes = files.iter().map(|f| (f.path.clone(), f.sha256()));
    let hashes = hashes.collect();
    let mut missing = left_out(generation);
    let (suspects, files): (Vec<_>, Vec<_>) = files
        .into_iter()
        .partition(|f| secrets::holds_secret(&f.path, &f.bytes));
    if !suspects.is_empty() {
        let names: Vec<&str> = suspects.iter().map(|f| f.path.as_str()).collect();
        let names = some_of(&names);
        missing.push(Text::new(
            format!("İçinde parola olabileceği için alınmayan dosyalar: {names}. Bunları elle ve güvenli bir yerde saklayın."),
            format!("Files left out because they may contain a password: {names}. Keep them by hand in a safe place."),
        ));
    }
    Ok(Program {
        files,
        hashes,
        missing,
    })
}

fn left_out(generation: u8) -> Vec<Text> {
    let mut missing = vec![Text::new(
        "Parolalar: Wi-Fi, MQTT ve web sayfası parolaları yedekte yoktur.",
        "Passwords: those of Wi-Fi, MQTT and the web page are not in the backup.",
    )];
    if generation < 2 {
        missing.push(Text::new(
            "Eylemler (Actions) ve cihazın yazılımı.",
            "Actions and the firmware of the device.",
        ));
    } else {
        missing.push(Text::new(
            "Webhook'lar, KVS değerleri, sonradan eklenen bileşenler ve cihazın yazılımı.",
            "Webhooks, KVS values, components added later and the firmware of the device.",
        ));
    }
    missing
}

/// Code of one script, piece by piece. The device counts bytes, so a piece can end in the
/// middle of a letter; then a slightly shorter one is asked for.
async fn code(link: &Link<'_>, id: u64, pieces: &mut usize) -> DriverResult<Vec<u8>> {
    let endless = || DriverError::protocol("a script without an end");
    let mut code: Vec<u8> = Vec::new();
    loop {
        let mut cut = 0;
        let piece = loop {
            *pieces = pieces.checked_sub(1).ok_or_else(endless)?;
            let params = json!({"id": id, "offset": code.len(), "len": PIECE - cut});
            match link.call(CODE, params).await {
                Err(DriverError::Protocol(_)) if cut < 3 => cut += 1,
                other => break other?.ok_or_else(foreign)?,
            }
        };
        let data = piece["data"].as_str().ok_or_else(foreign)?;
        let left = piece["left"].as_u64().ok_or_else(foreign)?;
        if data.len() > PIECE - cut {
            return Err(DriverError::protocol("more of a script than asked for"));
        }
        code.extend_from_slice(data.as_bytes());
        if left == 0 {
            return Ok(code);
        }
        if data.is_empty() || code.len() > MAX_CODE {
            return Err(endless());
        }
    }
}

/// Settings of the same name stay: `brightness` of the night mode, and `power` of a relay,
/// which is a number that somebody typed in.
fn remove_state(settings: &mut Value) {
    let Some(settings) = settings.as_object_mut() else {
        return;
    };
    settings.retain(|key, _| !matches!(key.as_str(), "time" | "unixtime"));
    if let Some(cloud) = settings.get_mut("cloud").and_then(Value::as_object_mut) {
        cloud.remove("connected");
    }
    for row in ["relays", "rollers", "lights"] {
        let list = settings.get_mut(row).and_then(Value::as_array_mut);
        let outputs = list.into_iter().flatten().filter_map(Value::as_object_mut);
        for output in outputs {
            output.retain(|key, _| {
                let is_measured = key == "power" && row != "relays";
                !is_measured && !STATE.contains(&key.as_str())
            });
        }
    }
}

/// Takes fields out by name, wherever they are.
fn remove(value: &mut Value, unwanted: &dyn Fn(&str) -> bool) {
    match value {
        Value::Object(map) => {
            map.retain(|key, _| !unwanted(key));
            map.values_mut().for_each(|v| remove(v, unwanted));
        }
        Value::Array(list) => list.iter_mut().for_each(|v| remove(v, unwanted)),
        _ => {}
    }
}

fn json_file(path: &str, content: &Value) -> DriverResult<Artifact> {
    let mut bytes =
        serde_json::to_vec_pretty(&sorted(content)).map_err(|e| DriverError::Io(e.to_string()))?;
    bytes.push(b'\n');
    Ok(Artifact::new(path, ArtifactClass::Configuration, bytes))
}

/// The order of fields is up to the device and must not look like a change.
fn sorted(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let fields = keys.into_iter().map(|k| (clean(k, 200), sorted(&map[k])));
            Value::Object(fields.collect::<Map<_, _>>())
        }
        Value::Array(list) => list.iter().map(sorted).collect(),
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passwords_are_taken_out_at_every_depth() {
        let mut value = json!({
            "wifi": {"ap": {"ssid": "a", "pass": "x"}, "sta": [{"key": "y", "ssid": "b"}]},
            "pin_code": "1234", "name": "Pompa",
        });
        remove(&mut value, &|key| SECRETS.contains(&key));
        assert_eq!(
            value,
            json!({"wifi": {"ap": {"ssid": "a"}, "sta": [{"ssid": "b"}]}, "name": "Pompa"})
        );
    }

    /// Field names from the documentation of Shelly 1, 2.5, Dimmer and TRV.
    #[test]
    fn state_is_taken_out_and_settings_of_the_same_name_stay() {
        let night = json!({"enabled": true, "start_time": "22:00", "brightness": 20});
        let mut value = json!({
            "time": "16:40", "unixtime": 5, "name": "Depo",
            "cloud": {"enabled": true, "connected": true},
            "relays": [{"name": "Pompa", "ison": true, "has_timer": false, "overpower": false,
                "power": 60, "schedule_rules": []}],
            "rollers": [{"maxtime": 20, "state": "open", "power": 12.5, "is_valid": true}],
            "lights": [{"ison": true, "brightness": 90, "red": 1, "night_mode": night}],
            "night_mode": night, "warm_up": {"enabled": 1, "brightness": 40, "time": 20},
            "display": {"brightness": 7},
        });
        remove_state(&mut value);
        assert_eq!(
            value,
            json!({
                "name": "Depo", "cloud": {"enabled": true},
                "relays": [{"name": "Pompa", "power": 60, "schedule_rules": []}],
                "rollers": [{"maxtime": 20}],
                "lights": [{"night_mode": night}],
                "night_mode": night, "warm_up": {"enabled": 1, "brightness": 40, "time": 20},
                "display": {"brightness": 7},
            })
        );
        for mut odd in [
            json!(null),
            json!({"relays": 5, "lights": [1], "cloud": []}),
        ] {
            remove_state(&mut odd);
        }
    }

    #[test]
    fn code_and_settings_with_a_password_are_noticed() {
        for (path, text) in [
            ("scripts/1.js", "let password = \"kazan77\";"),
            (
                "scripts/1.js",
                "Shelly.call('HTTP.GET', {url: 'http://a:kazan77@10.0.0.4/'});",
            ),
            (
                "scripts/1.js",
                "let cfg = { token: \"a8f5f167f44f4964e6c998dee827110c\" };",
            ),
            (
                "schedules.json",
                "\"url\": \"http://admin:kazan77@10.0.0.4/x\"",
            ),
        ] {
            assert!(secrets::holds_secret(path, text.as_bytes()), "{text}");
        }
        let fine = "// password is asked elsewhere\nprint(\"token expired\");";
        assert!(!secrets::holds_secret("scripts/1.js", fine.as_bytes()));
    }
}
