//! PLCopen TC6 XML and its successor IEC 61131-10.
//!
//! Both describe the same things with slightly different names (`pou`/`Program`,
//! `localVars`/`Vars`), so one reader accepts both. Left out: dates, the exporting
//! product, and the positions of graphical elements.

use std::collections::HashMap;

use super::out::{Lines, Output, braces, remark};
use super::xml::{Child, Node, Outline};
use crate::Lang;

const OUTLINE: Outline = Outline {
    skip: &[
        "position",
        "relPosition",
        "Position",
        "RelPosition",
        "width",
        "height",
        "creationDateTime",
        "modificationDateTime",
        "coordinateInfo",
        "xmlns",
    ],
    special,
};

/// The number of an element in a TC6 drawing. Tools number them anew when one is added.
const ID: &str = "localId";
const REFERENCE: &str = "refLocalId";

pub fn read(root: &Node, out: &mut Output) -> Result<(), String> {
    let mut found = false;
    for part in root.nodes() {
        found = true;
        if part.name.eq_ignore_ascii_case("fileHeader") {
            let product = part.attr("productName").unwrap_or_default();
            let version = part.attr("productVersion").unwrap_or_default();
            let tool = match version.starts_with(product) {
                true => version.to_owned(),
                false => format!("{product} {version}").trim().to_owned(),
            };
            out.tool = Some(tool).filter(|t| !t.is_empty());
        } else {
            section(part, out);
        }
    }
    if found {
        Ok(())
    } else {
        Err("the project is empty".into())
    }
}

/// Follows the containers of program units and data types; prints anything else.
fn section(node: &Node, out: &mut Output) {
    if is_unit(node) {
        unit(node, &["units"], out);
    } else if matches!(node.name, "dataType" | "DataTypeDecl") {
        data_type(node, out);
    } else {
        let mut lines = Lines::default();
        if node.nodes().any(|n| n.find(&is_container_item).is_some()) {
            node.nodes().for_each(|n| section(n, out));
            // Its own settings, such as the name of a resource. "data" only wraps additions.
            let head = OUTLINE.inline_head(node);
            if head.contains('=') && node.name != "data" {
                lines.line(0, &head);
            }
        } else {
            OUTLINE.write(&mut lines, 0, node);
        }
        let lang = if is_variable_list(node) {
            Lang::Data
        } else {
            Lang::Plain
        };
        match node.attr("name") {
            Some(name) => out.add(&[node.name, name], lang, lines),
            None => out.add(&[node.name], lang, lines),
        }
    }
}

fn is_container_item(node: &Node) -> bool {
    is_unit(node) || matches!(node.name, "dataType" | "DataTypeDecl")
}

fn is_unit(node: &Node) -> bool {
    matches!(
        node.name,
        "pou"
            | "Program"
            | "FunctionBlock"
            | "Function"
            | "Class"
            | "action"
            | "transition"
            | "Method"
    ) && node.attr("name").is_some()
}

fn unit(node: &Node, folder: &[&str], out: &mut Output) {
    let name = node.attr("name").unwrap_or("unnamed");
    let mut path = folder.to_vec();
    path.push(name);
    let mut info = Lines::default();
    let mut interface = Lines::default();
    info.line(0, &OUTLINE.inline_head(node));
    for part in node.nodes() {
        unit_part(part, &path, &mut info, &mut interface, out);
    }
    out.add(&[&path[..], &["interface"]].concat(), Lang::Data, interface);
    out.add(&[&path[..], &["properties"]].concat(), Lang::Plain, info);
}

fn unit_part(
    node: &Node,
    path: &[&str],
    info: &mut Lines,
    interface: &mut Lines,
    out: &mut Output,
) {
    match node.name {
        "body" | "MainBody" | "Body" => body(node, path, out),
        "interface" | "Parameters" => {
            for part in node.nodes() {
                unit_part(part, path, info, interface, out);
            }
        }
        "returnType" | "ResultType" => {
            interface.line(0, &format!("// returns {}", type_name(Some(node))));
        }
        _ if is_unit(node) => unit(node, path, out),
        _ if is_variable_list(node) => variables(interface, 0, node),
        "actions" | "transitions" => node
            .nodes()
            .for_each(|n| unit_part(n, path, info, interface, out)),
        _ => OUTLINE.write(info, 0, node),
    }
}

/// One text per language. IEC 61131-10 puts every worksheet of a body into a
/// `BodyContent` of its own.
fn body(node: &Node, path: &[&str], out: &mut Output) {
    let mut st = Lines::default();
    let mut il = Lines::default();
    let mut drawn = Lines::default();
    let sheets = node.nodes().flat_map(|part| match part.name {
        "BodyContent" => part.nodes().collect(),
        _ => vec![part],
    });
    for part in sheets {
        match part.name {
            "ST" => st.block(&formatted_text(part)),
            "IL" => il.block(&formatted_text(part)),
            _ => {
                if drawn.is_empty() {
                    drawn.line(0, "// Positions on the sheet are not listed.");
                }
                drawing(&mut drawn, part);
            }
        }
    }
    let path = [path, &["body"]].concat();
    out.add(&path, Lang::St, st);
    out.add(&path, Lang::Il, il);
    out.add(&path, Lang::Plain, drawn);
}

/// Program text, in which some tools make each line a paragraph.
fn formatted_text(node: &Node) -> String {
    let mut out = String::new();
    for child in &node.children {
        match child {
            Child::Text(text) => out.push_str(text),
            Child::Node(part) => {
                let starts_line = matches!(part.name, "p" | "div" | "br" | "li");
                if starts_line && !out.is_empty() && !out.ends_with('\n') {
                    out.push('\n');
                }
                out.push_str(&formatted_text(part));
            }
            Child::Note(_) => {}
        }
    }
    out
}

/// The outline of a drawing, with names in place of the numbers of its elements.
fn drawing(lines: &mut Lines, node: &Node) {
    let mut names = HashMap::new();
    let mut counts = HashMap::new();
    let mut outline = Lines::default();
    OUTLINE.write(&mut outline, 0, node);
    if name_elements(node, &mut names, &mut counts).is_none() {
        return lines.block(&outline.into_string());
    }
    let mut text = String::new();
    for line in outline.into_string().lines() {
        text.push_str(&with_names(line, &names));
        text.push('\n');
    }
    lines.block(&text);
}

/// Gives every numbered element a name that stays when others are added. `None` when a
/// number stands for several elements, as it may in drawings inside a drawing.
fn name_elements(
    node: &Node,
    names: &mut HashMap<String, String>,
    counts: &mut HashMap<String, usize>,
) -> Option<()> {
    for part in node.nodes() {
        if let Some(id) = part.attr(ID) {
            let own = ["instanceName", "name", "typeName", "label"];
            let operand = ["variable", "expression"];
            let name = own
                .iter()
                .find_map(|key| part.attr(key).map(str::to_owned))
                .or_else(|| operand.iter().find_map(|key| part.child_text(key)));
            let name = name.map_or_else(|| part.name.into(), |n| format!("{}({n})", part.name));
            let count = counts.entry(name.clone()).or_default();
            *count += 1;
            let name = if *count == 1 {
                name
            } else {
                format!("{name}#{count}")
            };
            if names.insert(id.to_owned(), name).is_some() {
                return None;
            }
        }
        name_elements(part, names, counts)?;
    }
    Some(())
}

/// Replaces `localId="3"` and `refLocalId="3"` in a line of the outline.
fn with_names(line: &str, names: &HashMap<String, String>) -> String {
    for (key, shown) in [(REFERENCE, "from"), (ID, "is")] {
        let attribute = format!(" {key}=\"");
        if let Some((before, rest)) = line.split_once(&attribute)
            && let Some((id, after)) = rest.split_once('"')
        {
            let name = names.get(id).map_or(id, String::as_str);
            return format!("{before} {shown}=\"{name}\"{after}");
        }
    }
    line.to_owned()
}

/// `localVars`, `InputVars`, `Vars` and so on.
fn is_variable_list(node: &Node) -> bool {
    node.name.ends_with("Vars") && node.nodes().any(is_variable)
}

fn is_variable(node: &Node) -> bool {
    matches!(node.name, "variable" | "Variable")
}

fn variables(lines: &mut Lines, indent: usize, node: &Node) {
    lines.line(indent, &format!("// {}", OUTLINE.inline_head(node)));
    for part in node.nodes() {
        if is_variable(part) {
            variable(lines, indent, part);
        } else {
            OUTLINE.write(lines, indent, part);
        }
    }
}

/// `name AT address : type {attributes} := value // comment`
fn variable(lines: &mut Lines, indent: usize, node: &Node) {
    let mut address = String::new();
    let mut extra = Vec::new();
    for (key, value) in &node.attrs {
        match *key {
            "name" => {}
            "address" => address = format!(" AT {value}"),
            _ => extra.push(format!("{key}={value}")),
        }
    }
    let mut kind = "?".to_owned();
    let mut value = String::new();
    let mut comment = String::new();
    for part in node.nodes() {
        match part.name {
            "type" | "Type" => kind = type_name(Some(part)),
            "initialValue" | "InitialValue" => value = format!(" := {}", initial_value(part)),
            "documentation" | "Documentation" => comment = part.deep_text(),
            "Address" => address = format!(" AT {}", OUTLINE.inline(part)),
            _ => extra.push(OUTLINE.inline(part)),
        }
    }
    extra.sort();
    let name = node.attr("name").unwrap_or("?");
    let line = format!(
        "{name}{address} : {kind}{}{value}{}",
        braces(&extra),
        remark(&comment)
    );
    lines.line(indent, &line);
}

fn initial_value(node: &Node) -> String {
    let simple = node.nodes().next();
    match simple.filter(|v| v.name.eq_ignore_ascii_case("simpleValue")) {
        Some(simple) => simple.attr("value").unwrap_or_default().to_owned(),
        None => node
            .nodes()
            .map(|n| OUTLINE.inline(n))
            .collect::<Vec<_>>()
            .join(" "),
    }
}

/// `BOOL`, `STRING[20]`, `ARRAY[1..5] OF INT`, or an outline of rarer types on one line.
fn type_name(node: Option<&Node>) -> String {
    let Some(node) = node.and_then(|n| n.nodes().next()) else {
        return "?".into();
    };
    match node.name {
        "derived" => node.attr("name").unwrap_or("?").to_owned(),
        "TypeName" => node.text().trim().to_owned(),
        "string" | "wstring" => {
            let length = node.attr("length").map(|l| format!("[{l}]"));
            format!("{}{}", node.name.to_uppercase(), length.unwrap_or_default())
        }
        "pointer" => format!("POINTER TO {}", type_name(node.child("baseType"))),
        "array" => {
            let dimensions: Vec<String> = node
                .all("dimension")
                .map(|d| {
                    let end = |name| d.attr(name).unwrap_or("?");
                    format!("{}..{}", end("lower"), end("upper"))
                })
                .collect();
            let of = type_name(node.child("baseType"));
            format!("ARRAY[{}] OF {of}", dimensions.join(","))
        }
        name if node.children.is_empty() && node.attrs.is_empty() => name.to_owned(),
        _ => OUTLINE.inline(node),
    }
}

fn data_type(node: &Node, out: &mut Output) {
    let name = node.attr("name").unwrap_or("unnamed");
    let mut lines = Lines::default();
    for part in node.nodes() {
        match part.child("struct") {
            Some(members) => members.nodes().for_each(|m| {
                if is_variable(m) {
                    variable(&mut lines, 0, m);
                } else {
                    OUTLINE.write(&mut lines, 0, m);
                }
            }),
            None => OUTLINE.write(&mut lines, 0, part),
        }
    }
    out.add(&["types", name], Lang::Data, lines);
}

/// Variable lists read better as declarations wherever they stand.
fn special(lines: &mut Lines, indent: usize, node: &Node) -> bool {
    let list = is_variable_list(node);
    if list {
        variables(lines, indent, node);
    }
    list
}
