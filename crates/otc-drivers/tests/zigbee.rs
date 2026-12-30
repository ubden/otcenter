//! The Zigbee drivers against the broker and the virtual Zigbee2MQTT of `otc-sim`.

#[path = "zigbee/backup.rs"]
mod backup;
#[path = "zigbee/device.rs"]
mod device;
#[path = "zigbee/guard.rs"]
mod guard;
#[path = "zigbee/hostile.rs"]
mod hostile;
#[path = "zigbee/installation.rs"]
mod installation;
#[path = "zigbee/network.rs"]
mod network;
// Shared with the tests of the boards, which need more of it.
#[allow(dead_code)]
#[path = "mqtt/plant.rs"]
mod plant;
#[path = "zigbee/search.rs"]
mod search;
