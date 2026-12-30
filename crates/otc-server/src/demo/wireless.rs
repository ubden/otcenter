//! The wireless sensors of the virtual plant: an installation of Zigbee2MQTT, the broker it
//! writes to and the devices behind it.

use std::{io, time::Duration};

use otc_sim::{
    Behavior,
    mqtt::{MqttBroker, Rules, VirtualZigbee, ZigbeeMember, ZigbeeState},
};
use serde_json::{Value, json};

use super::{
    DemoAction, Spec, first,
    station::{GADGET, Station},
};
use DemoAction::*;

/// Drivers of the installation and of what stands behind it.
pub const INSTALLATION: &str = "zigbee2mqtt";
pub const SENSOR: &str = "zigbee-device";

/// Names of the devices, in the plant as in Zigbee2MQTT.
pub const COLD_STORE: &str = "Soğuk depo";
pub const CABINET_DOOR: &str = "Pano kapısı";
pub const LEAK: &str = "Su sensörü";
pub const PLUG: &str = "Yazıcı prizi";

/// The address of each, which never changes.
const DEVICES: [(&str, &str); 4] = [
    (COLD_STORE, "0x00158d00045f1a2b"),
    (CABINET_DOOR, "0x00158d0003c2771e"),
    (LEAK, "0x7cb94c6a1b2e0000"),
    (PLUG, "0xa4c138f1d2036b5c"),
];

pub fn address(name: &str) -> &'static str {
    let found = DEVICES.iter().find(|(n, _)| *n == name);
    found.map_or("", |(_, address)| address)
}

struct Wireless {
    zigbee: VirtualZigbee,
    broker: MqttBroker,
}

pub async fn launch(spec: &Spec) -> io::Result<(Box<dyn Station>, u16)> {
    let broker = first(spec.host, 1883, |a| MqttBroker::start(a, Rules::default())).await?;
    let zigbee = VirtualZigbee::start(broker.addr, "zigbee2mqtt", None, installation());
    let port = broker.addr.port();
    Ok((Box::new(Wireless { zigbee, broker }), port))
}

fn installation() -> ZigbeeState {
    let number = |name: &str, label: &str, unit: &str| {
        json!({ "type": "numeric", "name": name, "label": label, "property": name, "access": 1,
            "unit": unit })
    };
    let quality = || number("linkquality", "Linkquality", "lqi");
    let values = |of: Value| of.as_object().cloned().unwrap_or_default();

    let mut store = ZigbeeMember::temperature(address(COLD_STORE), COLD_STORE);
    (store.maker, store.model) = ("Aqara", "WSDCGQ11LM");
    store.description = "Temperature and humidity sensor".into();
    store.exposes = json!([
        number("battery", "Battery", "%"),
        number("temperature", "Temperature", "°C"),
        number("humidity", "Humidity", "%"),
        number("pressure", "Pressure", "hPa"),
        quality(),
    ]);
    store.values = values(json!({ "battery": 83, "temperature": 4.3, "humidity": 71.5,
        "pressure": 1012.4, "linkquality": 112 }));

    let door = ZigbeeMember::contact(address(CABINET_DOOR), CABINET_DOOR);

    let mut leak = ZigbeeMember::leak(address(LEAK), LEAK);
    (leak.maker, leak.model) = ("SONOFF", "SNZB-05P");
    leak.description = "Zigbee water sensor".into();
    leak.exposes = json!([
        number("battery", "Battery", "%"),
        { "type": "binary", "name": "water_leak", "label": "Water leak", "property": "water_leak",
            "access": 1, "value_on": true, "value_off": false },
        quality(),
    ]);
    leak.values = values(json!({ "battery": 100, "water_leak": false, "linkquality": 87 }));

    let mut plug = ZigbeeMember::plug(address(PLUG), PLUG);
    (plug.maker, plug.model) = ("Nous", "A1Z");
    plug.description = "Smart plug (with power monitoring)".into();
    plug.values = values(
        json!({ "state": "ON", "power": 38, "current": 0.17, "voltage": 230,
        "energy": 128.4, "child_lock": "UNLOCK", "linkquality": 160 }),
    );

    let mut state = ZigbeeState {
        devices: vec![store, door, leak, plug],
        // Every ten minutes in a real one, and until the first nothing proves that it runs.
        health_every: Some(Duration::from_secs(8)),
        ..ZigbeeState::plant()
    };
    // Each has already spoken once, as after a day of work.
    for (name, _) in DEVICES {
        state.hear(name, json!({}));
    }
    state
}

impl Station for Wireless {
    fn behave(&self, behavior: Behavior) {
        if behavior == Behavior::Normal {
            return self.broker.set_behavior(behavior);
        }
        self.broker.set_behavior(Behavior::Refusing);
        self.broker.cut_connections();
    }

    fn actions(&self) -> &'static [DemoAction] {
        GADGET
    }

    fn act(&self, action: DemoAction) {
        self.zigbee.set(|z| match action {
            Fault => z.hear(LEAK, json!({ "water_leak": true })),
            Clear => z.hear(LEAK, json!({ "water_leak": false })),
            // Somebody moves the network to another channel.
            _ => {
                let channel = &mut z.config["advanced"]["channel"];
                *channel = if *channel == 11 { 15 } else { 11 }.into();
            }
        });
    }

    /// Sensors speak now and then: the cold store twice a minute, the plug every five seconds,
    /// and the door of the cabinet stands open for a quarter of a minute every two minutes.
    /// The door and the water sensor also repeat what they said, sooner than real ones do.
    fn turn(&self, step: u32) {
        let slow = f64::from(step % 720) / 720.0 * std::f64::consts::TAU;
        let tenth = |x: f64| (x * 10.0).round() / 10.0;
        match step % 240 {
            100 => self.hear(CABINET_DOOR, json!({ "contact": false })),
            130 => self.hear(CABINET_DOOR, json!({ "contact": true })),
            n if n % 60 == 5 => self.hear(
                COLD_STORE,
                json!({ "temperature": tenth(4.4 + 0.9 * slow.sin()),
                    "humidity": tenth(71.0 - 3.0 * slow.sin()) }),
            ),
            n if n % 60 == 15 => self.hear(LEAK, json!({})),
            n if n % 60 == 25 => self.hear(CABINET_DOOR, json!({})),
            // The printer warms up for each label.
            n if n % 10 == 0 => {
                let power = if n % 40 == 0 { 212.0 } else { 38.0 };
                let current = (power / 230.0 * 100.0_f64).round() / 100.0;
                self.hear(PLUG, json!({ "power": power, "current": current }));
            }
            _ => {}
        }
    }
}

impl Wireless {
    fn hear(&self, name: &str, values: Value) {
        self.zigbee.set(|z| z.hear(name, values));
    }
}
