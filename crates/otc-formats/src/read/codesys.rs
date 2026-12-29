//! CODESYS `.export` files, the native XML form of project objects.
//!
//! The format is not documented. Objects are nested name and value pairs; the ones that
//! describe a program unit hold its text in `TextDocument` parts. The texts are written
//! on their own, everything else as an outline. Left out: time stamps, and the ids of
//! program lines.

use std::collections::HashMap;

use super::out::{Lines, Output};
use super::xml::{Child, Node, Outline};
use crate::Lang;

const OUTLINE: Outline = Outline { skip: &[], special };

/// Folders inside folders; also stops at objects that name each other as parent.
const MAX_FOLDERS: usize = 30;

pub fn read(root: &Node, out: &mut Output) -> Result<(), String> {
    let mut objects = Vec::new();
    let mut others = Vec::new();
    if !collect(root, &mut objects, &mut others) {
        others.push(root);
    }
    let mut lines = Lines::default();
    for part in others {
        OUTLINE.write(&mut lines, 0, part);
    }
    out.add(&["document"], Lang::Plain, lines);
    let by_guid: HashMap<String, &Object> = objects
        .iter()
        .filter_map(|o| Some((value(o.meta, "Guid")?, o)))
        .collect();
    for object in &objects {
        let mut path = vec![object.name()];
        let mut parent = value(object.meta, "ParentGuid");
        while let Some(folder) = parent.and_then(|guid| by_guid.get(&guid))
            && path.len() < MAX_FOLDERS
        {
            path.push(folder.name());
            parent = value(folder.meta, "ParentGuid");
        }
        path.push("objects".into());
        path.reverse();
        let path: Vec<&str> = path.iter().map(String::as_str).collect();
        write_object(object, &path, out);
    }
    Ok(())
}

struct Object<'n, 'a> {
    meta: &'n Node<'a>,
    /// The entry with description and content.
    entry: &'n Node<'a>,
}

impl Object<'_, '_> {
    fn name(&self) -> String {
        value(self.meta, "Name").unwrap_or_else(|| "unnamed".into())
    }
}

fn is_named(node: &Node, name: &str) -> bool {
    node.attr("Name") == Some(name)
}

fn value(node: &Node, name: &str) -> Option<String> {
    let text = node.nodes().find(|n| is_named(n, name))?.text();
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// Finds the objects, and next to them the parts without any. Returns whether the node
/// holds an object.
fn collect<'n, 'a>(
    node: &'n Node<'a>,
    objects: &mut Vec<Object<'n, 'a>>,
    others: &mut Vec<&'n Node<'a>>,
) -> bool {
    if let Some(meta) = node.nodes().find(|n| is_named(n, "MetaObject")) {
        objects.push(Object { meta, entry: node });
        return true;
    }
    let mut empty = Vec::new();
    for part in node.nodes() {
        if !collect(part, objects, others) {
            empty.push(part);
        }
    }
    let found = empty.len() < node.nodes().count();
    if found {
        others.extend(empty);
    }
    found
}

fn write_object(object: &Object, path: &[&str], out: &mut Output) {
    let mut documents = Vec::new();
    collect_documents(object.entry, &mut documents);
    let mut st = Lines::default();
    for document in documents {
        if !st.is_empty() {
            st.line(0, "");
        }
        st.block(&document_text(document));
    }
    out.add(path, Lang::St, st);
    let mut rest = Lines::default();
    OUTLINE.write_children(&mut rest, 0, object.entry);
    out.add(path, Lang::Plain, rest);
}

/// Declaration first, whatever the order in the file.
fn collect_documents<'n, 'a>(node: &'n Node<'a>, documents: &mut Vec<&'n Node<'a>>) {
    let (first, others): (Vec<_>, Vec<_>) = node.nodes().partition(|n| is_named(n, "Interface"));
    for part in first.into_iter().chain(others) {
        if is_named(part, "TextDocument") {
            documents.push(part);
        } else {
            collect_documents(part, documents);
        }
    }
}

fn document_text(document: &Node) -> String {
    if let Some(blob) = document
        .nodes()
        .find(|n| is_named(n, "TextBlobForSerialisation"))
    {
        return blob.text().into_owned();
    }
    let mut lines = Vec::new();
    collect_lines(document, &mut lines);
    lines.join("\n")
}

fn collect_lines(node: &Node, lines: &mut Vec<String>) {
    for part in node.nodes() {
        if is_named(part, "Text") {
            lines.push(part.text().into_owned());
        } else {
            collect_lines(part, lines);
        }
    }
}

fn special(lines: &mut Lines, indent: usize, node: &Node) -> bool {
    // A document in an unknown form gives no text and is printed like everything else.
    if is_named(node, "TextDocument") && !document_text(node).trim().is_empty() {
        lines.line(indent, "TextDocument: written as structured text");
        return true;
    }
    let has_content = matches!(node.children[..], [Child::Text(_)]);
    is_named(node, "Timestamp") && has_content
}
