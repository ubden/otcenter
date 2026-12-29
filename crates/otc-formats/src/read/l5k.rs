//! Rockwell Logix Designer L5K, the text form of L5X.
//!
//! The text stays as it is, except for the header comment, whose dates and owner change
//! with every export, for encoded content, and for source keys.

use super::out::{Lines, Output};
use crate::Lang;

pub fn read(source: &str, out: &mut Output) {
    let mut text = String::with_capacity(source.len());
    let mut header = source.starts_with("(*");
    let mut encoded: Option<Attributes> = None;
    for line in source.lines() {
        let start = line.trim_start();
        let is_end = start.starts_with("END_ENCODED_DATA");
        if encoded.as_ref().is_some_and(|a| !a.is_open()) && !is_end {
            continue;
        }
        if header {
            header = !line.trim_end().ends_with("*)");
            match start
                .split_once(":=")
                .map(|(key, value)| (key.trim(), value.trim()))
            {
                Some(("Version", value)) => {
                    out.tool = Some(value.to_owned());
                    continue;
                }
                Some(("Exported" | "Owner", _)) => continue,
                _ => {}
            }
        }
        match without_source_key(line) {
            Some(line) => {
                out.protected = true;
                push(&mut text, &line);
            }
            None => push(&mut text, line),
        }
        if is_end {
            encoded = None;
        } else if start.starts_with("ENCODED_DATA") {
            out.protected = true;
            encoded = Some(Attributes::default());
        }
        if let Some(attributes) = &mut encoded {
            attributes.follow(line);
            if !attributes.is_open() {
                push(&mut text, "(* source protection, content left out *)");
            }
        }
    }
    let mut lines = Lines::default();
    lines.block(&text);
    out.add(&["source"], Lang::Plain, lines);
}

/// The name, description and other attributes in brackets before encoded content. They can
/// be read and may go over several lines.
#[derive(Default)]
struct Attributes {
    depth: usize,
    in_text: bool,
}

impl Attributes {
    fn is_open(&self) -> bool {
        self.depth > 0
    }

    fn follow(&mut self, line: &str) {
        let mut chars = line.chars();
        while let Some(c) = chars.next() {
            match c {
                '$' if self.in_text => drop(chars.next()),
                '"' => self.in_text = !self.in_text,
                _ if self.in_text => {}
                '(' => self.depth += 1,
                ')' => self.depth = self.depth.saturating_sub(1),
                _ => {}
            }
        }
    }
}

/// The line with the values of `SourceKey := "..."` and `EncodedSourceKey := "..."`
/// replaced, or `None` when there are none.
fn without_source_key(line: &str) -> Option<String> {
    let mut out = String::new();
    let mut rest = line;
    let mut found = false;
    while let Some((before, after)) = rest.split_once("SourceKey") {
        out.push_str(before);
        out.push_str("SourceKey");
        rest = after;
        let value = after.trim_start().strip_prefix(":=").map(str::trim_start);
        if let Some(value) = value.and_then(|v| v.strip_prefix('"')) {
            out.push_str(" := (not shown)");
            rest = value.split_once('"').map_or("", |v| v.1);
            found = true;
        }
    }
    found.then(|| out + rest)
}

fn push(text: &mut String, line: &str) {
    text.push_str(line);
    text.push('\n');
}
