//! What the runtime answers, as far as the driver uses it. Unknown fields are ignored.

use serde::Deserialize;

use super::permit::Node;

/// `GET /auth/login`. Empty when nobody has to sign in, and also when only fixed tokens
/// are set up.
#[derive(Deserialize)]
pub struct Login {
    #[serde(rename = "type")]
    pub kind: Option<String>,
}

/// `GET /settings`.
#[derive(Clone, Deserialize)]
pub struct About {
    pub version: String,
    /// Every version sends it, so another device with a "version" is not taken for Node-RED.
    #[serde(rename = "httpNodeRoot")]
    _node_root: serde::de::IgnoredAny,
    /// Missing when the runtime knows no users at all.
    pub user: Option<User>,
    /// Only while the version control of Node-RED itself is in use.
    pub project: Option<Project>,
}

impl About {
    /// Node-RED does not refuse a token it no longer knows when strangers have rights as
    /// well: it answers as if there were none.
    pub fn is_of_a_stranger(&self) -> bool {
        self.user.as_ref().is_some_and(|u| u.anonymous)
    }
}

#[derive(Clone, Deserialize)]
pub struct User {
    #[serde(default)]
    pub anonymous: bool,
    #[serde(default)]
    pub permissions: Permissions,
}

#[derive(Clone, Deserialize)]
#[serde(untagged)]
pub enum Permissions {
    One(String),
    Many(Vec<String>),
}

impl Default for Permissions {
    fn default() -> Self {
        Self::Many(Vec::new())
    }
}

impl Permissions {
    /// `read`, `*.read` and `flows.read` only show something. All others, such as `*` or
    /// `flows.write`, change something.
    pub fn allow_changes(&self) -> bool {
        let list = match self {
            Self::One(one) => std::slice::from_ref(one),
            Self::Many(many) => many,
        };
        list.iter()
            .any(|p| !p.is_empty() && p != "read" && !p.ends_with(".read"))
    }
}

#[derive(Clone, Deserialize)]
pub struct Project {
    pub name: Option<String>,
}

/// `POST /auth/token`.
#[derive(Deserialize)]
pub struct Token {
    pub access_token: String,
    /// Seconds. Missing for a fixed token.
    pub expires_in: Option<u64>,
}

/// `GET /flows` in its second version.
#[derive(Deserialize)]
pub struct Flows {
    pub rev: String,
    pub flows: Vec<Node>,
}

#[derive(Deserialize)]
pub struct Revision {
    pub rev: String,
}

#[derive(Deserialize)]
pub struct FlowState {
    pub state: Run,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Run {
    Start,
    Stop,
    /// Started with `--safe`: the program is loaded but nothing runs.
    Safe,
}

/// An entry of `GET /nodes` or `GET /plugins`: one file of a module, with the node types
/// it offers.
#[derive(Deserialize)]
pub struct NodeSet {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub module: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub types: Vec<String>,
    #[serde(default)]
    pub enabled: bool,
    /// Why it did not load.
    pub err: Option<serde_json::Value>,
}

impl NodeSet {
    pub fn is_usable(&self) -> bool {
        self.enabled && self.err.is_none()
    }
}

/// `GET /diagnostics`.
#[derive(Deserialize)]
pub struct Diagnostics {
    pub nodejs: NodeJs,
    pub os: Os,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeJs {
    /// Such as `v24.24.0`.
    #[serde(default)]
    pub version: String,
    pub memory_usage: Option<MemoryUsage>,
}

#[derive(Deserialize)]
pub struct MemoryUsage {
    /// Bytes of the whole process.
    pub rss: Option<f64>,
}

#[derive(Deserialize)]
pub struct Os {
    pub totalmem: Option<f64>,
    pub freemem: Option<f64>,
    pub uptime: Option<f64>,
    pub arch: Option<String>,
    pub platform: Option<String>,
    #[serde(rename = "type")]
    pub system: Option<String>,
    pub release: Option<String>,
    /// Over 1, 5 and 15 minutes.
    #[serde(default)]
    pub loadavg: Vec<f64>,
}
