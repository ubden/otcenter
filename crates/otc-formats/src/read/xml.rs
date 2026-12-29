//! A small XML tree with limits, and one canonical way to print it.

use std::borrow::Cow;

use quick_xml::XmlVersion;
use quick_xml::escape::resolve_predefined_entity;
use quick_xml::events::Event;
use quick_xml::events::attributes::Attributes;
use quick_xml::reader::Reader;

use super::out::Lines;

const MAX_DEPTH: usize = 200;
/// Elements, attributes and texts together. A 50 MB project has about 4 million.
const MAX_ITEMS: usize = 12_000_000;
const MAX_ATTRIBUTES: usize = 1000;

/// Names and most texts borrow from the source, which keeps large projects affordable.
#[derive(Debug)]
pub struct Node<'a> {
    /// Name without its namespace prefix.
    pub name: &'a str,
    full_name: &'a str,
    pub attrs: Vec<(&'a str, Cow<'a, str>)>,
    pub children: Vec<Child<'a>>,
}

#[derive(Debug)]
pub enum Child<'a> {
    Node(Node<'a>),
    Text(Cow<'a, str>),
    /// Comments, processing instructions and document types, which are never followed.
    Note(Cow<'a, str>),
}

/// References to other files and entity definitions are never resolved.
pub fn parse(source: &str) -> Result<Node<'_>, String> {
    let mut reader = Reader::from_str(source);
    let mut open: Vec<Node> = Vec::new();
    let mut root: Option<Node> = None;
    let mut prolog: Vec<Child> = Vec::new();
    let mut items = 0;
    loop {
        let event = reader
            .read_event()
            .map_err(|e| format!("damaged XML: {e}"))?;
        let end = usize::try_from(reader.buffer_position()).unwrap_or(usize::MAX);
        items += 1;
        match event {
            Event::Start(ref tag) | Event::Empty(ref tag) => {
                let empty = matches!(event, Event::Empty(_));
                if root.is_some() {
                    return Err("damaged XML: more than one root element".into());
                }
                if open.len() >= MAX_DEPTH {
                    return Err(format!("XML is nested deeper than {MAX_DEPTH} levels"));
                }
                let raw = tag_source(source, end, if empty { 2 } else { 1 }, tag)?;
                let mut node = read_tag(raw, tag.name().as_ref().len())?;
                items += node.attrs.len();
                node.children.append(&mut prolog);
                if empty {
                    close(node, &mut open, &mut root);
                } else {
                    open.push(node);
                }
            }
            Event::End(_) => {
                let node = open.pop().ok_or("damaged XML: unexpected end tag")?;
                close(node, &mut open, &mut root);
            }
            Event::Text(t) => add_text(&mut open, t.xml10_content()),
            Event::CData(t) => add_text(&mut open, t.xml10_content()),
            Event::GeneralRef(r) => {
                let text = match r.resolve_char_ref() {
                    Ok(Some(c)) => Cow::Owned(c.to_string()),
                    _ => match resolve_predefined_entity(&r) {
                        Some(known) => Cow::Borrowed(known),
                        None => Cow::Owned(format!("&{};", &*r)),
                    },
                };
                add_text(&mut open, text);
            }
            Event::Comment(t) => add_note(&mut open, &mut prolog, t.into_inner()),
            Event::PI(t) => add_note(&mut open, &mut prolog, t.into_inner()),
            Event::DocType(t) => add_note(&mut open, &mut prolog, t.into_inner()),
            Event::Decl(_) => {}
            Event::Eof => break,
        }
        if items > MAX_ITEMS {
            return Err("XML has too many elements".into());
        }
    }
    if let Some(node) = open.last() {
        return Err(format!("damaged XML: {} is not closed", node.name));
    }
    root.ok_or_else(|| "damaged XML: no root element".into())
}

/// The part of the source an event was read from. The event itself only lends its text
/// for one step of the loop.
fn tag_source<'a>(source: &'a str, end: usize, tail: usize, tag: &str) -> Result<&'a str, String> {
    end.checked_sub(tail)
        .and_then(|end| source.get(end.checked_sub(tag.len())?..end))
        .filter(|raw| *raw == tag)
        .ok_or_else(|| "damaged XML: tag has no clear position".into())
}

fn read_tag(raw: &str, name_len: usize) -> Result<Node<'_>, String> {
    let full_name = &raw[..name_len];
    let mut attributes = Attributes::new(raw, name_len);
    // The check compares every pair, which a hostile tag with many attributes could abuse.
    attributes.with_checks(false);
    let mut attrs = Vec::new();
    for attribute in attributes {
        let a = attribute.map_err(|e| format!("damaged XML: {e}"))?;
        if attrs.len() == MAX_ATTRIBUTES {
            return Err("XML element has too many attributes".into());
        }
        let value = a
            .normalized_value(XmlVersion::Implicit1_0)
            .unwrap_or_else(|_| a.value.clone());
        attrs.push((a.key.0, unix(value)));
    }
    // Large projects have millions of elements, so spare room adds up.
    attrs.shrink_to_fit();
    Ok(Node {
        name: local(full_name),
        full_name,
        attrs,
        children: Vec::new(),
    })
}

fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

fn unix(text: Cow<'_, str>) -> Cow<'_, str> {
    if text.contains('\r') {
        Cow::Owned(text.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        text
    }
}

fn add_text<'a>(open: &mut [Node<'a>], text: Cow<'a, str>) {
    let Some(node) = open.last_mut() else {
        return; // blanks between the declaration and the root
    };
    if let Some(Child::Text(before)) = node.children.last_mut() {
        before.to_mut().push_str(&text);
    } else {
        node.children.push(Child::Text(text));
    }
}

fn add_note<'a>(open: &mut [Node<'a>], prolog: &mut Vec<Child<'a>>, note: Cow<'a, str>) {
    let place = open.last_mut().map_or(prolog, |node| &mut node.children);
    place.push(Child::Note(unix(note)));
}

/// Finishes an element: blanks between child elements are only layout.
fn close<'a>(mut node: Node<'a>, open: &mut [Node<'a>], root: &mut Option<Node<'a>>) {
    if node.nodes().next().is_some() {
        node.children
            .retain(|c| !matches!(c, Child::Text(t) if t.trim().is_empty()));
    }
    for child in &mut node.children {
        if let Child::Text(t) = child {
            *t = unix(std::mem::take(t));
        }
    }
    node.children.shrink_to_fit();
    match open.last_mut() {
        Some(parent) => parent.children.push(Child::Node(node)),
        None => *root = Some(node),
    }
}

impl<'a> Node<'a> {
    pub fn attr(&self, name: &str) -> Option<&str> {
        let found = self.attrs.iter().find(|(k, _)| local(k) == name);
        found.map(|(_, v)| v.as_ref())
    }

    pub fn nodes(&self) -> impl Iterator<Item = &Node<'a>> {
        self.children.iter().filter_map(|c| match c {
            Child::Node(n) => Some(n),
            _ => None,
        })
    }

    pub fn all<'n>(&'n self, name: &'n str) -> impl Iterator<Item = &'n Node<'a>> {
        self.nodes().filter(move |n| n.name == name)
    }

    pub fn child(&self, name: &str) -> Option<&Node<'a>> {
        self.nodes().find(|n| n.name == name)
    }

    /// The text directly inside this element.
    pub fn text(&self) -> Cow<'_, str> {
        let mut texts = self.children.iter().filter_map(|c| match c {
            Child::Text(t) => Some(t.as_ref()),
            _ => None,
        });
        let first = texts.next().unwrap_or_default();
        let rest: String = texts.collect();
        if rest.is_empty() {
            Cow::Borrowed(first)
        } else {
            Cow::Owned(format!("{first}{rest}"))
        }
    }

    /// The text of a child element, trimmed, when it has any.
    pub fn child_text(&self, name: &str) -> Option<String> {
        let text = self.child(name)?.text().trim().to_owned();
        (!text.is_empty()).then_some(text)
    }

    /// The text of this element and everything inside it.
    pub fn deep_text(&self) -> String {
        let mut out = String::new();
        self.collect_text(&mut out);
        out
    }

    fn collect_text(&self, out: &mut String) {
        for child in &self.children {
            match child {
                Child::Text(t) => out.push_str(t),
                Child::Node(n) => n.collect_text(out),
                Child::Note(_) => {}
            }
        }
    }

    /// The first element for which the test holds, this one included, in document order.
    pub fn find(&self, test: &impl Fn(&Node) -> bool) -> Option<&Node<'a>> {
        if test(self) {
            return Some(self);
        }
        self.nodes().find_map(|n| n.find(test))
    }

    /// Name and attributes, sorted because their order has no meaning in XML.
    fn head(&self, skip: &[&str]) -> String {
        let mut attrs: Vec<_> = self
            .attrs
            .iter()
            .filter(|(k, _)| !skip.contains(&local(k)))
            .collect();
        // The name first, because it is what a reader looks for.
        attrs.sort_by_key(|(k, _)| (*k != "Name" && *k != "name", *k));
        let secret = self.is_secret();
        let mut head = self.full_name.to_owned();
        for (key, value) in attrs {
            let value = if secret && key.eq_ignore_ascii_case("value") && !value.is_empty() {
                HIDDEN
            } else {
                shown(key, value)
            };
            head.push_str(&format!(" {key}=\"{value}\""));
        }
        head
    }

    /// A password, by its own name or as an entry such as `<item name="Password">`. The
    /// name of something with parts, such as a screen, does not make it a password.
    fn is_secret(&self) -> bool {
        let entry = ["Name", "name"].iter().find_map(|key| self.attr(key));
        is_secret(self.name) || (entry.is_some_and(is_secret) && self.nodes().next().is_none())
    }

    fn hides_text(&self) -> bool {
        self.is_secret() && !self.deep_text().trim().is_empty()
    }
}

const HIDDEN: &str = "(not shown)";

/// Passwords, their hashes and source keys do not belong into a text that people read and
/// share.
fn is_secret(name: &str) -> bool {
    let contains = |word: &str| {
        let mut parts = name.as_bytes().windows(word.len());
        parts.any(|part| part.eq_ignore_ascii_case(word.as_bytes()))
    };
    ["password", "passwort", "passphrase", "sourcekey"]
        .into_iter()
        .any(contains)
}

/// The value of an attribute as people may see it.
pub fn shown<'v>(name: &str, value: &'v str) -> &'v str {
    if is_secret(name) && !value.is_empty() {
        HIDDEN
    } else {
        value
    }
}

/// Prints elements as indented lines: name, sorted attributes, text.
pub struct Outline {
    /// Attributes and elements that change without a change of the program.
    pub skip: &'static [&'static str],
    /// Prints an element in its own way and returns true, or leaves it to the outline.
    pub special: fn(&mut Lines, usize, &Node) -> bool,
}

impl Outline {
    pub const PLAIN: Self = Self {
        skip: &[],
        special: |_, _, _| false,
    };

    pub fn write(&self, lines: &mut Lines, indent: usize, node: &Node) {
        if lines.is_full() || self.skip.contains(&node.name) || (self.special)(lines, indent, node)
        {
            return;
        }
        let head = node.head(self.skip);
        match &node.children[..] {
            _ if node.hides_text() => lines.line(indent, &format!("{head}: {HIDDEN}")),
            [Child::Text(t)] if !t.trim().contains('\n') => {
                let text = t.trim();
                let colon = if text.is_empty() { "" } else { ": " };
                lines.line(indent, &format!("{head}{colon}{text}"));
            }
            _ => {
                lines.line(indent, &head);
                self.write_children(lines, indent + 1, node);
            }
        }
    }

    pub fn write_children(&self, lines: &mut Lines, indent: usize, node: &Node) {
        for child in &node.children {
            match child {
                Child::Node(n) => self.write(lines, indent, n),
                Child::Text(t) => lines.marked(indent, "|", t),
                Child::Note(t) => lines.marked(indent, "#", t),
            }
        }
    }

    /// Name and attributes without the content.
    pub fn inline_head(&self, node: &Node) -> String {
        node.head(self.skip)
    }

    /// The outline of one element as a single line, to use it inside another line.
    pub fn inline(&self, node: &Node) -> String {
        let mut out = node.head(self.skip);
        if node.hides_text() {
            return format!("{out} {HIDDEN}");
        }
        for child in &node.children {
            match child {
                Child::Node(n) if !self.skip.contains(&n.name) => {
                    out.push_str(&format!(" {{{}}}", self.inline(n)));
                }
                Child::Text(t) => out.push_str(&format!(" {}", t.trim())),
                _ => {}
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outline(source: &str) -> String {
        let mut lines = Lines::default();
        Outline::PLAIN.write(&mut lines, 0, &parse(source).unwrap());
        lines.as_str().to_owned()
    }

    #[test]
    fn layout_and_attribute_order_do_not_matter() {
        let a =
            outline("<?xml version=\"1.0\"?>\n<r b=\"2\" Name='n' a=\"1\"><x>1 &lt; 2</x><y/></r>");
        let b = outline(
            "<r a='1' b='2' Name='n'>\r\n  <x><![CDATA[1 < 2]]></x>\r\n  <y></y>\r\n</r>\r\n",
        );
        assert_eq!(a, b);
        assert_eq!(a, "r Name=\"n\" a=\"1\" b=\"2\"\n  x: 1 < 2\n  y\n");
    }

    #[test]
    fn several_lines_comments_and_references_are_shown() {
        assert_eq!(
            outline("<!--top--><r>a&#13;&#10;b&unknown;<i>x</i><!--in--></r>"),
            "r\n  # top\n  | a\n  | b&unknown;\n  i: x\n  # in\n"
        );
    }

    #[test]
    fn passwords_are_not_shown() {
        let source = "<r Password=\"1234\"><UserPassword>1234</UserPassword>\
            <PasswordList><Item>1234</Item></PasswordList><item name=\"Password\" value=\"1234\"/>\
            <Single Name=\"SourceKey\">1234</Single></r>";
        let text = outline(source);
        assert!(!text.contains("1234"), "{text}");
        assert_eq!(text.matches(HIDDEN).count(), 5);
        let inline = Outline::PLAIN.inline(&parse(source).unwrap());
        assert!(!inline.contains("1234"), "{inline}");
        // The name of a screen does not hide the screen.
        let screen = outline("<Screen Name=\"Password\"><Button>Enter</Button></Screen>");
        assert!(screen.contains("Button: Enter"), "{screen}");
    }

    #[test]
    fn entities_are_not_expanded() {
        let source = "<!DOCTYPE r [<!ENTITY a \"boom\"><!ENTITY f SYSTEM \"file:///etc/passwd\">]><r x=\"&a;\">&a;&f;</r>";
        let node = parse(source).unwrap();
        assert_eq!(node.text(), "&a;&f;");
        assert_eq!(node.attr("x"), Some("&a;"));
    }

    #[test]
    fn damaged_xml_is_an_error() {
        for bad in [
            "", "text", "<a>", "<a></b>", "<a", "<a/><b/>", "</a>", "<a b=c/>", "<a>&</a>",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn depth_and_attribute_count_are_limited() {
        let nested = |n: usize| "<a>".repeat(n) + &"</a>".repeat(n);
        assert!(parse(&nested(MAX_DEPTH)).is_ok());
        assert!(parse(&nested(100_000)).unwrap_err().contains("deeper"));
        let many: String = (0..100_000).map(|i| format!(" a{i}=''")).collect();
        assert!(parse(&format!("<r{many}/>")).is_err());
    }
}
