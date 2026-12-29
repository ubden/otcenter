//! Lists what is inside ZIP and CFB containers, so that the user sees which part of an
//! undocumented project changed.
//!
//! Entry names are only text here. Nothing is written to disk, and an entry is unpacked
//! only when it is a program in a readable format, such as the XEF inside a ZEF.

use std::io::{Cursor, Read};

use otc_core::sha256_hex;
use zip::ZipArchive;

use super::detect::{self, Reader};
use super::out::{Lines, Output};
use crate::Lang;

const MAX_ENTRIES: usize = 100_000;
/// All stream names of a compound file together. Storages inside storages repeat the names
/// of all levels above them, so a small file could otherwise fill the memory.
const MAX_NAMES: usize = 32 << 20;
/// Limits for unpacking one entry and all entries.
const MAX_ENTRY: u64 = 64 << 20;
const MAX_UNPACKED: u64 = 192 << 20;
/// Program text shrinks to a tenth or twentieth. Far more is a decompression bomb.
const MAX_RATIO: u64 = 200;
const SMALL: u64 = 1 << 20;

/// Files worth unpacking to look for a program.
const PROGRAMS: [&str; 15] = [
    "xef", "l5x", "l5k", "smbp", "xml", "scl", "awl", "st", "il", "db", "udt", "s7dcl", "s7res",
    "cxt", "export",
];

pub fn zip(bytes: &[u8], out: &mut Output) -> Result<(), String> {
    let mut archive =
        ZipArchive::new(Cursor::new(bytes)).map_err(|e| format!("damaged ZIP archive: {e}"))?;
    if archive.len() > MAX_ENTRIES {
        return Err(format!("the archive has more than {MAX_ENTRIES} entries"));
    }
    let mut entries = Vec::new();
    for index in 0..archive.len() {
        let entry = archive
            .by_index_data(index)
            .map_err(|e| format!("damaged ZIP archive: {e}"))?;
        if entry.is_dir() {
            continue;
        }
        let name = match entry.name() {
            Ok(name) => name.into_owned(),
            Err(_) => String::from_utf8_lossy(entry.name_raw()).into_owned(),
        };
        let note = match (entry.encrypted(), entry.crc32()) {
            (false, _) => "",
            // AES archives leave the checksum empty.
            (true, 0) => ", password, changes inside cannot be seen",
            (true, _) => ", password",
        };
        out.protected |= entry.encrypted();
        let line = format!(
            "{name}: {} bytes, crc32 {:08x}{note}",
            entry.size(),
            entry.crc32()
        );
        entries.push((line, name, index, entry.encrypted()));
    }
    entries.sort();
    let mut list = Lines::default();
    if archive.has_duplicate_names() {
        list.line(
            0,
            "# Several entries have the same name; only the last one of each is listed.",
        );
    }
    let mut left = MAX_UNPACKED;
    let mut problems = Vec::new();
    for (line, name, index, encrypted) in &entries {
        list.line(0, line);
        let extension = name.rsplit_once('.').map(|e| e.1.to_ascii_lowercase());
        if *encrypted || !extension.is_some_and(|e| PROGRAMS.contains(&e.as_str())) {
            continue;
        }
        match unpack(&mut archive, *index, &mut left) {
            Ok(content) => {
                if let Some(Err(e)) = read_program(name, &content, out) {
                    problems.push(format!("# {name} was not read: {e}"));
                }
            }
            Err(e) => problems.push(format!("# {name} was not unpacked: {e}")),
        }
    }
    list.sorted(problems);
    out.add(&["contents"], Lang::Plain, list);
    Ok(())
}

/// `left` is what all entries together may still unpack to.
fn unpack(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    index: usize,
    left: &mut u64,
) -> Result<Vec<u8>, String> {
    let entry = archive.by_index(index).map_err(|e| e.to_string())?;
    let limit = entry
        .compressed_size()
        .saturating_mul(MAX_RATIO)
        .clamp(SMALL, MAX_ENTRY)
        .min(*left);
    if entry.size() > limit {
        return Err("it is too large or packed suspiciously well".into());
    }
    let mut content = Vec::new();
    // The size in the header may be wrong, so the limit is checked again here.
    let read = entry.take(limit + 1).read_to_end(&mut content);
    *left = left.saturating_sub(content.len() as u64);
    read.map_err(|e| e.to_string())?;
    if content.len() as u64 > limit {
        return Err("it unpacks to more than its header says".into());
    }
    Ok(content)
}

/// Reads an entry when it is a program. `None` for anything else, such as plain XML.
fn read_program(name: &str, content: &[u8], out: &mut Output) -> Option<Result<(), String>> {
    let (_, reader) = detect::find(name, content);
    if matches!(
        reader,
        Reader::Opaque | Reader::Xml | Reader::Zip | Reader::Cfb
    ) {
        return None;
    }
    let mut inner = Output::default();
    Some(super::derive(reader, content, &mut inner).map(|()| out.nest(name, inner)))
}

pub fn cfb(bytes: &[u8], format: &str, out: &mut Output) -> Result<(), String> {
    let damaged = |e: std::io::Error| format!("damaged compound file: {e}");
    let mut file = cfb::CompoundFile::open(Cursor::new(bytes)).map_err(damaged)?;
    let mut streams = Vec::new();
    let mut names = 0;
    for entry in file.walk().filter(cfb::Entry::is_stream) {
        names += entry.path().as_os_str().len();
        if streams.len() == MAX_ENTRIES || names > MAX_NAMES {
            return Err("the file has too many streams, or they are nested too deeply".into());
        }
        streams.push((entry.path().to_path_buf(), entry.len()));
    }
    if matches!(format, "mer" | "apa") {
        out.tool = factorytalk_version(&mut file);
    }
    // Streams of a sound file do not overlap, so together they are smaller than the file.
    let mut left = bytes.len() as u64;
    let mut lines = Vec::new();
    for (path, size) in streams {
        left = left
            .checked_sub(size)
            .ok_or("damaged compound file: streams overlap")?;
        let mut content = Vec::new();
        file.open_stream(&path)
            .and_then(|stream| stream.take(size).read_to_end(&mut content))
            .map_err(damaged)?;
        let name = path.to_string_lossy().replace('\\', "/");
        let hash = sha256_hex(&content);
        lines.push(format!(
            "{}: {size} bytes, sha256 {}",
            name.trim_start_matches('/'),
            &hash[..16]
        ));
    }
    let mut list = Lines::default();
    list.sorted(lines);
    out.add(&["contents"], Lang::Plain, list);
    Ok(())
}

/// FactoryTalk View ME writes its version as the second and third byte of a small stream.
fn factorytalk_version(file: &mut cfb::CompoundFile<Cursor<&[u8]>>) -> Option<String> {
    let mut content = Vec::new();
    let stream = file.open_stream("/VERSION_INFORMATION").ok()?;
    stream.take(4).read_to_end(&mut content).ok()?;
    match content[..] {
        [_, major, minor] => Some(format!("FactoryTalk View ME {major}.{minor:02}")),
        _ => None,
    }
}
