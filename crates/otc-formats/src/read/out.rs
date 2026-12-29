//! Collects the derived texts of one file.

use std::collections::HashMap;
use std::fmt::Write;

use otc_core::sha256_hex;

use crate::{DerivedText, Lang, Reading};

/// Limit for all derived text of one file, so that a small hostile file cannot grow
/// without end.
pub const MAX_OUTPUT: usize = 256 << 20;

/// Deeper levels are not indented further.
const MAX_INDENT: usize = 32;

/// A text that is built line by line. Nothing written to it can fake a line of its own.
#[derive(Default)]
pub struct Lines {
    text: String,
}

impl Lines {
    /// Readers stop when this is true; [`Output::finish`] then reports the error.
    pub fn is_full(&self) -> bool {
        self.text.len() > MAX_OUTPUT
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn into_string(self) -> String {
        self.text
    }

    pub fn line(&mut self, indent: usize, text: &str) {
        if self.is_full() {
            return;
        }
        self.text
            .extend(std::iter::repeat_n("  ", indent.min(MAX_INDENT)));
        if text.contains(char::is_control) {
            self.text
                .push_str(text.replace(char::is_control, " ").trim_end());
        } else {
            self.text.push_str(text.trim_end());
        }
        self.text.push('\n');
    }

    /// Every line of the text behind a marker such as `//`.
    pub fn marked(&mut self, indent: usize, marker: &str, text: &str) {
        for line in text.trim_end().lines() {
            self.line(indent, &format!("{marker} {line}"));
        }
    }

    pub fn comment(&mut self, indent: usize, text: &str) {
        self.marked(indent, "//", text);
    }

    /// Program text as the user wrote it, tidied.
    pub fn block(&mut self, text: &str) {
        if !self.is_full() {
            self.text.push_str(&super::text::tidy(text));
        }
    }

    /// Adds lines whose order has no meaning in the order of their text.
    pub fn sorted(&mut self, mut lines: Vec<String>) {
        lines.sort_unstable();
        for line in lines {
            self.line(0, &line);
        }
    }
}

#[cfg(test)]
impl Lines {
    pub fn as_str(&self) -> &str {
        &self.text
    }
}

/// ` // text` for the end of a line, or nothing.
pub fn remark(text: &str) -> String {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    match lines.is_empty() {
        true => String::new(),
        false => format!(" // {}", lines.join(" / ")),
    }
}

/// ` {a, b}` for attributes behind a type, or nothing.
pub fn braces(items: &[String]) -> String {
    match items.is_empty() {
        true => String::new(),
        false => format!(" {{{}}}", items.join(", ")),
    }
}

#[derive(Default)]
pub struct Output {
    texts: Vec<DerivedText>,
    /// Paths in lower case, with the last number given to a text of the same name.
    used: HashMap<String, usize>,
    size: usize,
    pub protected: bool,
    pub tool: Option<String>,
}

impl Output {
    /// Adds a text unless it is empty. The path parts may be any names from the file.
    pub fn add(&mut self, path: &[&str], lang: Lang, body: Lines) {
        let parts: Vec<String> = path.iter().map(|p| safe_name(p)).collect();
        self.push(parts.join("/"), lang, body.text);
    }

    /// Takes over the texts of a file found inside this one.
    pub fn nest(&mut self, folder: &str, inner: Output) {
        let folder: Vec<String> = folder
            .split(['/', '\\'])
            .filter(|p| !p.is_empty())
            .map(safe_name)
            .collect();
        for text in inner.texts {
            let path = text
                .path
                .rsplit_once('.')
                .map_or(text.path.as_str(), |p| p.0);
            self.push(format!("{}/{path}", folder.join("/")), text.lang, text.body);
        }
        self.protected |= inner.protected;
        self.tool = self.tool.take().or(inner.tool);
    }

    fn push(&mut self, stem: String, lang: Lang, body: String) {
        // Beyond the limit nothing is kept, because `finish` reports an error anyway.
        if body.trim().is_empty() || self.size > MAX_OUTPUT {
            return;
        }
        self.size += body.len();
        let extension = match lang {
            Lang::Ladder => "ladder",
            Lang::St => "st",
            Lang::Il => "il",
            Lang::Data => "data",
            Lang::Plain => "txt",
        };
        // Windows and TIA Portal treat names that differ only in case as the same name.
        let mut path = format!("{stem}.{extension}");
        let mut key = path.to_lowercase();
        if let Some(&last) = self.used.get(&key) {
            let first = key.clone();
            let mut number = last;
            while self.used.contains_key(&key) {
                number += 1;
                path = format!("{stem} ({number}).{extension}");
                key = path.to_lowercase();
            }
            self.used.insert(first, number);
        }
        self.used.insert(key, 1);
        self.texts.push(DerivedText { path, lang, body });
    }

    pub fn finish(mut self) -> Result<Reading, String> {
        if self.size > MAX_OUTPUT {
            return Err(format!(
                "the readable content is larger than {} MB",
                MAX_OUTPUT >> 20
            ));
        }
        self.texts.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(Reading {
            texts: self.texts,
            protected: self.protected,
            tool: self.tool,
        })
    }
}

/// One part of a path that is valid on every system and cannot leave its folder.
fn safe_name(name: &str) -> String {
    const LONGEST: usize = 100;
    let mut safe: String = name
        .trim()
        .chars()
        .map(|c| {
            if c.is_control() || "/\\:*?\"<>|".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    if safe.chars().count() > LONGEST {
        safe = safe.chars().take(LONGEST - 9).collect();
        let _ = write!(safe, "~{}", &sha256_hex(name.as_bytes())[..8]);
    }
    let stem = safe
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase();
    let device = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.ends_with(|c: char| c.is_ascii_digit()));
    if safe.is_empty() || safe.starts_with('.') || device {
        safe.insert(0, '_');
    }
    if safe.ends_with(['.', ' ']) {
        safe.push('_');
    }
    safe
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_from_files_cannot_become_dangerous_paths() {
        assert_eq!(safe_name("Conveyor 1"), "Conveyor 1");
        assert_eq!(safe_name("../../etc/passwd"), "_.._.._etc_passwd");
        assert_eq!(safe_name(".."), "_.._");
        assert_eq!(safe_name("C:\\x"), "C__x");
        assert_eq!(safe_name("nul"), "_nul");
        assert_eq!(safe_name("com1.st"), "_com1.st");
        assert_eq!(safe_name(""), "_");
        assert_eq!(safe_name("a\nb"), "a_b");
        assert_eq!(safe_name(&"ş".repeat(500)).chars().count(), 100);
    }

    #[test]
    fn equal_names_get_different_paths_and_empty_texts_are_left_out() {
        let mut out = Output::default();
        for name in ["b", "B", "a", "b (2)", "b"] {
            let mut lines = Lines::default();
            lines.line(0, "x");
            out.add(&["f", name], Lang::St, lines);
        }
        out.add(&["empty"], Lang::St, Lines::default());
        let reading = out.finish().unwrap();
        let paths: Vec<_> = reading.texts.iter().map(|t| t.path.as_str()).collect();
        assert_eq!(
            paths,
            [
                "f/B (2).st",
                "f/a.st",
                "f/b (2) (2).st",
                "f/b (3).st",
                "f/b.st"
            ]
        );
    }

    #[test]
    fn a_flood_of_text_is_dropped_and_reported() {
        let mut out = Output {
            size: MAX_OUTPUT,
            ..Output::default()
        };
        for name in ["last", "dropped"] {
            let mut lines = Lines::default();
            lines.line(0, "x");
            out.add(&[name], Lang::St, lines);
        }
        assert_eq!(out.texts.len(), 1);
        assert!(out.finish().unwrap_err().contains("larger than"));
    }

    #[test]
    fn a_line_stays_one_line() {
        let mut lines = Lines::default();
        lines.line(1, "a\r\nb \t");
        lines.comment(0, "one\ntwo\n");
        assert_eq!(lines.as_str(), "  a  b\n// one\n// two\n");
    }
}
