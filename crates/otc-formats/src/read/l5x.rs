//! Rockwell Logix Designer L5X.
//!
//! Left out because they change without a change of the program: export date, owner of the
//! licence, software and schema versions, the date of the last save, and the live values of
//! module inputs and outputs. Encoded content differs in every export, so only its name and
//! the attributes around it stay. Attributes that have the value Logix gives to every new tag
//! are not repeated on each line. Source keys are never shown.

use std::collections::HashMap;

use super::out::{Lines, Output, braces, remark};
use super::xml::{Node, Outline, shown};
use crate::Lang;

const OUTLINE: Outline = Outline {
    skip: &["LastModifiedDate", "SoftwareRevision"],
    special,
};

/// Where things are drawn on a sheet has no influence on what they do.
const CHART: Outline = Outline {
    skip: &[
        "ID",
        "X",
        "Y",
        "Width",
        "Height",
        "DescX",
        "DescY",
        "DescWidth",
        "HideDesc",
        "TextWidth",
        "ConditionX",
        "ConditionY",
        "ConditionWidth",
        "HideCondition",
    ],
    special,
};

/// Values of a tag nobody changed. A radix is usual for its data type, which is on the
/// same line: Decimal for whole numbers, Float for REAL, NullType for structures.
const TAG_DEFAULTS: [(&str, &str); 9] = [
    ("TagType", "Base"),
    ("Radix", "Decimal"),
    ("Radix", "Float"),
    ("Radix", "NullType"),
    ("Constant", "false"),
    ("ExternalAccess", "Read/Write"),
    ("Hidden", "false"),
    ("Dimension", "0"),
    ("OpcUaAccess", "None"),
];

pub fn read(root: &Node, out: &mut Output) -> Result<(), String> {
    let controller = root
        .child("Controller")
        .ok_or("the L5X file has no Controller element")?;
    out.tool = root.attr("SoftwareRevision").map(tool);
    out.protected = root.find(&is_protected).is_some();

    let mut settings = Lines::default();
    if let Some(options) = root.attr("ExportOptions") {
        settings.line(0, &format!("export options: {options}"));
    }
    // An export of one routine or type still names the controller around it.
    let target = (root.attr("TargetType"), root.attr("TargetName"));
    if let (Some(kind), Some(name)) = target
        && kind != "Controller"
    {
        settings.line(0, &format!("exported part: {kind} {name}"));
    }
    properties(&mut settings, controller);
    for part in root.nodes().filter(|n| n.name != "Controller") {
        OUTLINE.write(&mut settings, 0, part);
    }
    for part in controller.nodes() {
        match part.name {
            "Description" => {}
            "DataTypes" => part.nodes().for_each(|t| data_type(t, out)),
            "AddOnInstructionDefinitions" => part.nodes().for_each(|a| instruction(a, out)),
            "Tags" => out.add(&["controller", "tags"], Lang::Data, tags(part)),
            "Programs" => part.nodes().for_each(|p| program(p, out)),
            "Modules" => out.add(&["modules"], Lang::Plain, by_name(part)),
            "Tasks" => out.add(&["tasks"], Lang::Plain, by_name(part)),
            _ => OUTLINE.write(&mut settings, 0, part),
        }
    }
    out.add(&["controller", "controller"], Lang::Plain, settings);
    Ok(())
}

fn tool(revision: &str) -> String {
    let major: u32 = revision
        .split('.')
        .next()
        .and_then(|m| m.parse().ok())
        .unwrap_or(0);
    let product = if major < 21 {
        "RSLogix 5000"
    } else {
        "Studio 5000 Logix Designer"
    };
    format!("{product} {revision}")
}

/// Encoded content, or a part that can be read but is locked with a source key.
fn is_protected(node: &Node) -> bool {
    let is_set = |key| node.attr(key).is_some_and(|v| !matches!(v, "" | "None"));
    node.name == "EncodedData"
        || ["SourceKey", "EncodedSourceKey", "SourceProtectionType"]
            .into_iter()
            .any(is_set)
}

fn name_of<'n>(node: &'n Node) -> &'n str {
    node.attr("Name").unwrap_or("unnamed")
}

/// `Key=value` for the attributes that the test accepts, in alphabetical order.
fn attributes(node: &Node, accept: impl Fn(&str, &str) -> bool) -> Vec<String> {
    let listed = node.attrs.iter().filter(|(k, v)| accept(k, v));
    let mut list: Vec<String> = listed
        .map(|(k, v)| format!("{k}={}", shown(k, v)))
        .collect();
    list.sort_unstable();
    list
}

/// Text of a description or comment, with its language when there are several.
fn documentation(node: Option<&Node>) -> String {
    let Some(node) = node else {
        return String::new();
    };
    let mut texts = vec![node.text().trim().to_owned()];
    for local in node.nodes() {
        let lang = local.attr("Lang").unwrap_or(local.name);
        texts.push(format!("[{lang}] {}", local.text().trim()));
    }
    texts.retain(|t| !t.is_empty());
    texts.join("\n")
}

fn description(node: &Node) -> String {
    documentation(node.child("Description"))
}

/// Description and attributes of an element, one per line.
fn properties(lines: &mut Lines, node: &Node) {
    lines.comment(0, &description(node));
    let mut attrs: Vec<_> = node
        .attrs
        .iter()
        .filter(|(k, _)| !OUTLINE.skip.contains(k))
        .collect();
    attrs.sort();
    for (key, value) in attrs {
        lines.line(0, &format!("{key}: {}", shown(key, value)));
    }
}

/// Elements whose order in the file has no meaning, such as modules.
fn by_name(list: &Node) -> Lines {
    let mut nodes: Vec<&Node> = list.nodes().collect();
    nodes.sort_by_cached_key(|n| name_of(n).to_lowercase());
    let mut lines = Lines::default();
    for node in nodes {
        OUTLINE.write(&mut lines, 0, node);
    }
    lines
}

/// Elements that the plain outline would print badly or must not print.
fn special(lines: &mut Lines, indent: usize, node: &Node) -> bool {
    match node.name {
        "EncodedData" => protected_note(lines, indent, node),
        "Description" | "Comment" if node.attrs.is_empty() => {
            lines.comment(indent, &documentation(Some(node)));
        }
        "InputTag" | "OutputTag" => {
            lines.line(
                indent,
                &format!("{}: live values are not listed", OUTLINE.inline_head(node)),
            );
            for part in node.nodes().filter(|n| !is_data(n)) {
                OUTLINE.write(lines, indent + 1, part);
            }
        }
        "STContent" => lines.marked(indent, "|", &structured_text(node)),
        _ if node.nodes().any(is_data) => {
            let value = Value::of(node);
            let head = OUTLINE.inline_head(node);
            lines.line(indent, &format!("{head}{}", value.assignment()));
            value.write_members(lines, indent + 1, node.name);
            for part in node.nodes().filter(|n| !is_data(n)) {
                OUTLINE.write(lines, indent + 1, part);
            }
        }
        _ => return false,
    }
    true
}

/// Names the locked element and shows what the export leaves readable around it.
fn protected_note(lines: &mut Lines, indent: usize, node: &Node) {
    let head = OUTLINE.inline_head(node);
    lines.line(
        indent,
        &format!("{head}: source protection, content left out"),
    );
    for part in node.nodes() {
        OUTLINE.write(lines, indent + 1, part);
    }
}

fn data_type(node: &Node, out: &mut Output) {
    let mut lines = Lines::default();
    if node.name != "DataType" {
        OUTLINE.write(&mut lines, 0, node);
        return out.add(&["types", name_of(node)], Lang::Data, lines);
    }
    lines.comment(0, &description(node));
    let unusual = attributes(node, |key, value| {
        !matches!(
            (key, value),
            ("Name" | "Use", _) | ("Family", "NoFamily") | ("Class", "User")
        )
    });
    lines.comment(0, &unusual.join("\n"));
    for part in node.nodes() {
        match part.name {
            "Description" => {}
            "Members" => part.nodes().for_each(|m| declaration(&mut lines, m)),
            _ => OUTLINE.write(&mut lines, 0, part),
        }
    }
    out.add(&["types", name_of(node)], Lang::Data, lines);
}

fn tags(list: &Node) -> Lines {
    let mut nodes: Vec<&Node> = list.nodes().collect();
    nodes.sort_by_cached_key(|n| name_of(n).to_lowercase());
    let mut lines = Lines::default();
    for tag in nodes {
        declaration(&mut lines, tag);
    }
    lines
}

/// `name : type {attributes} := value // description`, followed by the members of the
/// value, the comments on parts of the tag, and anything else the file says about it.
fn declaration(lines: &mut Lines, node: &Node) {
    if node.name == "EncodedData" {
        return protected_note(lines, 0, node);
    }
    let name = name_of(node);
    let base = match node.attr("AliasFor") {
        Some(target) => format!("ALIAS OF {target}"),
        None => node.attr("DataType").unwrap_or("?").to_owned(),
    };
    let dimensions = match node.attr("Dimensions").or(node.attr("Dimension")) {
        None | Some("0" | "") => String::new(),
        Some(d) => format!("[{}]", d.split_whitespace().collect::<Vec<_>>().join(",")),
    };
    let value = Value::of(node);
    let line = format!(
        "{name} : {base}{dimensions}{}{}{}",
        extra_attributes(node),
        value.assignment(),
        remark(&description(node))
    );
    lines.line(0, &line);
    value.write_members(lines, 1, name);
    for part in node.nodes() {
        match part.name {
            "Description" => {}
            "Comments" => operand_comments(lines, name, part),
            _ if is_data(part) => {}
            _ => OUTLINE.write(lines, 1, part),
        }
    }
}

fn extra_attributes(node: &Node) -> String {
    const SHOWN: [&str; 6] = [
        "Name",
        "DataType",
        "Dimensions",
        "AliasFor",
        "Dimension",
        "Use",
    ];
    braces(&attributes(node, |key, value| {
        !SHOWN.contains(&key)
            && !TAG_DEFAULTS.contains(&(key, value))
            && (key, value) != ("TagType", "Alias")
    }))
}

fn operand_comments(lines: &mut Lines, tag: &str, comments: &Node) {
    let list = comments.nodes().map(|c| {
        let operand = c.attr("Operand").unwrap_or_default();
        format!("  {tag}{operand}{}", remark(&documentation(Some(c))))
    });
    lines.sorted(list.collect());
}

fn is_data(node: &Node) -> bool {
    matches!(node.name, "Data" | "DefaultData")
}

/// The value of a tag, from the most readable of the forms the export offers.
enum Value<'n, 'a> {
    None,
    Simple(String),
    /// Decorated structure or array.
    Decorated(&'n Node<'a>),
    /// `[1,2,[3,4]]`, the form of L5K files.
    Listed(String),
    /// Messages, alarms, axes: settings instead of a value.
    Settings(Vec<&'n Node<'a>>),
}

impl<'n, 'a> Value<'n, 'a> {
    fn of(node: &'n Node<'a>) -> Self {
        let data: Vec<&Node> = node.nodes().filter(|n| is_data(n)).collect();
        let format = |name: &str| {
            data.iter()
                .copied()
                .find(|d| d.attr("Format").is_some_and(|f| f == name))
        };
        if let Some(value) = format("Decorated").and_then(|d| d.nodes().next()) {
            return match simple(value) {
                Some(text) => Self::Simple(text),
                None => Self::Decorated(value),
            };
        }
        let settings: Vec<_> = data.iter().flat_map(|d| d.nodes()).collect();
        if !settings.is_empty() {
            return Self::Settings(settings);
        }
        let Some(raw) = format("String").or(format("L5K")).or(data.first().copied()) else {
            return Self::None;
        };
        // Only the line ends are layout: blanks can belong to a string.
        let text = one_line(&raw.text());
        if text.is_empty() {
            Self::None
        } else if text.starts_with('[') {
            Self::Listed(text)
        } else {
            Self::Simple(text)
        }
    }

    fn assignment(&self) -> String {
        match self {
            Self::Simple(text) => format!(" := {text}"),
            _ => String::new(),
        }
    }

    fn write_members(&self, lines: &mut Lines, indent: usize, path: &str) {
        match self {
            Self::None | Self::Simple(_) => {}
            Self::Decorated(node) => members(lines, indent, path, node),
            Self::Listed(text) => {
                // Rows of equal length, so that a changed value touches one line only.
                let parts: Vec<&str> = text.split(',').collect();
                for (row, chunk) in parts.chunks(ROW).enumerate() {
                    let name = format!("{path} values {}", row * ROW);
                    lines.line(indent, &format!("{name} := {}", chunk.join(",")));
                }
            }
            Self::Settings(nodes) => {
                for node in nodes {
                    OUTLINE.write(lines, indent, node);
                }
            }
        }
    }
}

/// Array elements on one line.
const ROW: usize = 16;
/// Longer member names and labels come only from hostile files.
const LONGEST_PATH: usize = 2000;
const LONGEST_LABEL: usize = 100;

/// The text of a single value. A string is a structure of a length and characters, but
/// reads as one value.
fn simple(node: &Node) -> Option<String> {
    match node.name {
        "DataValue" | "DataValueMember" => Some(match node.attr("Value") {
            Some(value) => value.to_owned(),
            None => node.text().trim().to_owned(),
        }),
        "Structure" | "StructureMember" => {
            let parts: Vec<&Node> = node.nodes().collect();
            match parts[..] {
                [len, data] if name_of(len) == "LEN" && name_of(data) == "DATA" => {
                    let text = simple(data)?;
                    let length = simple(len)?;
                    Some(if length == string_length(&text).to_string() {
                        text
                    } else {
                        format!("{text} (LEN {length})")
                    })
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// Characters of a string literal: `$` begins a code of one letter or two hex digits.
fn string_length(literal: &str) -> usize {
    let mut rest = literal.trim_matches('\'').chars();
    let mut length = 0;
    while let Some(c) = rest.next() {
        let hex = |s: &str| s.len() == 2 && s.bytes().all(|b| b.is_ascii_hexdigit());
        if c == '$' {
            let skip = 1 + usize::from(rest.as_str().get(..2).is_some_and(hex));
            rest.by_ref().take(skip).for_each(drop);
        }
        length += 1;
    }
    length
}

fn one_line(text: &str) -> String {
    let lines: Vec<&str> = text.trim().lines().map(str::trim).collect();
    lines.join(" ")
}

fn members(lines: &mut Lines, indent: usize, path: &str, node: &Node) {
    if path.len() > LONGEST_PATH {
        return lines.line(indent, "(members with very long names are not listed)");
    }
    let mut row = Row::default();
    for part in node.nodes() {
        if lines.is_full() {
            return;
        }
        let name = match part.attr("Index") {
            Some(index) => format!("{path}{index}"),
            None => format!("{path}.{}", name_of(part)),
        };
        if part.name == "Element" {
            if let Some(value) = part.attr("Value") {
                row.push(lines, indent, name, value);
                continue;
            }
            for inner in part.nodes() {
                member(lines, indent, &name, inner);
            }
        } else {
            member(lines, indent, &name, part);
        }
    }
    row.write(lines, indent);
}

fn member(lines: &mut Lines, indent: usize, name: &str, node: &Node) {
    match simple(node) {
        Some(value) => {
            let kind = node.attr("DataType").unwrap_or("?");
            lines.line(indent, &format!("{name} : {kind} := {value}"));
        }
        None => members(lines, indent, name, node),
    }
}

/// Neighbouring elements of an array of simple values.
#[derive(Default)]
struct Row {
    first: String,
    last: String,
    values: Vec<String>,
}

impl Row {
    fn push(&mut self, lines: &mut Lines, indent: usize, name: String, value: &str) {
        if self.values.is_empty() {
            self.first.clone_from(&name);
        }
        self.last = name;
        self.values.push(value.to_owned());
        if self.values.len() == ROW {
            self.write(lines, indent);
        }
    }

    fn write(&mut self, lines: &mut Lines, indent: usize) {
        if !self.values.is_empty() {
            let (first, last) = (&self.first, &self.last);
            lines.line(
                indent,
                &format!("{first} .. {last} := {}", self.values.join(", ")),
            );
            self.values.clear();
        }
    }
}

fn program(node: &Node, out: &mut Output) {
    let folder = ["programs", name_of(node)];
    if node.name == "EncodedData" {
        return protected_file(node, &folder, out);
    }
    let mut info = Lines::default();
    properties(&mut info, node);
    for part in node.nodes() {
        match part.name {
            "Description" => {}
            "Tags" => out.add(&[folder[0], folder[1], "tags"], Lang::Data, tags(part)),
            "Routines" => routines(part, &folder, &mut info, out),
            _ => OUTLINE.write(&mut info, 0, part),
        }
    }
    out.add(&[folder[0], folder[1], "program"], Lang::Plain, info);
}

fn instruction(node: &Node, out: &mut Output) {
    let folder = ["instructions", name_of(node)];
    if node.name == "EncodedData" {
        return protected_file(node, &folder, out);
    }
    let mut info = Lines::default();
    properties(&mut info, node);
    for part in node.nodes() {
        match part.name {
            "Description" => {}
            // The order of parameters and local tags decides operands and memory layout.
            "Parameters" | "LocalTags" => {
                let mut lines = Lines::default();
                part.nodes().for_each(|p| declaration(&mut lines, p));
                let file = if part.name == "Parameters" {
                    "parameters"
                } else {
                    "local tags"
                };
                out.add(&[folder[0], folder[1], file], Lang::Data, lines);
            }
            "Routines" => routines(part, &folder, &mut info, out),
            _ => OUTLINE.write(&mut info, 0, part),
        }
    }
    out.add(&[folder[0], folder[1], "instruction"], Lang::Plain, info);
}

fn protected_file(node: &Node, path: &[&str], out: &mut Output) {
    let mut lines = Lines::default();
    protected_note(&mut lines, 0, node);
    out.add(path, Lang::Plain, lines);
}

/// Writes every routine to its own text and lists them, so that an empty one is seen too.
fn routines(list: &Node, folder: &[&str; 2], info: &mut Lines, out: &mut Output) {
    let mut names = Vec::new();
    for routine in list.nodes() {
        let name = name_of(routine);
        let kind = routine.attr("Type").unwrap_or("?");
        let extra = attributes(routine, |key, _| {
            routine.name == "Routine" && !matches!(key, "Name" | "Type" | "Use")
        });
        names.push(format!(
            "routine {name} : {kind}{}{}",
            braces(&extra),
            remark(&description(routine))
        ));
        if routine.name == "EncodedData" {
            protected_file(routine, &[folder[0], folder[1], name], out);
            continue;
        }
        for content in routine.nodes().filter(|n| n.name != "Description") {
            // Pending online edits stand next to the original.
            let file = match content.attr("OnlineEditType") {
                None | Some("Original") => name.to_owned(),
                Some(edit) => format!("{name} ({edit})"),
            };
            let (lang, lines) = match content.name {
                "RLLContent" => (Lang::Ladder, rungs(content)),
                "STContent" => {
                    let mut lines = Lines::default();
                    lines.block(&structured_text(content));
                    (Lang::St, lines)
                }
                "FBDContent" | "SFCContent" => (Lang::Plain, chart(content)),
                _ => {
                    let mut lines = Lines::default();
                    OUTLINE.write(&mut lines, 0, content);
                    (Lang::Plain, lines)
                }
            };
            out.add(&[folder[0], folder[1], &file], lang, lines);
        }
    }
    info.sorted(names);
}

fn structured_text(content: &Node) -> String {
    let lines: Vec<_> = content.nodes().map(|line| line.text()).collect();
    lines.join("\n")
}

/// Rung numbers are left out: they shift when a rung is inserted.
fn rungs(content: &Node) -> Lines {
    let mut lines = Lines::default();
    for rung in content.nodes() {
        if rung.name != "Rung" {
            lines.marked(0, "//", &OUTLINE.inline(rung));
            continue;
        }
        let comment = documentation(rung.child("Comment"));
        lines.comment(0, &comment);
        if let Some(kind) = rung.attr("Type").filter(|t| *t != "N") {
            // Edits that are not finished, or a rung with errors.
            lines.line(0, &format!("// (rung type {kind} instead of N)"));
        }
        for other in rung
            .nodes()
            .filter(|n| !matches!(n.name, "Comment" | "Text"))
        {
            lines.comment(0, &OUTLINE.inline(other));
        }
        let text = one_line(&rung.child("Text").map(|t| t.text()).unwrap_or_default());
        lines.line(0, &format!("{};", text.trim_end_matches([';', ' '])));
    }
    lines
}

/// Function block sheets and sequential charts as sorted lists of elements and wires.
/// The ids of the file are replaced by names, because every export may number them anew.
fn chart(content: &Node) -> Lines {
    let mut lines = Lines::default();
    lines.line(0, "// Positions on the sheet are not listed.");
    if content.child("Sheet").is_none() {
        lines.line(0, &format!("// {}", CHART.inline_head(content)));
        sheet(&mut lines, content);
        return lines;
    }
    for node in content.nodes() {
        if node.name != "Sheet" {
            CHART.write(&mut lines, 0, node);
            continue;
        }
        let number = node.attr("Number").unwrap_or("?");
        lines.line(
            0,
            &format!("// Sheet {number}{}", remark(&description(node))),
        );
        sheet(&mut lines, node);
    }
    lines
}

fn sheet(lines: &mut Lines, node: &Node) {
    let mut labels = HashMap::new();
    let mut counts = HashMap::new();
    label_elements(node, "", &mut labels, &mut counts);
    let label = |id: Option<&str>| {
        let id = id.unwrap_or_default();
        labels
            .get(id)
            .cloned()
            .unwrap_or_else(|| format!("id {id}"))
    };
    let mut elements = Vec::new();
    let mut wires = Vec::new();
    for part in node.nodes() {
        let end = |id: &str, pin: &str| {
            let pin = part.attr(pin).map(|p| format!(".{p}")).unwrap_or_default();
            format!("{}{pin}", label(part.attr(id)))
        };
        if part.attr("FromID").is_some() {
            let (from, to) = (end("FromID", "FromParam"), end("ToID", "ToParam"));
            wires.push(format!("{} {from} -> {to}", part.name));
        } else if part.name != "Description" || node.name != "Sheet" {
            let mut text = Lines::default();
            CHART.write(&mut text, 0, part);
            elements.push(text.into_string());
        }
    }
    elements.sort_unstable();
    for element in elements {
        lines.block(&element);
    }
    lines.sorted(wires);
}

/// Gives every element with an id a name that stays when other elements are added.
fn label_elements(
    node: &Node,
    parent: &str,
    labels: &mut HashMap<String, String>,
    counts: &mut HashMap<String, usize>,
) {
    for part in node.nodes() {
        let mut label = parent.to_owned();
        if let Some(id) = part.attr("ID") {
            let kind = part.attr("Type").unwrap_or(part.name);
            label = match part.attr("Operand").or(part.attr("Name")) {
                Some(name) => format!("{kind}({name})"),
                None => {
                    let kind = if parent.is_empty() || parent.len() > LONGEST_LABEL {
                        kind.to_owned()
                    } else {
                        format!("{parent}.{kind}")
                    };
                    let n = counts.entry(kind.clone()).or_default();
                    *n += 1;
                    format!("{kind}#{n}")
                }
            };
            labels.insert(id.to_owned(), label.clone());
        }
        label_elements(part, &label, labels, counts);
    }
}
