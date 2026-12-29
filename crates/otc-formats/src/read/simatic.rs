//! Siemens TIA Portal Openness exports (SimaticML).
//!
//! Left out: ids, which every export numbers anew, dates, the versions of the XML schemas,
//! and the product list of the PC.
//! Interface attributes with their usual value are left out too, because newer TIA
//! versions no longer write them and an upgrade would otherwise change every line.

mod flgnet;
mod tokens;

use std::collections::HashSet;

use super::out::{Lines, Output, braces, remark};
use super::xml::{Node, Outline};
use crate::Lang;

const OUTLINE: Outline = Outline {
    skip: &[
        "ID",
        "UId",
        "CompositionName",
        "CodeModifiedDate",
        "CompileDate",
        "CreationDate",
        "InterfaceModifiedDate",
        "ModifiedDate",
        "ParameterModified",
        "StructureModified",
        "xmlns",
    ],
    special: |_, _, _| false,
};

/// Longer member names come only from hostile files.
const LONGEST_PATH: usize = 2000;

pub fn read(root: &Node, out: &mut Output) -> Result<(), String> {
    out.tool = root
        .child("Engineering")
        .and_then(|e| e.attr("version"))
        .map(|v| format!("TIA Portal {v}"));
    out.protected = root.find(&is_protection_mark).is_some();
    let mut found = false;
    for object in root.nodes() {
        match object.name {
            "Engineering" | "DocumentInfo" => continue,
            "SW.Tags.PlcTagTable" => tag_table(object, out),
            name if name.starts_with("SW.Blocks.") || name.starts_with("SW.Types.") => {
                block(object, out);
            }
            _ => {
                let mut lines = Lines::default();
                OUTLINE.write(&mut lines, 0, object);
                out.add(&[&name_of(object), "object"], Lang::Plain, lines);
            }
        }
        found = true;
    }
    if found {
        Ok(())
    } else {
        Err("the export holds no object".into())
    }
}

fn is_protection_mark(node: &Node) -> bool {
    node.name.contains("KnowHowProtect") && node.text().trim().eq_ignore_ascii_case("true")
}

fn attribute(object: &Node, name: &str) -> Option<String> {
    object.child("AttributeList")?.child_text(name)
}

fn name_of(object: &Node) -> String {
    attribute(object, "Name").unwrap_or_else(|| "unnamed".into())
}

/// Title or comment of an object, with the language when there are several.
fn multilingual(object: &Node, composition: &str) -> String {
    let Some(text) = object.child("ObjectList").and_then(|list| {
        list.nodes()
            .find(|n| n.attr("CompositionName") == Some(composition))
    }) else {
        return String::new();
    };
    let mut texts: Vec<(String, String)> = text
        .child("ObjectList")
        .into_iter()
        .flat_map(Node::nodes)
        .filter_map(|item| {
            let culture = attribute(item, "Culture").unwrap_or_default();
            Some((culture, attribute(item, "Text")?))
        })
        .collect();
    texts.sort();
    join_languages(texts)
}

fn join_languages(texts: Vec<(String, String)>) -> String {
    match &texts[..] {
        [(_, only)] => only.clone(),
        _ => texts
            .iter()
            .map(|(culture, text)| format!("[{culture}] {text}"))
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

fn block(object: &Node, out: &mut Output) {
    let name = name_of(object);
    let mut info = Lines::default();
    let mut interface = Lines::default();
    let kind = object.name.rsplit('.').next().unwrap_or(object.name);
    info.line(0, &format!("type: {kind}"));
    info.comment(0, &multilingual(object, "Title"));
    info.comment(0, &multilingual(object, "Comment"));
    let mut settings = Vec::new();
    for part in object
        .child("AttributeList")
        .into_iter()
        .flat_map(Node::nodes)
    {
        match part.name {
            "Name" => {}
            "Interface" => sections(part, "", &mut interface),
            _ => {
                let mut lines = Lines::default();
                OUTLINE.write(&mut lines, 0, part);
                settings.push(lines.into_string());
            }
        }
    }
    settings.sort_unstable();
    for setting in settings {
        info.block(&setting);
    }
    let mut networks = Vec::new();
    for part in object.child("ObjectList").into_iter().flat_map(Node::nodes) {
        match part.name {
            "MultilingualText" => {}
            "SW.Blocks.CompileUnit" => networks.push(part),
            _ => OUTLINE.write(&mut info, 0, part),
        }
    }
    if is_protected(object) {
        info.line(
            0,
            "know-how protected: only the public interface is in the export",
        );
    }
    out.add(&[&name, "properties"], Lang::Plain, info);
    out.add(&[&name, "interface"], Lang::Data, interface);
    write_networks(&name, &networks, out);
}

fn is_protected(object: &Node) -> bool {
    object.find(&is_protection_mark).is_some()
}

/// The program of a network, in the element named after its language.
fn source<'n, 'a>(unit: &'n Node<'a>) -> Option<&'n Node<'a>> {
    let list = unit.child("AttributeList")?;
    list.child("NetworkSource")?.nodes().next()
}

/// Networks go to one text per language. In a block with drawn networks or with several
/// languages the ladder text holds a note in the place of the others, so that the order
/// stays visible.
fn write_networks(name: &str, units: &[&Node], out: &mut Output) {
    let languages: HashSet<&str> = units
        .iter()
        .filter_map(|u| source(u))
        .map(|s| s.name)
        .collect();
    let drawn = languages.contains("FlgNet") || languages.len() > 1;
    let mut ladder = Lines::default();
    let mut st = Lines::default();
    let mut il = Lines::default();
    let mut other = Lines::default();
    for unit in units {
        let content = source(unit);
        let (target, file) = match content.map(|c| c.name) {
            None if !drawn => (&mut other, ""),
            None | Some("FlgNet") => (&mut ladder, ""),
            Some("StructuredText") => (&mut st, "networks.st"),
            Some("StatementList") => (&mut il, "networks.il"),
            Some(_) => (&mut other, "networks.txt"),
        };
        let mut heading = Lines::default();
        heading.comment(0, &multilingual(unit, "Title"));
        heading.comment(0, &multilingual(unit, "Comment"));
        let heading = heading.into_string();
        target.block(&heading);
        match content {
            Some(net) if net.name == "FlgNet" => target.block(&format!("{};", flgnet::rung(net))),
            Some(text) if text.name == "StructuredText" => {
                target.block(&tokens::structured_text(text));
            }
            Some(list) if list.name == "StatementList" => {
                target.block(&tokens::statement_list(list));
            }
            Some(net) => OUTLINE.write(target, 0, net),
            None => target.line(0, if drawn { ";" } else { "(empty network)" }),
        }
        if drawn && !file.is_empty() {
            ladder.block(&heading);
            ladder.line(0, &format!("{{ see {file} }};"));
        }
    }
    let path = [name, "networks"];
    out.add(&path, Lang::Ladder, ladder);
    out.add(&path, Lang::St, st);
    out.add(&path, Lang::Il, il);
    out.add(&path, Lang::Plain, other);
}

/// Sections of an interface, or the members of a structured type inside a member.
fn sections(node: &Node, path: &str, lines: &mut Lines) {
    for part in node.nodes() {
        match part.name {
            "Sections" => sections(part, path, lines),
            "Section" => {
                let title = part.attr("Name").unwrap_or("None");
                if title != "None" && part.nodes().next().is_some() {
                    lines.line(0, &format!("// {title}"));
                }
                sections(part, path, lines);
            }
            "Member" => member(part, path, lines),
            _ => OUTLINE.write(lines, 1, part),
        }
    }
}

/// `path.name : type {attributes} := start value // comment`, then its own members.
fn member(node: &Node, path: &str, lines: &mut Lines) {
    let name = node.attr("Name").unwrap_or("?");
    let path = match path {
        "" => name.to_owned(),
        _ if path.len() > LONGEST_PATH => {
            return lines.line(1, "(members with very long names are not listed)");
        }
        _ => format!("{path}.{name}"),
    };
    if lines.is_full() {
        return;
    }
    let start = node.child_text("StartValue");
    let line = format!(
        "{path} : {}{}{}{}",
        node.attr("Datatype").unwrap_or("?"),
        member_attributes(node),
        start.map(|v| format!(" := {v}")).unwrap_or_default(),
        member_comment(node)
    );
    lines.line(0, &line);
    for part in node.nodes() {
        match part.name {
            "StartValue" | "Comment" | "AttributeList" => {}
            "Member" => member(part, &path, lines),
            "Sections" => sections(part, &path, lines),
            "Subelement" => {
                let index = part.attr("Path").unwrap_or("?");
                let value = part.child_text("StartValue");
                let value = value.map(|v| format!(" := {v}")).unwrap_or_default();
                let line = format!("{path}[{index}]{value}{}", member_comment(part));
                lines.line(0, &line);
            }
            _ => OUTLINE.write(lines, 1, part),
        }
    }
}

fn member_attributes(node: &Node) -> String {
    const USUAL: [(&str, &str); 10] = [
        ("ExternalAccessible", "true"),
        ("ExternalVisible", "true"),
        ("ExternalWritable", "true"),
        ("UserVisible", "true"),
        ("UserReadOnly", "false"),
        ("UserDeletable", "true"),
        ("SetPoint", "false"),
        ("Accessibility", "Public"),
        ("Remanence", "NonRetain"),
        ("Informative", "false"),
    ];
    let own = node
        .attrs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), v.to_string()));
    let listed = node
        .child("AttributeList")
        .into_iter()
        .flat_map(Node::nodes)
        .map(|a| {
            let name = a.attr("Name").unwrap_or(a.name).to_owned();
            (name, a.text().trim().to_owned())
        });
    let mut attrs: Vec<String> = own
        .chain(listed)
        .filter(|(k, v)| {
            !matches!(k.as_str(), "Name" | "Datatype") && !USUAL.contains(&(k.as_str(), v.as_str()))
        })
        .map(|(k, v)| format!("{k}={v}"))
        .collect();
    attrs.sort();
    braces(&attrs)
}

fn member_comment(node: &Node) -> String {
    let Some(comment) = node.child("Comment") else {
        return String::new();
    };
    let mut texts: Vec<(String, String)> = comment
        .nodes()
        .map(|t| {
            let lang = t.attr("Lang").unwrap_or_default().to_owned();
            (lang, t.text().trim().to_owned())
        })
        .filter(|(_, text)| !text.is_empty())
        .collect();
    texts.sort();
    remark(&join_languages(texts))
}

/// `name AT address : type // comment`, in alphabetical order.
fn tag_table(object: &Node, out: &mut Output) {
    let mut lines = Vec::new();
    for tag in object.child("ObjectList").into_iter().flat_map(Node::nodes) {
        if tag.name == "MultilingualText" {
            continue;
        }
        let mut address = String::new();
        let mut kind = "?".to_owned();
        let mut value = String::new();
        let mut extra = Vec::new();
        for part in tag.child("AttributeList").into_iter().flat_map(Node::nodes) {
            let text = part.text().trim().to_owned();
            match part.name {
                "Name" => {}
                "LogicalAddress" => address = format!(" AT {text}"),
                "DataTypeName" => kind = text,
                "Value" => value = format!(" := {text}"),
                name if name.starts_with("External") && text == "true" => {}
                name => extra.push(format!("{name}={text}")),
            }
        }
        extra.sort();
        let extra = braces(&extra);
        let comment = remark(&multilingual(tag, "Comment"));
        lines.push(format!(
            "{}{address} : {kind}{extra}{value}{comment}",
            name_of(tag)
        ));
    }
    let mut table = Lines::default();
    table.sorted(lines);
    let name = name_of(object);
    out.add(&["tags", &name], Lang::Data, table);
}
