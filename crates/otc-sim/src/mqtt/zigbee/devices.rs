//! Zigbee devices as Zigbee2MQTT describes them in `bridge/devices`.

use serde_json::{Map, Value, json};

#[derive(Debug, Clone)]
pub struct ZigbeeMember {
    pub ieee: String,
    pub name: String,
    /// `EndDevice` or `Router`.
    pub kind: &'static str,
    pub maker: &'static str,
    pub model: &'static str,
    pub description: String,
    pub power: &'static str,
    pub software: &'static str,
    pub network_address: u16,
    /// Without a definition Zigbee2MQTT knows nothing about the values.
    pub supported: bool,
    pub disabled: bool,
    /// `PENDING`, `IN_PROGRESS`, `SUCCESSFUL` or `FAILED`.
    pub interview: &'static str,
    pub exposes: Value,
    /// Last known values, all of them sent with every message.
    pub values: Map<String, Value>,
    /// Whether Zigbee2MQTT can reach it.
    pub online: bool,
    pub retain: bool,
    /// Everything it has sent since Zigbee2MQTT started.
    pub messages: u64,
    /// Those that carried values.
    pub(super) reports: u64,
    /// When it last spoke.
    pub seen: Option<jiff::Timestamp>,
}

fn numeric(name: &str, label: &str, unit: &str) -> Value {
    json!({ "type": "numeric", "name": name, "label": label, "property": name, "access": 1, "unit": unit })
}

fn binary(name: &str, label: &str) -> Value {
    json!({ "type": "binary", "name": name, "label": label, "property": name, "access": 1,
        "value_on": true, "value_off": false })
}

fn state(channel: Option<&str>) -> Value {
    let property = channel.map_or("state".into(), |c| format!("state_{c}"));
    let mut feature = json!({ "type": "binary", "name": "state", "label": "State", "property": property,
        "access": 7, "value_on": "ON", "value_off": "OFF", "value_toggle": "TOGGLE" });
    let mut switch = json!({ "type": "switch" });
    if let Some(channel) = channel {
        feature["endpoint"] = channel.into();
        switch["endpoint"] = channel.into();
    }
    switch["features"] = json!([feature]);
    switch
}

fn battery() -> Value {
    let mut battery = numeric("battery", "Battery", "%");
    battery["category"] = "diagnostic".into();
    battery
}

fn quality() -> Value {
    numeric("linkquality", "Linkquality", "lqi")
}

fn values(of: Value) -> Map<String, Value> {
    of.as_object().cloned().unwrap_or_default()
}

impl ZigbeeMember {
    /// Aqara door sensor. A closed contact is `true`, although its "on" value is `false`.
    pub fn contact(ieee: &str, name: &str) -> Self {
        let mut contact = binary("contact", "Contact");
        contact["value_on"] = false.into();
        contact["value_off"] = true.into();
        Self {
            ieee: ieee.into(),
            name: name.into(),
            kind: "EndDevice",
            maker: "Aqara",
            model: "MCCGQ11LM",
            description: "Door and window sensor".into(),
            power: "Battery",
            software: "3000-0001",
            network_address: 21034,
            supported: true,
            disabled: false,
            interview: "SUCCESSFUL",
            exposes: json!([
                battery(),
                contact,
                numeric("voltage", "Voltage", "mV"),
                quality()
            ]),
            values: values(
                json!({ "battery": 87, "contact": true, "voltage": 2985, "linkquality": 112 }),
            ),
            online: true,
            retain: false,
            messages: 0,
            reports: 0,
            seen: None,
        }
    }

    pub fn temperature(ieee: &str, name: &str) -> Self {
        Self {
            maker: "SONOFF",
            model: "SNZB-02",
            description: "Temperature and humidity sensor".into(),
            software: "",
            exposes: json!([
                battery(),
                numeric("temperature", "Temperature", "°C"),
                numeric("humidity", "Humidity", "%"),
                quality()
            ]),
            values: values(
                json!({ "battery": 74, "temperature": 21.4, "humidity": 48.2, "linkquality": 90 }),
            ),
            ..Self::contact(ieee, name)
        }
    }

    pub fn leak(ieee: &str, name: &str) -> Self {
        Self {
            maker: "Tuya",
            model: "TS0207",
            description: "Water leak detector".into(),
            exposes: json!([
                binary("water_leak", "Water leak"),
                binary("tamper", "Tamper"),
                binary("battery_low", "Battery low"),
                quality()
            ]),
            values: values(
                json!({ "water_leak": false, "tamper": false, "battery_low": false, "linkquality": 61 }),
            ),
            ..Self::contact(ieee, name)
        }
    }

    pub fn motion(ieee: &str, name: &str) -> Self {
        Self {
            maker: "Philips",
            model: "9290012607",
            description: "Motion sensor".into(),
            exposes: json!([
                binary("occupancy", "Occupancy"),
                numeric("illuminance", "Illuminance", "lx"),
                battery(),
                quality()
            ]),
            values: values(
                json!({ "occupancy": false, "illuminance": 35, "battery": 100, "linkquality": 134 }),
            ),
            ..Self::contact(ieee, name)
        }
    }

    pub fn plug(ieee: &str, name: &str) -> Self {
        let mut lock = binary("child_lock", "Child lock");
        lock["access"] = 7.into();
        lock["category"] = "config".into();
        Self {
            kind: "Router",
            maker: "Tuya",
            model: "TS011F_plug_1",
            description: "Smart plug with power monitoring".into(),
            power: "Mains (single phase)",
            exposes: json!([
                state(None),
                numeric("power", "Power", "W"),
                numeric("current", "Current", "A"),
                numeric("voltage", "Voltage", "V"),
                numeric("energy", "Energy", "kWh"),
                lock,
                quality()
            ]),
            values: values(
                json!({ "state": "ON", "power": 412.0, "current": 1.83, "voltage": 229,
                "energy": 96.4, "child_lock": "UNLOCK", "linkquality": 160 }),
            ),
            ..Self::contact(ieee, name)
        }
    }

    pub fn relay(ieee: &str, name: &str) -> Self {
        Self {
            kind: "Router",
            maker: "Aqara",
            model: "LLKZMK11LM",
            description: "Dual relay module".into(),
            power: "Mains (single phase)",
            exposes: json!([
                state(Some("l1")),
                state(Some("l2")),
                { "type": "enum", "name": "power_on_behavior", "label": "Power-on behavior",
                    "property": "power_on_behavior", "access": 7, "values": ["off", "on"], "category": "config" },
                { "type": "enum", "name": "action", "label": "Action", "property": "action",
                    "access": 1, "values": ["single", "double"], "category": "diagnostic" },
                quality()
            ]),
            values: values(
                json!({ "state_l1": "ON", "state_l2": "OFF", "power_on_behavior": "off",
                "action": "", "linkquality": 143 }),
            ),
            ..Self::contact(ieee, name)
        }
    }

    /// Passes on the messages of others and has no values of its own.
    pub fn router(ieee: &str, name: &str) -> Self {
        Self {
            kind: "Router",
            maker: "SONOFF",
            model: "ZBDongle-E_router",
            description: "Router".into(),
            power: "DC Source",
            exposes: json!([quality()]),
            values: values(json!({ "linkquality": 201 })),
            ..Self::contact(ieee, name)
        }
    }

    /// Has the address for a name, as every device after pairing.
    pub fn unsupported(ieee: &str) -> Self {
        Self {
            maker: "_TZE200_abcdefgh",
            model: "TS0601",
            description: String::new(),
            supported: false,
            exposes: json!([]),
            values: values(json!({ "linkquality": 40 })),
            ..Self::contact(ieee, ieee)
        }
    }

    pub(super) fn entry(&self) -> Value {
        let definition = self.supported.then(|| {
            json!({ "source": "native", "vendor": self.maker, "model": self.model,
                "description": self.description, "supports_ota": false, "options": [],
                "exposes": self.exposes })
        });
        json!({
            "ieee_address": self.ieee, "type": self.kind, "network_address": self.network_address,
            "friendly_name": self.name, "supported": self.supported, "disabled": self.disabled,
            "manufacturer": self.maker, "model_id": self.model, "power_source": self.power,
            "software_build_id": Some(self.software).filter(|s| !s.is_empty()),
            "date_code": "20161128", "interview_state": self.interview,
            "interviewing": self.interview == "IN_PROGRESS",
            "interview_completed": self.interview == "SUCCESSFUL",
            "definition": definition,
            "endpoints": { "1": { "bindings": [], "configured_reportings": [], "scenes": [],
                "clusters": { "input": ["genBasic"], "output": [] } } },
        })
    }
}
