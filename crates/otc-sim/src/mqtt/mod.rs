//! An MQTT broker and what is behind it: a board that speaks our own contract, one with
//! Tasmota, and an installation of Zigbee2MQTT with its devices. They meet over real TCP
//! connections, so a pulled plug, a will and a lost broker look the way they do in a plant.

mod broker;
mod node;
mod packet;
mod station;
mod tasmota;
mod zigbee;

pub use broker::{MqttBroker, Rules, Seen};
pub use node::{
    LoadTrouble, NodePace, NodePin, NodeProgram, NodeState, NodeTrouble, NodeTrust, VirtualNode,
    program_file,
};
pub use tasmota::{FULL_TOPIC, TasmotaState, TasmotaTrouble, VirtualTasmota, function};
pub use zigbee::{VirtualZigbee, ZIGBEE_SECRETS, ZigbeeBackup, ZigbeeMember, ZigbeeState};
