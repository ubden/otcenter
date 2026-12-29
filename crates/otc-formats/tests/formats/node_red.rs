//! Node-RED: programs, module lists and files with passwords.

use otc_core::ArtifactClass;
use serde_json::Value;

use super::*;

const FLOWS: &str = include_str!("../fixtures/pump.flows.json");
const PUMP: &str = "tabs/Pompa 2.txt";

fn flows() -> Reading {
    read("flows.json", FLOWS)
}

#[test]
fn a_program_is_split_into_tabs_subflows_settings_and_modules() {
    let format = otc_formats::detect("flows_pi.json", FLOWS.as_bytes());
    assert_eq!((format.id, format.readable), ("nodered", true));
    let reading = flows();
    let paths: Vec<_> = reading.texts.iter().map(|t| t.path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "modules.txt",
            "settings.txt",
            "subflows/Ortalama.txt",
            PUMP,
            "tabs/Raporlar.txt"
        ]
    );
    assert_eq!(
        body(&reading, "modules.txt"),
        "@flowfuse/node-red-dashboard: 1.30.2\nnode-red-dashboard: 3.6.6\n"
    );
}

#[test]
fn a_tab_reads_like_a_list_of_nodes() {
    let reading = flows();
    let pump = body(&reading, PUMP);
    let parts: Vec<&str> = pump.split("\n\n").collect();
    assert_eq!(
        parts[0],
        "tab \"Pompa 2\" [f1a0000000000001]
  disabled: false
  env: [{name: \"LIMIT\", type: \"num\", value: \"6.5\"}, {name: \"TOKEN\", type: \"cred\", value: (not shown)}]
  info:
    Dolum pompası.
    Basınç sınırı aşılırsa vana kapanır."
    );
    assert_eq!(
        parts[3],
        r#"function "limit" [a100000000000003]
  finalize:
  func:
    if (msg.payload > env.get("LIMIT")) {
        msg.payload = "close";
        return [msg, null];
    }
    return [null, msg];
  initialize:
    context.set("n", 0);
  libs: []
  outputs: 2
  timeout: 0
  output 1 -> mqtt out "vana" [a100000000000004]
  output 1 -> link out "rapor" [a100000000000005]
  output 2 -> change [a100000000000006]"#
    );
    // Shared settings and subflows are called by their name as well.
    assert!(pump.contains("  broker: mqtt-broker \"fabrika\" [c000000000000001]\n"));
    assert!(pump.contains("subflow \"Ortalama\" [5b00000000000001] [a100000000000002]\n"));
    assert!(pump.contains("  g: group \"Ölçüm\" [a100000000000009]\n"));
}

#[test]
fn passwords_never_become_text() {
    let all: String = flows().texts.into_iter().map(|t| t.body).collect();
    assert!(!all.contains("do-not-show"), "{all}");
    assert_eq!(all.matches("(not shown)").count(), 3);

    for (path, content) in [
        (
            "flows_cred.json",
            r#"{"$":"b1946ac92492d2347c6235b4d2611184"}"#,
        ),
        ("x/flows_pi_cred.json", r#"{"c1":{"password":"hunter2"}}"#),
        (".config.runtime.json", r#"{"_credentialSecret":"hunter2"}"#),
        (
            "settings.js",
            "module.exports = {\n    credentialSecret: \"hunter2\",\n}",
        ),
    ] {
        let format = otc_formats::detect(path, content.as_bytes());
        assert_eq!(format.class, ArtifactClass::SecurityMetadata, "{path}");
        let reading = read(path, content);
        assert_eq!(
            body(&reading, "passwords.txt"),
            "holds passwords, content not shown\n"
        );
        assert_eq!(reading.texts.len(), 1);
    }
}

/// The text stays the same, so the history says "file changed" but not "logic changed".
#[test]
fn moving_nodes_changes_the_file_but_not_the_logic() {
    let mut nodes: Vec<Value> = serde_json::from_str(FLOWS).unwrap();
    for node in &mut nodes {
        for key in ["x", "y", "w", "h"] {
            if let Some(n) = node.get_mut(key) {
                *n = (n.as_i64().unwrap() + 40).into();
            }
        }
        if let Some(end) = node.pointer_mut("/in/0/x") {
            *end = 100.into();
        }
    }
    nodes.reverse();
    let moved = serde_json::to_string(&nodes).unwrap();
    assert_eq!(texts(&read("flows.json", moved)), texts(&flows()));
}

#[test]
fn a_changed_function_shows_exactly_the_changed_lines() {
    let source = change(
        FLOWS,
        r#"msg.payload = \"close\""#,
        r#"msg.payload = \"shut\""#,
    );
    assert_eq!(
        changed_lines(&flows(), &read("flows.json", source)),
        [format!(
            "{PUMP}:         msg.payload = \"close\"; ->         msg.payload = \"shut\";"
        )]
    );
    let source = change(FLOWS, r#"["a100000000000006"]"#, r#"["a100000000000005"]"#);
    assert_eq!(
        changed_lines(&flows(), &read("flows.json", source)),
        [format!(
            "{PUMP}:   output 2 -> change [a100000000000006] ->   output 2 -> link out \"rapor\" [a100000000000005]"
        )]
    );
}

/// Every value of the file, by its place such as `/5/env/0/value`.
fn places(value: &Value, at: String, out: &mut Vec<String>) {
    match value {
        Value::Object(o) => o
            .iter()
            .for_each(|(k, v)| places(v, format!("{at}/{}", k.replace('/', "~1")), out)),
        Value::Array(a) => a
            .iter()
            .enumerate()
            .for_each(|(i, v)| places(v, format!("{at}/{i}"), out)),
        _ => out.push(at),
    }
}

/// Changes one value after the other. What may change without a trace is listed here.
#[test]
fn every_other_change_shows() {
    let source: Value = serde_json::from_str(FLOWS).unwrap();
    let before = texts(&flows());
    let mut all = Vec::new();
    places(&source, String::new(), &mut all);
    let mut lost = Vec::new();
    for place in all {
        let mut changed = source.clone();
        let value = changed.pointer_mut(&place).unwrap();
        *value = match &*value {
            Value::Bool(b) => (!b).into(),
            Value::Number(n) => (n.as_i64().unwrap() + 1).into(),
            other => format!("{}Z", other.as_str().unwrap_or_default()).into(),
        };
        if texts(&read("flows.json", changed.to_string())) == before {
            lost.push(place);
        }
    }
    let is_position = |p: &String| ["/x", "/y", "/w", "/h"].iter().any(|e| p.ends_with(e));
    lost.retain(|p| !is_position(p));
    assert_eq!(
        lost,
        [
            // Never shown.
            "/0/env/1/value",
            "/9/rules/1/to",
            // Every node of a group names the group itself.
            "/10/nodes/0",
            "/10/nodes/1",
            // Never shown.
            "/13/credentials/password",
            "/13/credentials/user",
        ]
    );
}

#[test]
fn the_module_list_of_the_driver_is_readable() {
    let list = r#"{"format":"node-red-modules","modules":[
        {"name":"node-red-dashboard","version":"3.6.6","types":["ui_text"],"unusable":["ui_chart"]},
        {"name":"node-red","version":"5.0.12","types":["inject"]}]}"#;
    let reading = read("modules.json", list);
    assert_eq!(reading.tool.as_deref(), Some("Node-RED 5.0.12"));
    assert_eq!(
        body(&reading, "modules.txt"),
        "node-red-dashboard: 3.6.6\nnode-red-dashboard: ui_chart is not usable\nnode-red: 5.0.12\n"
    );
}

#[test]
fn odd_programs_lose_nothing() {
    let reading = read(
        "flows.json",
        r#"[{"id":"1","type":"tab","label":"A/../b"},{"id":"2","type":"tab","label":"a/../B"},
            {"id":"3","type":"tab","label":""},
            {"id":"4","type":"debug","z":"gone","name":"x\ntab \"fake\"","wires":[["9"]]},
            {"id":"5","type":"subflow:gone","z":"3","wires":"none"},
            {"type":"lost","value":"a \nb"}]"#,
    );
    let paths: Vec<_> = reading.texts.iter().map(|t| t.path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "settings.txt",
            "tabs/3.txt",
            "tabs/A_.._b.txt",
            "tabs/a_.._B (2).txt",
            "tabs/gone.txt"
        ]
    );
    assert_eq!(
        body(&reading, "tabs/gone.txt"),
        "tab [gone] // not in the file\n\ndebug \"x\\ntab \\\"fake\\\"\" [4]\n  output 1 -> [9] // not in the file\n"
    );
    assert!(body(&reading, "tabs/3.txt").contains("wires: \"none\""));
    assert_eq!(
        body(&reading, "settings.txt"),
        "lost []\n  value: \"a \\nb\"\n"
    );
}

/// Small files in which everything repeats one long name.
#[test]
fn repeated_names_do_not_let_the_text_grow_without_end() {
    let long = "ş".repeat(500_000);
    let wires = r#""b","#.repeat(10_000);
    let source = format!(
        r#"[{{"id":"a","type":"x","z":"t","wires":[[{wires}"b"]]}},
            {{"id":"b","type":"{long}","z":"t","name":"{long}"}},
            {{"id":"c","type":"y","z":"t","list":[{wires}"b"]}}]"#
    );
    let reading = read("flows.json", source);
    let tab = body(&reading, "tabs/t.txt");
    // In full once, at the node itself.
    assert_eq!(tab.matches(&long).count(), 2);
    assert!(tab.len() < 20_000_000);

    let parts = r#""p","#.repeat(10_000);
    let list = format!(
        r#"{{"format":"node-red-modules","modules":[{{"name":"{long}","unusable":[{parts}"p"]}}]}}"#
    );
    assert!(body(&read("modules.json", list), "modules.txt").len() < 10_000_000);
}

#[test]
fn damaged_files_give_an_error_and_no_panic() {
    for end in 0..FLOWS.len() {
        if let Some(Ok(reading)) = otc_formats::read("flows.json", &FLOWS.as_bytes()[..end]) {
            assert!(reading.texts.iter().all(|t| t.body.ends_with('\n')));
        }
    }
    let cut = &FLOWS[..FLOWS.len() / 2];
    assert!(error("flows.json", cut).contains("Node-RED flows"));
    let start = r#"[{"id":"1","type":"tab","x":"#;
    let deep = format!("{start}{}", "[".repeat(200_000));
    assert!(error("flows.json", deep).contains("not a complete file"));
    let flood = format!("{start}[{}1]}}]", r#"{"a":1},"#.repeat(500_000));
    assert!(error("flows.json", flood).contains("too large"));
}
