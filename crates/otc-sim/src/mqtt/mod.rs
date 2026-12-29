//! An MQTT broker and the boards behind it: one that speaks our own contract and one
//! with Tasmota. They meet over real TCP connections, so a pulled plug, a will and a
//! lost broker look the way they do in a plant.

mod broker;
mod node;
mod packet;
mod station;
mod tasmota;

pub use broker::{MqttBroker, Rules, Seen};
pub use node::{
    LoadTrouble, NodePace, NodePin, NodeProgram, NodeState, NodeTrouble, NodeTrust, VirtualNode,
    program_file,
};
pub use tasmota::{FULL_TOPIC, TasmotaState, TasmotaTrouble, VirtualTasmota, function};
