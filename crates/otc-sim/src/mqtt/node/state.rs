//! What a virtual board is and says about itself.

use serde_json::{Map, Value, json};

use super::{
    image::NodeProgram,
    load::{LoadTrouble, NodeTrust},
};

#[derive(Debug, Clone, PartialEq)]
pub struct NodePin {
    pub address: String,
    /// `in`, `out` or `other`, as on the wire.
    pub direction: &'static str,
    pub value: Option<f64>,
    /// Unit of an analog value; `None` for a digital pin.
    pub analog: Option<&'static str>,
    pub function: &'static str,
    pub name: &'static str,
}

impl NodePin {
    pub fn digital(address: &str, direction: &'static str, on: bool, name: &'static str) -> Self {
        Self {
            address: address.into(),
            direction,
            value: Some(f64::from(on)),
            analog: None,
            function: "",
            name,
        }
    }

    pub fn analog(address: &str, unit: &'static str, value: f64, name: &'static str) -> Self {
        Self {
            value: Some(value),
            analog: Some(unit),
            ..Self::digital(address, "in", false, name)
        }
    }

    /// A pin without a value: a bus line or a switched-off input stage.
    pub fn silent(address: &str, direction: &'static str, function: &'static str) -> Self {
        Self {
            value: None,
            function,
            ..Self::digital(address, direction, false, "")
        }
    }

    pub(super) fn json(&self) -> Value {
        let mut o = Map::new();
        o.insert("a".into(), json!(self.address));
        o.insert("d".into(), json!(self.direction));
        if let Some(unit) = self.analog {
            o.insert("an".into(), json!(true));
            o.insert("u".into(), json!(unit));
        }
        if let Some(v) = self.value {
            // The contract writes whole numbers without a point.
            let v = if v.fract() == 0.0 {
                json!(v as i64)
            } else {
                json!(v)
            };
            o.insert("v".into(), v);
        }
        if !self.function.is_empty() {
            o.insert("f".into(), json!(self.function));
        }
        if !self.name.is_empty() {
            o.insert("n".into(), json!(self.name));
        }
        Value::Object(o)
    }
}

/// How a board breaks the contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NodeTrouble {
    #[default]
    None,
    /// Stays connected and says nothing more.
    Mute,
    /// Refuses the live request.
    Busy,
    /// Loses every second report of changes on the way.
    Loses,
    /// Sends broken JSON instead of its reports.
    Garbage,
    /// Sends 100 KB instead of its reports.
    Oversized,
    /// Speaks another version of the contract.
    Version2,
}

#[derive(Debug, Clone)]
pub struct NodeState {
    pub chip: &'static str,
    pub mac: &'static str,
    pub ip: &'static str,
    /// As major * 100 + minor; `None` when the board does not tell.
    pub revision: Option<u16>,
    pub project: String,
    pub version: String,
    /// 64 hexadecimal digits.
    pub elf: String,
    /// `None` on an ESP8266.
    pub slot: Option<&'static str>,
    pub confirmed: bool,
    pub returned: bool,
    /// Seconds since the start.
    pub up: u64,
    pub heap: u64,
    /// `None` when the chip cannot tell.
    pub heap_min: Option<u64>,
    pub block: Option<u64>,
    pub rssi: Option<i32>,
    pub reset: &'static str,
    pub crash: bool,
    pub pins: Vec<NodePin>,
    /// Changes its inputs by itself, for the demo plant.
    pub moving: bool,
    pub trouble: NodeTrouble,
    /// Without it the board refuses every job.
    pub trust: Option<NodeTrust>,
    /// How far its clock is ahead of ours in seconds; `None` before it knows the time.
    pub clock: Option<i64>,
    /// Bytes that are free for a new program.
    pub room: u64,
    /// `n` of the last job it accepted; the signatures for restart and confirmation name it.
    /// Survives a restart, as everything here does.
    pub taken: u64,
    /// The program to return to while the new one is not confirmed.
    pub previous: Option<NodeProgram>,
    pub loading: LoadTrouble,
}

impl NodeState {
    /// An ESP32-S3 on a filling station, with one pin of every kind.
    pub fn filling() -> Self {
        Self {
            chip: "esp32s3",
            mac: "34:85:18:00:11:22",
            ip: "10.0.4.17",
            revision: Some(2),
            project: "dolum-olcum".into(),
            version: "1.4.0".into(),
            elf: "3f".repeat(32),
            slot: Some("ota_0"),
            confirmed: true,
            returned: false,
            up: 86_400,
            heap: 182_000,
            heap_min: Some(141_000),
            block: Some(110_000),
            rssi: Some(-61),
            reset: "power_on",
            crash: false,
            pins: vec![
                NodePin::digital("GPIO4", "in", true, "Kapı"),
                NodePin::digital("GPIO5", "in", false, "Şişe sensörü"),
                NodePin::silent("GPIO21", "other", "I2C SDA"),
                NodePin::silent("GPIO22", "other", "I2C SCL"),
                NodePin::silent("GPIO27", "in", ""),
                NodePin::analog("GPIO34", "mV", 1650.0, "Basınç"),
                NodePin::digital("GPIO25", "out", false, "Vana"),
                NodePin::digital("mcp1.3", "out", true, "Lamba"),
            ],
            moving: false,
            trouble: NodeTrouble::None,
            trust: None,
            clock: Some(0),
            room: 0x1E_0000,
            taken: 0,
            previous: None,
            loading: LoadTrouble::None,
        }
    }

    /// An ESP8266: no program slots, no smallest heap.
    pub fn small() -> Self {
        Self {
            chip: "esp8266",
            mac: "5C:CF:7F:00:33:44",
            ip: "10.0.4.18",
            revision: None,
            project: "sicaklik".into(),
            slot: None,
            heap: 28_000,
            heap_min: None,
            block: None,
            room: 0x8_0000,
            pins: vec![NodePin::digital("GPIO4", "in", false, "Fan")],
            ..Self::filling()
        }
    }

    /// The board starts again after the supply voltage broke down.
    pub fn brown_out(&mut self) {
        (self.reset, self.up) = ("brownout", 40);
    }

    /// Everything is fine again.
    pub fn recover(&mut self) {
        (self.reset, self.up) = ("power_on", 86_400);
        (self.confirmed, self.returned, self.crash) = (true, false, false);
        self.previous = None;
        (self.trouble, self.loading) = (NodeTrouble::None, LoadTrouble::None);
    }

    /// Whether it can return to its old program by itself.
    pub fn can_return(&self) -> bool {
        self.slot.is_some()
    }

    pub(super) fn status(&self) -> Value {
        let mut v = json!({
            "v": self.contract(), "online": true, "chip": self.chip, "mac": self.mac,
            "ip": self.ip, "lib": "0.1.0", "project": self.project, "version": self.version,
            "elf": self.elf, "confirmed": self.confirmed, "returned": self.returned,
        });
        if let Some(slot) = self.slot {
            v["slot"] = json!(slot);
        }
        if let Some(revision) = self.revision {
            v["rev"] = json!(revision);
        }
        v
    }

    pub(super) fn health(&self) -> Value {
        let mut v = json!({
            "v": self.contract(), "up": self.up, "heap": self.heap, "reset": self.reset,
            "crash": self.crash,
        });
        if let Some(n) = self.heap_min {
            v["heap_min"] = json!(n);
        }
        if let Some(n) = self.block {
            v["block"] = json!(n);
        }
        if let Some(n) = self.rssi {
            v["rssi"] = json!(n);
        }
        v
    }

    pub(super) fn contract(&self) -> u8 {
        if self.trouble == NodeTrouble::Version2 {
            2
        } else {
            1
        }
    }

    pub(super) fn step(&mut self, beat: u64) {
        for (i, pin) in self.pins.iter_mut().enumerate() {
            match (pin.direction, pin.analog, pin.value) {
                ("in", Some(_), Some(_)) => {
                    // A slow triangle between 1500 and 1800.
                    let place = beat % 60;
                    pin.value = Some(1500.0 + 10.0 * place.min(60 - place) as f64);
                }
                (_, None, Some(_)) => {
                    pin.value = Some(f64::from(u8::from(
                        (beat / (i as u64 + 2)).is_multiple_of(2),
                    )));
                }
                _ => {}
            }
        }
    }
}
