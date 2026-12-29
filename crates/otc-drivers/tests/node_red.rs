//! The Node-RED driver against the virtual runtime.

mod common;

#[path = "node_red/capture.rs"]
mod capture;
#[path = "node_red/guard.rs"]
mod guard;
#[path = "node_red/health.rs"]
mod health;
#[path = "node_red/hostile.rs"]
mod hostile;
#[path = "node_red/plant.rs"]
mod plant;
#[path = "node_red/sign_in.rs"]
mod sign_in;
#[path = "node_red/tls.rs"]
mod tls;
#[path = "node_red/writer.rs"]
mod writer;
