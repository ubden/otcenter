//! Schneider Control Expert (Unity Pro) XEF exports.
//!
//! No schema is public. The element names used here come from general knowledge of the
//! format, so every element that is not recognised is printed as it stands.
//! Left out: product and date of the export, and the dates of the last save. A block without
//! its program keeps its date, which is then the only sign of a change.

use super::out::{Lines, Output, braces, remark};
use super::xml::{Node, Outline};
use crate::Lang;

const OUTLINE: Outline = Outline {
    skip: &["dateTime"],
    ..Outline::PLAIN
};

pub fn read(root: &Node, out: &mut Output) -> Result<(), String> {
    let mut sections = Lines::default();
    let mut lists = Vec::new();
    for part in root.nodes() {
        match part.name {
            "fileHeader" => {
                out.tool = part.attr("product").map(|p| p.trim().to_owned());
            }
            "contentHeader" => {
                let mut lines = Lines::default();
                OUTLINE.write(&mut lines, 0, part);
                out.add(&["project"], Lang::Plain, lines);
            }
            "program" => program(part, &mut sections, out),
            "dataBlock" => lists.extend(part.nodes().map(variable)),
            "DDTSource" => data_type(part, out),
            "FBSource" => function_block(part, out),
            name => {
                let mut lines = Lines::default();
                OUTLINE.write(&mut lines, 0, part);
                out.add(&["settings", name], Lang::Plain, lines);
            }
        }
    }
    lists.sort_unstable();
    let mut variables = Lines::default();
    for text in lists {
        variables.block(&text);
    }
    out.add(&["variables"], Lang::Data, variables);
    out.add(&["sections"], Lang::Plain, sections);
    Ok(())
}

/// Lists the section with its settings in the order of execution and writes its body to a
/// text of its own.
fn program(node: &Node, sections: &mut Lines, out: &mut Output) {
    let identity = node.child("identProgram");
    let name = identity.and_then(|i| i.attr("name")).unwrap_or("unnamed");
    match identity {
        Some(identity) => sections.line(0, &OUTLINE.inline(identity)),
        None => sections.line(0, "section without a name"),
    }
    for part in node.nodes().filter(|n| n.name != "identProgram") {
        if is_body(part) {
            body(part, &["programs", name], out);
        } else {
            OUTLINE.write(sections, 1, part);
        }
    }
}

/// `STSource`, `LDSource` and so on.
fn is_body(node: &Node) -> bool {
    node.name.ends_with("Source")
}

/// Text languages as text, drawings as an outline.
fn body(node: &Node, path: &[&str], out: &mut Output) {
    let mut lines = Lines::default();
    let lang = match node.name {
        "STSource" => Lang::St,
        "ILSource" => Lang::Il,
        _ => Lang::Plain,
    };
    if lang != Lang::Plain && node.nodes().next().is_none() {
        lines.block(&node.text());
        out.add(path, lang, lines);
    } else {
        OUTLINE.write(&mut lines, 0, node);
        out.add(path, Lang::Plain, lines);
    }
}

/// `name AT address : type {attributes} := value // comment` and what else is known.
fn variable(node: &Node) -> String {
    let mut lines = Lines::default();
    let Some(name) = node.attr("name") else {
        OUTLINE.write(&mut lines, 0, node);
        return lines.into_string();
    };
    let address = node.attr("topologicalAddress").filter(|a| !a.is_empty());
    let address = address.map(|a| format!(" AT {a}")).unwrap_or_default();
    let mut extra: Vec<String> = node
        .attrs
        .iter()
        .filter(|(k, _)| !matches!(*k, "name" | "typeName" | "topologicalAddress"))
        .map(|(k, v)| format!("{k}={v}"))
        .collect();
    extra.extend(node.all("attribute").map(|a| {
        let name = a.attr("name").unwrap_or("?");
        format!("{name}={}", a.attr("value").unwrap_or_default())
    }));
    extra.sort();
    let value = node.child("variableInit").and_then(|v| v.attr("value"));
    lines.line(
        0,
        &format!(
            "{name}{address} : {}{}{}{}",
            node.attr("typeName").unwrap_or("?"),
            braces(&extra),
            value.map(|v| format!(" := {v}")).unwrap_or_default(),
            remark(&node.child_text("comment").unwrap_or_default())
        ),
    );
    for part in node.nodes() {
        if !matches!(part.name, "comment" | "variableInit" | "attribute") {
            OUTLINE.write(&mut lines, 1, part);
        }
    }
    lines.into_string()
}

/// Members keep their order, which decides the memory layout.
fn data_type(node: &Node, out: &mut Output) {
    let name = node.attr("DDTName").unwrap_or("unnamed");
    let mut lines = Lines::default();
    lines.line(0, &format!("// {}", OUTLINE.inline_head(node)));
    for part in node.nodes() {
        if part.name == "structure" {
            part.nodes().for_each(|v| lines.block(&variable(v)));
        } else {
            OUTLINE.write(&mut lines, 0, part);
        }
    }
    out.add(&["types", name], Lang::Data, lines);
}

fn function_block(node: &Node, out: &mut Output) {
    let name = node.attr("nameOfFBType").unwrap_or("unnamed");
    let mut interface = Lines::default();
    let mut other = Lines::default();
    other.line(0, &OUTLINE.inline_head(node));
    let mut has_program = false;
    for part in node.nodes() {
        if part.name == "FBProgram" {
            has_program = true;
            other.line(0, &OUTLINE.inline_head(part));
            let section = part.attr("name").unwrap_or("program");
            for item in part.nodes() {
                if is_body(item) {
                    body(item, &["blocks", name, section], out);
                } else {
                    OUTLINE.write(&mut other, 0, item);
                }
            }
        } else if part.all("variables").next().is_some() {
            interface.line(0, &format!("// {}", part.name));
            part.nodes().for_each(|v| interface.block(&variable(v)));
        } else {
            OUTLINE.write(&mut other, 0, part);
        }
    }
    if !has_program {
        let date = node.attr("dateTime").unwrap_or("unknown");
        other.line(
            0,
            &format!("The export holds no program for this block. Last change: {date}"),
        );
    }
    out.add(&["blocks", name, "interface"], Lang::Data, interface);
    out.add(&["blocks", name, "properties"], Lang::Plain, other);
}
