//! Reads one small file of every format. All files in `tests/fixtures` and all texts in
//! these tests were written by hand from public descriptions of the formats; none comes
//! from a real project or from a vendor tool.

mod containers;
mod firmware;
mod hostile;
mod l5x;
mod node_red;
mod schneider;
mod sensitivity;
mod simatic;
mod standards;
mod zigbee;

use otc_formats::{DerivedText, Lang, Reading};

/// Every text of a reading, for comparing two versions.
type Texts = Vec<(String, String)>;

#[track_caller]
fn read(path: &str, content: impl AsRef<[u8]>) -> Reading {
    match otc_formats::read(path, content.as_ref()) {
        Some(Ok(reading)) => reading,
        Some(Err(e)) => panic!("{path}: {e}"),
        None => panic!("{path} is not readable"),
    }
}

#[track_caller]
fn error(path: &str, content: impl AsRef<[u8]>) -> String {
    match otc_formats::read(path, content.as_ref()) {
        Some(Err(e)) => e,
        other => panic!("{path}: expected an error, got {other:?}"),
    }
}

fn texts(reading: &Reading) -> Texts {
    let one = |t: &DerivedText| (t.path.clone(), t.body.clone());
    reading.texts.iter().map(one).collect()
}

#[track_caller]
fn body<'r>(reading: &'r Reading, path: &str) -> &'r str {
    let paths: Vec<_> = reading.texts.iter().map(|t| &t.path).collect();
    match reading.texts.iter().find(|t| t.path == path) {
        Some(text) => &text.body,
        None => panic!("no {path} in {paths:#?}"),
    }
}

#[track_caller]
fn lang(reading: &Reading, path: &str) -> Lang {
    body(reading, path);
    let text = reading.texts.iter().find(|t| t.path == path);
    text.map(|t| t.lang).expect("checked above")
}

/// Replaces text that must be there exactly once.
#[track_caller]
fn change(source: &str, old: &str, new: &str) -> String {
    assert_eq!(source.matches(old).count(), 1, "{old}");
    source.replace(old, new)
}

/// Lines that differ between two readings with the same texts, as `path: old -> new`.
#[track_caller]
fn changed_lines(old: &Reading, new: &Reading) -> Vec<String> {
    let (old, new) = (texts(old), texts(new));
    assert_eq!(old.len(), new.len());
    let mut changes = Vec::new();
    for ((path, a), (other, b)) in old.iter().zip(&new) {
        assert_eq!(path, other);
        assert_eq!(a.lines().count(), b.lines().count(), "{path}\n{a}\n{b}");
        let pairs = a.lines().zip(b.lines()).filter(|(a, b)| a != b);
        changes.extend(pairs.map(|(a, b)| format!("{path}: {a} -> {b}")));
    }
    changes
}
