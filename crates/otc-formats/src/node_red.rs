//! Files of Node-RED: programs ("flows"), module lists and files that hold passwords.
//!
//! Layout after the Node-RED documentation and the source of 5.0.12, read on 2026-12-29;
//! see `docs/arastirma/iot-node-red.md`.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{Map, Value};

/// Larger files are refused. Real programs stay below a few megabytes.
const MAX_SIZE: usize = 32 << 20;
/// What the parsed file may take in memory, estimated before it is parsed.
const MAX_MEMORY: usize = 256 << 20;

/// A node, a tab, a subflow or shared settings: Node-RED keeps all of them in one list.
pub(crate) type Node = Map<String, Value>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Flows,
    /// Written by our own driver.
    Modules,
    /// Recognised only so that its content never becomes readable text.
    Secrets,
}

/// Modules with their version, as our driver stores them.
#[derive(Deserialize)]
pub(crate) struct ModuleList {
    pub modules: Vec<Module>,
}

#[derive(Deserialize)]
pub(crate) struct Module {
    pub name: String,
    #[serde(default)]
    pub version: String,
    /// Parts of the module that are switched off or did not load.
    #[serde(default)]
    pub unusable: Vec<String>,
}

/// What a text file is, judged from its start. The name only decides for passwords, which
/// look like any other JSON.
pub(crate) fn kind(path: &str, head: &str) -> Option<Kind> {
    let file = path
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let start: String = head.chars().filter(|c| !c.is_whitespace()).collect();
    let settings = (file.ends_with(".json") || file.ends_with(".js"))
        && (start.contains("credentialSecret") || start.contains("adminAuth:"));
    if settings
        || file.ends_with("_cred.json")
        || file == ".sessions.json"
        || start.starts_with(r#"{"$":""#)
    {
        return Some(Kind::Secrets);
    }
    if start.starts_with(r#"{"format":"node-red-modules""#) {
        return Some(Kind::Modules);
    }
    let has = |part: &str| start.contains(part);
    let flows = start.starts_with("[{")
        && has(r#""id":""#)
        && has(r#""type":""#)
        && (has(r#""type":"tab""#) || has(r#""type":"subflow""#) || has(r#""wires":["#));
    flows.then_some(Kind::Flows)
}

pub(crate) fn nodes(source: &str) -> Result<Vec<Node>, String> {
    parse(source, "Node-RED flows")
}

pub(crate) fn modules(source: &str) -> Result<ModuleList, String> {
    parse(source, "Node-RED modules")
}

fn parse<'a, T: Deserialize<'a>>(source: &'a str, what: &str) -> Result<T, String> {
    if source.len() > MAX_SIZE || memory_of(source) > MAX_MEMORY {
        return Err(format!("too large for a file with {what}"));
    }
    // The words of the parser can repeat a value from the file, which may be a password.
    serde_json::from_str(source).map_err(|e| {
        let (line, column) = (e.line(), e.column());
        format!("not a complete file with {what}: line {line}, column {column}")
    })
}

/// Brackets and commas outside of texts tell how much the parsed form needs: a few bytes
/// such as `{"a":1}` can take several hundred.
fn memory_of(source: &str) -> usize {
    let (mut size, mut in_text, mut escaped) = (source.len(), false, false);
    for b in source.bytes() {
        match b {
            _ if escaped => escaped = false,
            b'\\' if in_text => escaped = true,
            b'"' => in_text = !in_text,
            _ if in_text => {}
            b'{' => size += 640,
            b'[' => size += 160,
            b',' => size += 128,
            _ => {}
        }
    }
    size
}

pub(crate) fn text<'n>(node: &'n Node, key: &str) -> &'n str {
    node.get(key).and_then(Value::as_str).unwrap_or_default()
}

/// Keys whose value is a password: a field of type "cred" keeps its type in a neighbour.
pub(crate) fn secret_keys(object: &Node) -> Vec<&str> {
    let typed = object.iter().filter(|(_, v)| v.as_str() == Some("cred"));
    let mut keys: Vec<&str> = typed
        .filter_map(|(key, _)| match key.as_str() {
            "type" => Some("value"),
            "vt" => Some("v"),
            "tot" => Some("to"),
            key => key.strip_suffix("Type"),
        })
        .collect();
    keys.push("credentials");
    keys
}

/// Versions of the modules that a program names itself, which newer editors do on export.
pub(crate) fn named_modules(nodes: &[Node]) -> BTreeMap<&str, &str> {
    nodes
        .iter()
        .filter(|n| text(n, "type") == "global-config")
        .filter_map(|n| n.get("modules")?.as_object())
        .flatten()
        .filter_map(|(name, version)| Some((name.as_str(), version.as_str()?)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_told_apart_by_their_start() {
        let flows = "[\n  {\"id\": \"a\", \"type\": \"tab\", \"label\": \"Pump\"}";
        assert_eq!(kind("flows.json", flows), Some(Kind::Flows));
        assert_eq!(kind("export.txt", flows), Some(Kind::Flows));
        let list = r#"{ "format": "node-red-modules", "modules": [] }"#;
        assert_eq!(kind("modules.json", list), Some(Kind::Modules));
        for (path, head) in [
            ("flows_cred.json", r#"{"a1":{"user":"u","password":"p"}}"#),
            ("backup.json", r#"{ "$": "0f3a" }"#),
            ("x/.config.runtime.json", r#"{"_credentialSecret":"s"}"#),
            (
                "settings.js",
                "module.exports = { //credentialSecret: \"x\"",
            ),
        ] {
            assert_eq!(kind(path, head), Some(Kind::Secrets), "{path}");
        }
        for (path, head) in [
            ("package.json", r#"{"name":"x","type":"module"}"#),
            ("list.json", r#"[{"id":"1","type":"motor"}]"#),
            ("list.json", "[1, 2]"),
            ("empty.json", ""),
            ("readme.md", "Set credentialSecret in settings.js"),
        ] {
            assert_eq!(kind(path, head), None, "{path}");
        }
    }

    #[test]
    fn small_files_that_would_grow_are_refused() {
        let flood = format!("[{}{{}}]", r#"{"a":1},"#.repeat(500_000));
        assert!(nodes(&flood).unwrap_err().contains("too large"));
        // The same signs inside a text cost nothing.
        let code = format!(r#"[{{"id":"a","func":"{}"}}]"#, "{},[\\\"".repeat(500_000));
        assert_eq!(nodes(&code).unwrap().len(), 1);
        let deep = "[".repeat(100_000);
        assert!(nodes(&deep).is_err());
    }

    #[test]
    fn an_error_does_not_repeat_the_file() {
        for source in [r#"["hunter2"]"#, r#"[{"id":"1"},"hunter2"]"#] {
            let error = nodes(source).unwrap_err();
            assert!(!error.contains("hunter2") && error.contains("line 1"));
        }
        let list = r#"{"format":"node-red-modules","modules":"hunter2"}"#;
        assert!(!modules(list).err().unwrap().contains("hunter2"));
    }

    #[test]
    fn a_typed_password_is_found_next_to_its_type() {
        let of = |json: &str| {
            let node: Node = serde_json::from_str(json).unwrap();
            secret_keys(&node).join(" ")
        };
        assert_eq!(
            of(r#"{"name":"PW","type":"cred","value":"x"}"#),
            "value credentials"
        );
        assert_eq!(
            of(r#"{"tokenType":"cred","token":"x"}"#),
            "token credentials"
        );
        assert_eq!(of(r#"{"type":"mqtt in"}"#), "credentials");
    }
}
