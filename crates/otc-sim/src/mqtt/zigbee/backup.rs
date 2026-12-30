//! The answer to the request for a backup, right and wrong.

use std::io::{Cursor, Write};

use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use zip::{ZipWriter, write::SimpleFileOptions};

use super::{ZIGBEE_SECRETS, ZigbeeState};

/// How the request ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZigbeeBackup {
    Whole,
    /// The stick cannot be read.
    NoStick,
    /// The copy of the stick is left over from last month.
    OldStick,
    /// It is left over from the stick before this one.
    OtherStick,
    Refused,
    /// The request is lost, as when the account may not write.
    Silent,
    /// Somebody else asked at the same moment.
    ForSomebodyElse,
    BrokenJson,
    CutText,
    CutZip,
    /// One byte in a file is wrong.
    Damaged,
    NoDeviceList,
    /// More than the broker takes, which then cuts the connection of the sender.
    TooLarge,
}

impl ZigbeeState {
    /// The folder `data` as Zigbee2MQTT packs it.
    fn archive(&self) -> Vec<u8> {
        let [
            key,
            user,
            password,
            token,
            extension,
            seed,
            link,
            green,
            pin,
            file,
        ] = ZIGBEE_SECRETS;
        let age = match self.backup {
            ZigbeeBackup::OldStick => 24 * 30,
            _ => 0,
        };
        let date = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(age);
        let stick = match self.backup {
            ZigbeeBackup::OtherStick => "00124b0099999999",
            _ => self.stick.trim_start_matches("0x"),
        };
        let coordinator = json!({
            "metadata": { "format": "zigpy/open-coordinator-backup", "version": 1,
                "source": "zigbee-herdsman@11.3.0", "internal": { "date": date.to_string() } },
            "stack_specific": { "zstack": { "tclk_seed": seed } },
            "coordinator_ieee": stick, "pan_id": "1a62",
            "network_key": { "key": key, "sequence_number": 0, "frame_counter": 81_231 },
            "devices": [{ "nwk_address": "522a", "ieee_address": "00158d0001020304",
                "link_key": { "key": link, "rx_counter": 0, "tx_counter": 7 } }],
        });
        let database: String = self
            .devices
            .iter()
            .zip(2..)
            .map(|(d, id)| json!({ "id": id, "type": d.kind, "ieeeAddr": d.ieee, "meta": {} }))
            .chain([
                json!({ "id": 99, "type": "GreenPower", "ieeeAddr": "0x0000000001719697",
                "meta": { "gpSecurityKey": green } }),
            ])
            .map(|line| format!("{line}\n"))
            .collect();
        let state = json!({ "0x00158d0001020304": { "contact": true, "pin_code": pin } });
        let settings = format!(
            "mqtt:\n  base_topic: zigbee2mqtt\n  server: mqtt://localhost:1883\n  user: {user}\n  password: '{password}'\n\
             frontend:\n  auth_token: {token}\nadvanced:\n  network_key: '{key}'\n  channel: 11\n\
             my_extension:\n  password: {extension}\n"
        );
        let mut files: Vec<(&str, Vec<u8>)> = vec![
            ("configuration.yaml", settings.into_bytes()),
            ("secret.yaml", format!("password: {file}\n").into_bytes()),
            ("state.json", state.to_string().into_bytes()),
        ];
        if self.backup != ZigbeeBackup::NoDeviceList {
            files.push(("database.db", database.into_bytes()));
        }
        if self.backup != ZigbeeBackup::NoStick {
            files.push((
                "coordinator_backup.json",
                coordinator.to_string().into_bytes(),
            ));
        }
        if self.backup == ZigbeeBackup::TooLarge {
            // Packing does not make a picture smaller.
            let noise = |x: &mut u32, _| {
                *x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                Some((*x >> 24) as u8)
            };
            files.push((
                "device_icons/big.png",
                (0..4 << 20).scan(1, noise).collect(),
            ));
        }
        let mut zip = pack(&files);
        match self.backup {
            ZigbeeBackup::CutZip => zip.truncate(zip.len() / 2),
            // Behind the header of the first file, in its content.
            ZigbeeBackup::Damaged => zip[100] ^= 1,
            _ => {}
        }
        zip
    }

    /// The archive and the message that carries it. `None` when nothing is answered.
    pub(super) fn answer(&self, request: &[u8]) -> Option<(Option<Vec<u8>>, Vec<u8>)> {
        let request: Value = serde_json::from_slice(request).unwrap_or_default();
        let mut answer = json!({ "data": {}, "status": "ok" });
        if let Some(id) = request.get("transaction") {
            answer["transaction"] = id.clone();
        }
        match self.backup {
            ZigbeeBackup::Silent => return None,
            ZigbeeBackup::Refused => {
                answer["status"] = "error".into();
                answer["error"] = "ENOSPC: no space left on device, write\u{1b}[31m".into();
                return Some((None, answer.to_string().into_bytes()));
            }
            ZigbeeBackup::ForSomebodyElse => answer["transaction"] = "0123456789abcdef".into(),
            _ => {}
        }
        let zip = self.archive();
        let mut text = STANDARD.encode(&zip);
        if self.backup == ZigbeeBackup::CutText {
            text.pop();
        }
        answer["data"]["zip"] = text.into();
        let mut message = answer.to_string().into_bytes();
        if self.backup == ZigbeeBackup::BrokenJson {
            message.pop();
        }
        Some((Some(zip), message))
    }
}

fn pack(files: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, content) in files {
        zip.start_file(*name, SimpleFileOptions::default())
            .expect("the name is short");
        zip.write_all(content).expect("memory takes everything");
    }
    zip.finish().expect("memory takes everything").into_inner()
}
