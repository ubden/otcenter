//! The readable form of an installation, for the history and for noticing changes.
//!
//! It is made from what Zigbee2MQTT publishes about itself and never from its backup, which
//! holds the network key and passwords. What moves by itself is left out: network
//! addresses, interviews, pairing, counters.

use std::fmt::Write;

use serde_json::Value;

use super::{super::text::clean, bridge::Bridge, member::Member, wire::Info};

/// Name and content of each part. `None` until both long messages have arrived.
pub fn pages(bridge: &Bridge) -> Option<[(&'static str, String); 3]> {
    let (info, members) = (bridge.info.as_ref()?, bridge.members.as_ref()?);
    let mut settings = Vec::new();
    for (name, value) in &info.settings {
        flatten(name.clone(), value, &mut settings);
    }
    let devices: Vec<String> = members.all.values().map(device).collect();
    Some([
        ("installation", installation(info)),
        ("settings", settings.concat()),
        ("devices", devices.concat()),
    ])
}

fn installation(info: &Info) -> String {
    let stick = &info.coordinator;
    let unknown = || "-".to_owned();
    format!(
        "version: {}\ncoordinator: {}\ncoordinator firmware: {}\ncoordinator address: {}\n",
        info.version,
        stick.kind,
        stick.revision.clone().unwrap_or_else(unknown),
        stick.ieee.clone().unwrap_or_else(unknown),
    )
}

/// One line per setting, such as `advanced.channel: 11`.
fn flatten(path: String, value: &Value, out: &mut Vec<String>) {
    match value {
        Value::Object(all) if !all.is_empty() => {
            for (name, value) in all {
                flatten(format!("{path}.{name}"), value, out);
            }
        }
        // Not cut to a length: a change at the end of a long list has to show.
        value => out.push(format!(
            "{}\n",
            clean(&format!("{path}: {value}"), usize::MAX)
        )),
    }
}

/// One line per device.
fn device(member: &Member) -> String {
    let mut line = format!("{}: {:?}", member.ieee, member.shown_name());
    for (name, value) in [
        ("maker", &member.maker),
        ("model", &member.model),
        ("software", &member.software),
    ] {
        if let Some(value) = value {
            // Writing to a String cannot fail.
            let _ = write!(line, ", {name} {value:?}");
        }
    }
    if member.disabled {
        line.push_str(", disabled");
    }
    line.push('\n');
    line
}

/// All parts as one page.
pub fn whole(pages: &[(&'static str, String)]) -> String {
    let parts = pages.iter().map(|(name, page)| format!("[{name}]\n{page}"));
    parts.collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_change_at_the_end_of_a_long_list_shows() {
        let page = |last: &str| {
            let mut list = vec!["0x00158d0001020304"; 200];
            list.push(last);
            let mut lines = Vec::new();
            flatten("passlist".into(), &json!(list), &mut lines);
            lines.concat()
        };
        assert_ne!(page("0x00158d00000000a1"), page("0x00158d00000000a2"));
        assert_eq!(page("a\n\u{202e}b").lines().count(), 1);
    }
}
