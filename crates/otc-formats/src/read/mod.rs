//! One module per format, and the parts they share.

mod codesys;
mod container;
mod detect;
mod esp;
mod l5k;
mod l5x;
mod mc7;
mod network;
mod node_red;
mod out;
mod plcopen;
mod simatic;
mod smbp;
mod text;
mod xef;
mod xml;

pub use detect::{detect, names};

use std::borrow::Cow;

use detect::Reader;
use out::{Lines, Output};
use xml::{Node, Outline};

use crate::{Lang, Reading};

/// Larger text and XML files are refused. Containers are only listed and may be larger.
const MAX_SOURCE: usize = 200 << 20;

pub fn read(path: &str, bytes: &[u8]) -> Option<Result<Reading, String>> {
    let (format, reader) = detect::find(path, bytes);
    if !format.readable {
        return None;
    }
    let mut out = Output::default();
    let result = match reader {
        Reader::Cfb => container::cfb(bytes, format.id, &mut out),
        _ => derive(reader, bytes, &mut out),
    };
    Some(result.and_then(|()| out.finish()))
}

fn derive(reader: Reader, bytes: &[u8], out: &mut Output) -> Result<(), String> {
    match reader {
        Reader::Opaque => Err("this format is not readable".into()),
        Reader::Zip => container::zip(bytes, out),
        Reader::Cfb => container::cfb(bytes, "", out),
        Reader::Mc7 => mc7::read(bytes, out),
        Reader::Esp => esp::read(bytes, out),
        Reader::NodeRed(kind) => node_red::read(kind, bytes, out),
        Reader::Secret => {
            withhold(out);
            Ok(())
        }
        _ if bytes.len() > MAX_SOURCE => {
            Err(format!("the file is larger than {} MB", MAX_SOURCE >> 20))
        }
        Reader::Text(lang) => plain_text(bytes, lang, out),
        Reader::L5k => source_text(bytes).map(|source| l5k::read(&source, out)),
        Reader::L5x => with_root(bytes, out, l5x::read),
        Reader::Smbp => with_root(bytes, out, smbp::read).map_err(|e| {
            format!("{e} (newer or password protected projects may use another layout)")
        }),
        Reader::Simatic => with_root(bytes, out, simatic::read),
        Reader::Xef => with_root(bytes, out, xef::read),
        Reader::Plcopen => with_root(bytes, out, plcopen::read),
        Reader::Codesys => with_root(bytes, out, codesys::read),
        Reader::Xml => with_root(bytes, out, any_xml),
    }
}

/// Says that there is something, and nothing about what.
fn withhold(out: &mut Output) {
    let mut lines = Lines::default();
    lines.line(0, "holds passwords, content not shown");
    out.add(&["passwords"], Lang::Plain, lines);
}

fn with_root(
    bytes: &[u8],
    out: &mut Output,
    read: fn(&Node, &mut Output) -> Result<(), String>,
) -> Result<(), String> {
    let source = text::decode(bytes);
    read(&xml::parse(&source)?, out)
}

fn any_xml(root: &Node, out: &mut Output) -> Result<(), String> {
    let mut lines = Lines::default();
    Outline::PLAIN.write(&mut lines, 0, root);
    out.add(&["document"], Lang::Plain, lines);
    Ok(())
}

fn source_text(bytes: &[u8]) -> Result<Cow<'_, str>, String> {
    if text::looks_like_text(bytes) {
        Ok(text::decode(bytes))
    } else {
        Err("the file is not text".into())
    }
}

/// The content of a file that is text, whatever its encoding and its name.
pub fn as_text(bytes: &[u8]) -> Option<Cow<'_, str>> {
    source_text(bytes).ok()
}

fn plain_text(bytes: &[u8], lang: Lang, out: &mut Output) -> Result<(), String> {
    let mut lines = Lines::default();
    lines.block(&source_text(bytes)?);
    out.add(&["source"], lang, lines);
    Ok(())
}
