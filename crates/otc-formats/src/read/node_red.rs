//! Node-RED programs as text: one per tab and subflow, one for shared settings, one for
//! modules.
//!
//! Left out is what only moves a node on the drawing: `x`, `y`, `w` and `h`, the same rule
//! as in Node-RED's own comparison. The order of tabs and nodes in the file means nothing
//! either. Passwords are never shown.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;

use serde_json::Value;

use super::out::{Lines, Output};
use super::text::decode;
use crate::Lang;
use crate::node_red::{self, Kind, Node, secret_keys, text};

/// A value is written on one line up to this length, and a name that is repeated is cut.
const ONE_LINE: usize = 120;
const HIDDEN: &str = "(not shown)";
/// Always written line by line, even when a program has only one.
const CODE: [&str; 6] = [
    "func",
    "initialize",
    "finalize",
    "template",
    "format",
    "info",
];

pub fn read(kind: Kind, bytes: &[u8], out: &mut Output) -> Result<(), String> {
    match kind {
        Kind::Flows => add_flows(&node_red::nodes(&decode(bytes))?, out),
        Kind::Modules => {
            let list = node_red::modules(&decode(bytes))?;
            let mut lines = Vec::new();
            for m in list.modules {
                if m.name == "node-red" {
                    out.tool = Some(format!("Node-RED {}", m.version));
                }
                lines.push(format!("{}: {}", m.name, m.version));
                for part in m.unusable {
                    lines.push(format!("{}: {part} is not usable", short(&m.name)));
                }
            }
            add_sorted("modules", lines, out);
        }
        Kind::Secrets => {
            let mut lines = Lines::default();
            lines.line(0, "holds passwords, content not shown");
            out.add(&["passwords"], Lang::Plain, lines);
        }
    }
    Ok(())
}

#[derive(Default)]
struct Sheet<'n> {
    /// The tab or subflow itself. Nodes can name one that the file does not contain.
    head: Option<&'n Node>,
    nodes: Vec<&'n Node>,
}

fn add_flows(all: &[Node], out: &mut Output) {
    let program = Program::of(all);
    let mut sheets: BTreeMap<&str, Sheet> = BTreeMap::new();
    let mut shared = Vec::new();
    for node in all {
        match (text(node, "type"), text(node, "z")) {
            ("tab" | "subflow", _) => sheets.entry(text(node, "id")).or_default().head = Some(node),
            (_, "") => shared.push(node),
            (_, sheet) => sheets.entry(sheet).or_default().nodes.push(node),
        }
    }
    for (id, sheet) in sheets {
        let (folder, name) = match sheet.head {
            Some(n) if text(n, "type") == "subflow" => ("subflows", text(n, "name")),
            Some(n) => ("tabs", text(n, "label")),
            None => ("tabs", ""),
        };
        let mut lines = Lines::default();
        match sheet.head {
            Some(head) => program.node(&mut lines, head),
            None => lines.line(0, &format!("tab [{id}] // not in the file")),
        }
        program.nodes(&mut lines, sheet.nodes);
        let name = if name.trim().is_empty() { id } else { name };
        out.add(&[folder, name], Lang::Plain, lines);
    }
    let mut lines = Lines::default();
    program.nodes(&mut lines, shared);
    out.add(&["settings"], Lang::Plain, lines);
    let modules = node_red::named_modules(all);
    let modules = modules.iter().map(|(name, v)| format!("{name}: {v}"));
    add_sorted("modules", modules.collect(), out);
}

fn add_sorted(name: &str, list: Vec<String>, out: &mut Output) {
    let mut lines = Lines::default();
    lines.sorted(list);
    out.add(&[name], Lang::Plain, lines);
}

struct Program<'n> {
    by_id: HashMap<&'n str, &'n Node>,
}

impl<'n> Program<'n> {
    fn of(all: &'n [Node]) -> Self {
        let with_id = all.iter().map(|n| (text(n, "id"), n));
        Self {
            by_id: with_id.filter(|(id, _)| !id.is_empty()).collect(),
        }
    }

    /// `mqtt out "valve" [a1b2]`. The id stays, because two nodes may have the same name.
    fn title(&self, node: &Node) -> String {
        self.called(node, text(node, "type"), text(node, name_key(node)))
    }

    fn called(&self, node: &Node, kind: &str, name: &str) -> String {
        let mut title = match kind.strip_prefix("subflow:") {
            Some(id) => match self.by_id.get(id) {
                Some(subflow) => {
                    format!("subflow {} [{id}]", quoted(&short(text(subflow, "name"))))
                }
                None => format!("subflow [{id}] // not in the file"),
            },
            None => kind.to_owned(),
        };
        if !name.is_empty() {
            let _ = write!(title, " {}", quoted(name));
        }
        let _ = write!(title, " [{}]", text(node, "id"));
        title
    }

    fn nodes(&self, lines: &mut Lines, mut nodes: Vec<&Node>) {
        nodes.sort_by_key(|n| (text(n, "id"), text(n, "type")));
        for node in nodes {
            if lines.is_full() {
                return;
            }
            if !lines.is_empty() {
                lines.line(0, "");
            }
            self.node(lines, node);
        }
    }

    fn node(&self, lines: &mut Lines, node: &Node) {
        lines.line(0, &self.title(node));
        let (kind, name) = (text(node, "type"), name_key(node));
        let hidden = secret_keys(node);
        for (key, value) in node {
            match (kind, key.as_str()) {
                (_, "id" | "type" | "z" | "x" | "y" | "w" | "h") => {}
                (_, key) if key == name && value.is_string() => {}
                (_, "wires") if self.wires(lines, value) => {}
                // Every node of a group names the group itself.
                ("group", "nodes") => {}
                // Has a text of its own.
                ("global-config", "modules") => {}
                (_, key) if hidden.contains(&key) => {
                    lines.line(1, &format!("{}: {HIDDEN}", plain_key(key)));
                }
                ("subflow", "in" | "out" | "status") => {
                    self.property(lines, 1, key, &without_position(value));
                }
                (_, key) => self.property(lines, 1, key, value),
            }
        }
    }

    /// `output 1 -> debug "x" [c3]`, one line for each wire. `false` when these are no wires.
    fn wires(&self, lines: &mut Lines, value: &Value) -> bool {
        fn targets(output: &Value) -> Option<Vec<&str>> {
            output.as_array()?.iter().map(Value::as_str).collect()
        }
        let Some(outputs) = value.as_array() else {
            return false;
        };
        let Some(outputs) = outputs.iter().map(targets).collect::<Option<Vec<_>>>() else {
            return false;
        };
        for (i, targets) in outputs.iter().enumerate() {
            for id in targets {
                if lines.is_full() {
                    return true;
                }
                lines.line(1, &format!("output {} -> {}", i + 1, self.reference(id)));
            }
        }
        true
    }

    /// Thousands of wires can lead to one node, so its name is only given in full by the
    /// node itself.
    fn reference(&self, id: &str) -> String {
        match self.by_id.get(id) {
            Some(node) => {
                let name = short(text(node, name_key(node)));
                self.called(node, &short(text(node, "type")), &name)
            }
            None => format!("[{id}] // not in the file"),
        }
    }

    fn property(&self, lines: &mut Lines, indent: usize, key: &str, value: &Value) {
        if lines.is_full() {
            return;
        }
        let key = match key {
            "-" => "-".to_owned(),
            key => format!("{}:", plain_key(key)),
        };
        if let Value::String(s) = value
            && (CODE.iter().any(|c| key.strip_suffix(':') == Some(c)) || is_tidy_block(s))
        {
            lines.line(indent, &key);
            for line in s.split('\n').filter(|_| !s.is_empty()) {
                lines.line(indent + 1, line);
            }
            return;
        }
        let mut short = String::new();
        if self.on_one_line(value, &mut short) {
            return lines.line(indent, &format!("{key} {short}"));
        }
        match value {
            Value::Array(items) => {
                lines.line(indent, &key);
                for item in items {
                    self.property(lines, indent + 1, "-", item);
                }
            }
            Value::Object(object) => {
                lines.line(indent, &key);
                let hidden = secret_keys(object);
                for (k, v) in object {
                    match hidden.contains(&k.as_str()) {
                        true => {
                            lines.line(indent + 1, &format!("{}: {HIDDEN}", plain_key(k)));
                        }
                        false => self.property(lines, indent + 1, k, v),
                    }
                }
            }
            Value::String(s) if self.by_id.contains_key(s.as_str()) => {
                lines.line(indent, &format!("{key} {}", self.reference(s)));
            }
            simple => lines.line(indent, &format!("{key} {simple}")),
        }
    }

    /// Gives up as soon as the line gets too long, so that deep values cost no more.
    fn on_one_line(&self, value: &Value, out: &mut String) -> bool {
        match value {
            Value::String(s) if self.by_id.contains_key(s.as_str()) => {
                out.push_str(&self.reference(s));
            }
            Value::String(s) if s.len() > ONE_LINE => return false,
            Value::Array(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    out.push_str(if i == 0 { "" } else { ", " });
                    if !self.on_one_line(item, out) {
                        return false;
                    }
                }
                out.push(']');
            }
            Value::Object(object) => {
                out.push('{');
                let hidden = secret_keys(object);
                for (i, (key, value)) in object.iter().enumerate() {
                    out.push_str(if i == 0 { "" } else { ", " });
                    let _ = write!(out, "{}: ", plain_key(key));
                    if hidden.contains(&key.as_str()) {
                        out.push_str(HIDDEN);
                    } else if !self.on_one_line(value, out) {
                        return false;
                    }
                }
                out.push('}');
            }
            simple => {
                let _ = write!(out, "{simple}");
            }
        }
        out.len() <= ONE_LINE
    }
}

fn name_key(node: &Node) -> &'static str {
    match text(node, "type") {
        "tab" => "label",
        _ => "name",
    }
}

fn short(text: &str) -> Cow<'_, str> {
    match text.char_indices().nth(ONE_LINE) {
        Some((end, _)) => format!("{}…", &text[..end]).into(),
        None => text.into(),
    }
}

fn quoted(text: &str) -> String {
    Value::from(text).to_string()
}

/// A key that could be mistaken for something else is put in quotes.
fn plain_key(key: &str) -> String {
    let plain = |c: char| c.is_alphanumeric() || matches!(c, '_' | '$' | '.');
    match !key.is_empty() && key.chars().all(plain) {
        true => key.into(),
        false => quoted(key),
    }
}

/// Several lines that can be written as they are without losing a character.
fn is_tidy_block(s: &str) -> bool {
    s.contains('\n')
        && s.split('\n')
            .all(|l| l.trim_end() == l && !l.contains(char::is_control))
}

/// The ends of a subflow are drawn too, but have no id of their own.
fn without_position(ends: &Value) -> Value {
    fn clear(end: &mut Value) {
        if let Some(end) = end.as_object_mut() {
            end.remove("x");
            end.remove("y");
        }
    }
    let mut ends = ends.clone();
    match &mut ends {
        Value::Array(list) => list.iter_mut().for_each(clear),
        single => clear(single),
    }
    ends
}
