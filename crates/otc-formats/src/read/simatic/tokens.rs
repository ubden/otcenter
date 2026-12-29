//! Operands, and program text that the export splits into tokens.

use super::OUTLINE;
use crate::read::xml::Node;

/// `#local`, `"Global".member[2]`, a constant, an address or a call.
pub fn access(node: &Node) -> String {
    for part in node.nodes() {
        match part.name {
            "Symbol" => return symbol(part, node.attr("Scope").unwrap_or_default()),
            "Constant" => return constant(part, node.attr("Scope").unwrap_or_default()),
            "Address" => return address(part),
            "Label" => return part.attr("Name").unwrap_or("?").to_owned(),
            "CallInfo" => return call(part),
            "Instruction" => {
                let name = part.attr("Name").unwrap_or("?");
                return format!("{name}{}", tokens(part));
            }
            _ => {}
        }
    }
    OUTLINE.inline(node)
}

/// The components of a symbol. SCL exports write the dots and brackets as tokens, the
/// other languages leave them out.
pub fn symbol(node: &Node, scope: &str) -> String {
    let mut out = String::new();
    let mut after_component = false;
    for part in node.nodes() {
        match part.name {
            "Component" => {
                if after_component {
                    out.push('.');
                }
                component(part, scope, &mut out);
            }
            "Token" => out.push_str(part.attr("Text").unwrap_or_default()),
            _ => {}
        }
        after_component = part.name == "Component";
    }
    out
}

fn component(node: &Node, scope: &str, out: &mut String) {
    let name = node.attr("Name").unwrap_or("?");
    let first = out.is_empty();
    if first && scope.starts_with("Local") {
        out.push('#');
    }
    let plain = name.chars().all(|c| c.is_alphanumeric() || c == '_');
    let marked = node
        .nodes()
        .any(|a| a.attr("Name") == Some("HasQuotes") && a.text().trim() == "true");
    if marked || !plain || (first && scope.starts_with("Global")) {
        out.push_str(&quoted(name));
    } else {
        out.push_str(name);
    }
    if node.child("Token").is_some() {
        out.push_str(&tokens(node));
    } else {
        if matches!(
            node.attr("AccessModifier"),
            Some("Reference" | "ReferenceToArray")
        ) {
            out.push('^');
        }
        let index: Vec<String> = node.all("Access").map(access).collect();
        if !index.is_empty() {
            out.push_str(&format!("[{}]", index.join(",")));
        }
    }
    if let Some(slice) = node.attr("SliceAccessModifier").filter(|s| *s != "undef") {
        out.push_str(&format!(".%{}", slice.to_uppercase()));
    }
    match node.attr("SimpleAccessModifier") {
        None | Some("None") => {}
        Some("Periphery") => out.push_str(":P"),
        Some(other) => out.push_str(&format!(":{other}")),
    }
}

fn quoted(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "$\""))
}

fn constant(node: &Node, scope: &str) -> String {
    match (node.child_text("ConstantValue"), node.attr("Name")) {
        (Some(value), _) => value,
        (None, Some(name)) if scope.starts_with("Local") => format!("#{name}"),
        (None, Some(name)) => quoted(name),
        (None, None) => "?".into(),
    }
}

/// `%M1.0`, `%DB5.DBW2`; anything unusual is shown with its attributes.
fn address(node: &Node) -> String {
    let area = match node.attr("Area") {
        Some("Input") => "I",
        Some("Output") => "Q",
        Some("Memory") => "M",
        Some("DB") => "DB",
        _ => return OUTLINE.inline(node),
    };
    let width = match node.attr("Type") {
        Some("Bool") => 'X',
        Some("Byte" | "Char" | "SInt" | "USInt") => 'B',
        Some("Word" | "Int" | "UInt") => 'W',
        Some("DWord" | "DInt" | "UDInt" | "Real" | "Time") => 'D',
        _ => return OUTLINE.inline(node),
    };
    let Some(offset) = node.attr("BitOffset").and_then(|o| o.parse::<u64>().ok()) else {
        return OUTLINE.inline(node);
    };
    let block = match (area, node.attr("BlockNumber")) {
        ("DB", Some(number)) => format!("DB{number}."),
        _ => String::new(),
    };
    let width_text = match (area, width) {
        ("DB", _) | (_, 'B' | 'W' | 'D') => width.to_string(),
        _ => String::new(),
    };
    let bit = match width {
        'X' => format!(".{}", offset % 8),
        _ => String::new(),
    };
    format!("%{block}{area}{width_text}{}{bit}", offset / 8)
}

/// A block call. SCL exports hold the brackets as tokens; for STL they are added here.
fn call(node: &Node) -> String {
    let name = quoted(node.attr("Name").unwrap_or("?"));
    let instance = node.child("Instance").map(instance);
    if node.child("Token").is_some() {
        return format!("{}{}", instance.unwrap_or(name), tokens(node));
    }
    let parameters: Vec<String> = node
        .all("Parameter")
        .map(|p| {
            let value = p.child("Access").map(access).unwrap_or_default();
            format!("{} := {value}", p.attr("Name").unwrap_or("?"))
        })
        .collect();
    let instance = instance.map(|i| format!(", {i}")).unwrap_or_default();
    format!("{name}{instance} ({})", parameters.join(", "))
}

pub fn instance(node: &Node) -> String {
    symbol(node, node.attr("Scope").unwrap_or_default())
}

pub fn structured_text(node: &Node) -> String {
    tokens(node)
}

fn tokens(node: &Node) -> String {
    let mut out = String::new();
    for part in node.nodes() {
        match part.name {
            "Token" => out.push_str(part.attr("Text").unwrap_or_default()),
            "Blank" => out.push_str(&" ".repeat(count(part))),
            "NewLine" => out.push_str(&"\n".repeat(count(part))),
            "Access" => out.push_str(&access(part)),
            "Text" => out.push_str(&part.text()),
            "LineComment" => out.push_str(&format!("//{}", part.deep_text())),
            "Comment" => out.push_str(&format!("(*{}*)", part.deep_text())),
            "Parameter" | "NamelessParameter" => {
                out.push_str(part.attr("Name").unwrap_or_default());
                out.push_str(&tokens(part));
            }
            // Printed by the caller, or only a note of the editor.
            "Instance" | "BooleanAttribute" | "IntegerAttribute" | "StringAttribute" => {}
            _ => out.push_str(&format!("<{}>", OUTLINE.inline(part))),
        }
    }
    out
}

/// Repeated blanks and line feeds, within reason.
fn count(node: &Node) -> usize {
    let number = node.attr("Num").and_then(|n| n.parse().ok());
    number.unwrap_or(1).min(200)
}

/// One STL statement per line.
pub fn statement_list(node: &Node) -> String {
    let mut out = String::new();
    for statement in node.nodes() {
        let mut parts = Vec::new();
        for part in statement.nodes() {
            match part.name {
                "LabelDeclaration" => {
                    let label = part.child("Label").and_then(|l| l.attr("Name"));
                    parts.push(format!("{}:", label.unwrap_or("?")));
                }
                "StlToken" => match part.attr("Text").unwrap_or_default() {
                    "EMPTY_LINE" | "COMMENT" => {}
                    text => parts.push(text.to_owned()),
                },
                "Access" => parts.push(access(part)),
                "LineComment" | "Comment" => {
                    let text = part.deep_text();
                    let lines: Vec<_> = text.lines().map(|l| format!("// {}", l.trim())).collect();
                    parts.push(lines.join("\n"));
                }
                "Blank" | "NewLine" => {}
                _ => parts.push(OUTLINE.inline(part)),
            }
        }
        out.push_str(&parts.join(" "));
        out.push('\n');
    }
    out
}
