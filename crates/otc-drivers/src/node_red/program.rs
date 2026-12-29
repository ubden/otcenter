//! The program: which node types it needs, which modules offer them, and what of it may
//! be stored.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{answer::NodeSet, permit::Node, text::clean};

pub const FLOWS: &str = "flows.json";
pub const MODULES: &str = "modules.json";
const MODULES_FORMAT: &str = "node-red-modules";

pub fn text<'n>(node: &'n Node, key: &str) -> &'n str {
    node.get(key).and_then(Value::as_str).unwrap_or_default()
}

/// Node types that nothing on this runtime offers. With a single one of them Node-RED
/// starts no flow at all, not even the others, and still says "start". Nodes that are
/// switched off count as well.
pub fn missing_types(flows: &[Node], sets: &[NodeSet]) -> Vec<String> {
    let usable = sets.iter().filter(|s| s.is_usable());
    let offered: BTreeSet<&str> = usable.flat_map(|s| &s.types).map(String::as_str).collect();
    let subflows = flows.iter().filter(|n| text(n, "type") == "subflow");
    let subflows: BTreeSet<&str> = subflows.map(|n| text(n, "id")).collect();
    let is_there = |kind: &str| match kind.strip_prefix("subflow:") {
        Some(id) => subflows.contains(id),
        None => matches!(kind, "tab" | "subflow" | "group") || offered.contains(kind),
    };
    let needed: BTreeSet<&str> = flows.iter().map(|n| text(n, "type")).collect();
    let missing = needed.into_iter().filter(|kind| !is_there(kind));
    missing.map(|kind| clean(kind, 60)).collect()
}

/// The installed modules, in a form of our own that stays the same as long as they do.
#[derive(Serialize, Deserialize)]
pub struct ModuleList {
    format: String,
    modules: Vec<Module>,
}

#[derive(Default, Serialize, Deserialize)]
struct Module {
    name: String,
    version: String,
    types: BTreeSet<String>,
    /// Parts that are switched off or did not load.
    unusable: BTreeSet<String>,
}

impl ModuleList {
    pub fn of(sets: Vec<NodeSet>) -> Self {
        let mut modules: BTreeMap<String, Module> = BTreeMap::new();
        for set in sets {
            let module = modules.entry(set.module.clone()).or_default();
            if !set.is_usable() {
                module.unusable.insert(set.name);
            }
            module.name = set.module;
            module.version = set.version;
            module.types.extend(set.types);
        }
        Self {
            format: MODULES_FORMAT.into(),
            modules: modules.into_values().collect(),
        }
    }

    /// `ui_chart (node-red-dashboard 3.6.6)`, so that a person knows what to install.
    pub fn name_source(&self, kind: String) -> String {
        match self.modules.iter().find(|m| m.types.contains(&kind)) {
            Some(m) => format!("{kind} ({} {})", clean(&m.name, 80), clean(&m.version, 20)),
            None => kind,
        }
    }
}

/// Takes out what Node-RED marks as secret. Its API leaves these values out by itself;
/// this holds even if a version or a node does not.
pub fn remove_secrets(flows: &mut [Node]) {
    flows.iter_mut().for_each(clean_object);
}

fn clean_object(object: &mut Node) {
    object.remove("credentials");
    let typed = object.iter().filter(|(_, v)| v.as_str() == Some("cred"));
    let secret: Vec<String> = typed
        .filter_map(|(key, _)| match key.as_str() {
            "type" => Some("value"),
            "vt" => Some("v"),
            "tot" => Some("to"),
            key => key.strip_suffix("Type"),
        })
        .map(str::to_owned)
        .collect();
    for key in secret {
        object.remove(&key);
    }
    object.values_mut().for_each(clean_value);
}

fn clean_value(value: &mut Value) {
    match value {
        Value::Object(object) => clean_object(object),
        Value::Array(list) => list.iter_mut().for_each(clean_value),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn flows(json: Value) -> Vec<Node> {
        serde_json::from_value(json).unwrap()
    }

    fn sets(json: Value) -> Vec<NodeSet> {
        serde_json::from_value(json).unwrap()
    }

    #[test]
    fn a_type_counts_only_when_its_module_loaded() {
        let program = flows(json!([
            {"id": "1", "type": "tab"}, {"id": "2", "type": "group"},
            {"id": "3", "type": "subflow"}, {"id": "4", "type": "subflow:3"},
            {"id": "5", "type": "subflow:9"}, {"id": "6", "type": "inject"},
            {"id": "7", "type": "ui_text", "d": true}, {"id": "8", "type": "ui_chart"},
            {"id": "9", "type": "serial in"}, {"id": "10", "type": "ui_text"},
        ]));
        let sets = sets(json!([
            {"module": "node-red", "enabled": true, "types": ["inject"]},
            {"module": "dashboard", "enabled": false, "types": ["ui_text"]},
            {"module": "dashboard", "enabled": true, "types": ["ui_chart"], "err": "Error"},
        ]));
        let missing = missing_types(&program, &sets);
        assert_eq!(missing, ["serial in", "subflow:9", "ui_chart", "ui_text"]);
    }

    #[test]
    fn everything_marked_as_secret_is_removed_at_every_depth() {
        let mut program = flows(json!([{
            "id": "1", "type": "http request", "url": "http://x", "credentials": {"password": "s1"},
            "env": [{"name": "A", "type": "cred", "value": "s2"}, {"name": "B", "type": "str", "value": "b"}],
            "rules": [{"t": "set", "to": "s3", "tot": "cred"}, {"vt": "cred", "v": "s4"}],
            "token": "s5", "tokenType": "cred",
            "deep": {"list": [[{"credentials": "s6"}]]},
        }]));
        remove_secrets(&mut program);
        let left = Value::from(program[0].clone());
        assert_eq!(
            left,
            json!({
                "id": "1", "type": "http request", "url": "http://x",
                "env": [{"name": "A", "type": "cred"}, {"name": "B", "type": "str", "value": "b"}],
                "rules": [{"t": "set", "tot": "cred"}, {"vt": "cred"}],
                "tokenType": "cred",
                "deep": {"list": [[{}]]},
            })
        );
    }

    #[test]
    fn a_missing_type_is_traced_to_its_module() {
        let list = ModuleList::of(sets(json!([
            {"name": "ui", "module": "node-red-dashboard", "version": "3.6.6", "types": ["ui_text"]},
        ])));
        let name = |kind: &str| list.name_source(kind.into());
        assert_eq!(name("ui_text"), "ui_text (node-red-dashboard 3.6.6)");
        assert_eq!(name("other"), "other");
    }
}
