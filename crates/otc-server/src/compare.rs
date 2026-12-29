//! What differs between two versions, in the words of the program where it can be read.

use std::{
    collections::{BTreeMap, BTreeSet},
    time::{Duration, Instant},
};

use otc_formats::{Lang, ladder};
use otc_store::{
    ChangeKind, Repo, StoreResult, TextEntry, Version, VersionFile, compare as compare_files,
};
use serde::Serialize;
use similar::{Algorithm, DiffOp, capture_diff_slices_deadline};
use ts_rs::TS;

use crate::history::lang_of;

/// Unchanged lines shown around a change.
const CONTEXT: usize = 3;
/// Rows sent at once; more than this nobody reads in a browser.
const MAX_ROWS: usize = 20_000;
const TIME: Duration = Duration::from_secs(3);

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct ComparedFile {
    pub path: String,
    pub format: String,
    pub kind: ChangeKind,
    pub logic: Option<bool>,
    pub protected: bool,
    pub old_size: Option<u64>,
    pub new_size: Option<u64>,
    /// Texts that differ.
    pub texts: Vec<ComparedText>,
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct ComparedText {
    pub path: String,
    pub lang: Lang,
    pub kind: ChangeKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum RowKind {
    Same,
    Added,
    Removed,
    /// Only for rungs: both sides exist and differ.
    Changed,
    /// Unchanged rows that were left out; `count` tells how many.
    Gap,
}

#[derive(Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct LineRow {
    pub kind: RowKind,
    pub old: Option<u32>,
    pub new: Option<u32>,
    pub text: String,
    pub count: u32,
}

#[derive(Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct NumberedRung {
    pub number: u32,
    pub rung: ladder::Rung,
}

#[derive(Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct RungRow {
    pub kind: RowKind,
    pub old: Option<NumberedRung>,
    /// Also set for unchanged rungs.
    pub new: Option<NumberedRung>,
    pub count: u32,
}

#[derive(Debug, Serialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum TextView {
    Lines { rows: Vec<LineRow>, truncated: bool },
    Ladder { rows: Vec<RungRow>, truncated: bool },
}

/// Files and texts that differ, from the older version to the newer one.
pub fn versions(
    repo: &Repo,
    (old, old_files): (&Version, &[VersionFile]),
    (new, new_files): (&Version, &[VersionFile]),
) -> StoreResult<Vec<ComparedFile>> {
    let index = |list: Vec<TextEntry>| {
        let mut by_file: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
        for t in list {
            by_file.entry(t.file).or_default().insert(t.path, t.id);
        }
        by_file
    };
    let (a, b) = (
        index(repo.texts(&old.commit_id)?),
        index(repo.texts(&new.commit_id)?),
    );
    let none = BTreeMap::new();
    let changes = compare_files(old_files, new_files, old.reader == new.reader);
    Ok(changes
        .files
        .into_iter()
        .map(|c| {
            let before = old_files.iter().find(|f| f.path == c.path);
            let after = new_files.iter().find(|f| f.path == c.path);
            let (x, y) = (
                a.get(&c.path).unwrap_or(&none),
                b.get(&c.path).unwrap_or(&none),
            );
            let paths: BTreeSet<_> = x.keys().chain(y.keys()).collect();
            let texts = paths
                .into_iter()
                .filter_map(|p| {
                    let kind = match (x.get(p), y.get(p)) {
                        (Some(i), Some(j)) if i == j => return None,
                        (Some(_), Some(_)) => ChangeKind::Changed,
                        (None, _) => ChangeKind::Added,
                        _ => ChangeKind::Removed,
                    };
                    Some(ComparedText {
                        path: p.clone(),
                        lang: lang_of(p),
                        kind,
                    })
                })
                .collect();
            let shown = after.or(before);
            ComparedFile {
                format: shown.map(|f| f.format.clone()).unwrap_or_default(),
                protected: shown.is_some_and(|f| f.protected),
                old_size: before.map(|f| f.size),
                new_size: after.map(|f| f.size),
                path: c.path,
                kind: c.kind,
                logic: c.logic,
                texts,
            }
        })
        .collect())
}

/// One text alone, or compared with an older state of it.
pub fn text(path: &str, old: Option<&str>, new: &str, full: bool) -> TextView {
    if lang_of(path) == Lang::Ladder {
        let (old, new) = (old.map(ladder::parse), ladder::parse(new));
        let (rows, truncated) = limit(match old {
            Some(old) => shorten(rungs(old, new), full, |count| RungRow {
                kind: RowKind::Gap,
                old: None,
                new: None,
                count,
            }),
            None => new.into_iter().enumerate().map(same_rung).collect(),
        });
        return TextView::Ladder { rows, truncated };
    }
    let new: Vec<&str> = new.lines().collect();
    let (rows, truncated) = limit(match old {
        Some(old) => {
            let old: Vec<&str> = old.lines().collect();
            shorten(lines(&old, &new), full, |count| LineRow {
                kind: RowKind::Gap,
                old: None,
                new: None,
                text: String::new(),
                count,
            })
        }
        None => new
            .iter()
            .enumerate()
            .map(|(i, t)| line(RowKind::Same, None, Some(i), t))
            .collect(),
    });
    TextView::Lines { rows, truncated }
}

fn limit<T>(mut rows: Vec<T>) -> (Vec<T>, bool) {
    let truncated = rows.len() > MAX_ROWS;
    rows.truncate(MAX_ROWS);
    (rows, truncated)
}

fn ops<T: std::hash::Hash + Eq + Ord>(old: &[T], new: &[T]) -> Vec<DiffOp> {
    capture_diff_slices_deadline(Algorithm::Patience, old, new, Some(Instant::now() + TIME))
}

fn line(kind: RowKind, old: Option<usize>, new: Option<usize>, text: &str) -> LineRow {
    let number = |i: usize| i as u32 + 1;
    LineRow {
        kind,
        old: old.map(number),
        new: new.map(number),
        text: text.into(),
        count: 1,
    }
}

fn lines(old: &[&str], new: &[&str]) -> Vec<LineRow> {
    let mut rows = vec![];
    for op in ops(old, new) {
        let (a, b) = (op.old_range(), op.new_range());
        if let DiffOp::Equal { .. } = op {
            rows.extend(
                a.zip(b)
                    .map(|(i, j)| line(RowKind::Same, Some(i), Some(j), new[j])),
            );
        } else {
            rows.extend(a.map(|i| line(RowKind::Removed, Some(i), None, old[i])));
            rows.extend(b.map(|j| line(RowKind::Added, None, Some(j), new[j])));
        }
    }
    rows
}

fn numbered((i, rung): (usize, ladder::Rung)) -> NumberedRung {
    NumberedRung {
        number: i as u32,
        rung,
    }
}

fn same_rung(rung: (usize, ladder::Rung)) -> RungRow {
    RungRow {
        kind: RowKind::Same,
        old: None,
        new: Some(numbered(rung)),
        count: 1,
    }
}

/// Rungs replaced at the same place are shown as one changed rung.
fn rungs(old: Vec<ladder::Rung>, new: Vec<ladder::Rung>) -> Vec<RungRow> {
    let key = |r: &ladder::Rung| (r.comment.clone(), r.text.clone());
    let a: Vec<_> = old.iter().map(key).collect();
    let b: Vec<_> = new.iter().map(key).collect();
    let mut old = old.into_iter().map(Some).collect::<Vec<_>>();
    let mut new = new.into_iter().map(Some).collect::<Vec<_>>();
    let mut rows = vec![];
    for op in ops(&a, &b) {
        let (x, y) = (op.old_range(), op.new_range());
        let equal = matches!(op, DiffOp::Equal { .. });
        for k in 0..x.len().max(y.len()) {
            let left = (k < x.len())
                .then(|| x.start + k)
                .and_then(|i| Some((i, old[i].take()?)));
            let right = (k < y.len())
                .then(|| y.start + k)
                .and_then(|j| Some((j, new[j].take()?)));
            rows.push(match (left, right) {
                (_, Some(r)) if equal => same_rung(r),
                (left, right) => RungRow {
                    kind: match (&left, &right) {
                        (Some(_), Some(_)) => RowKind::Changed,
                        (None, _) => RowKind::Added,
                        _ => RowKind::Removed,
                    },
                    old: left.map(numbered),
                    new: right.map(numbered),
                    count: 1,
                },
            });
        }
    }
    rows
}

trait Row {
    fn is_same(&self) -> bool;
}

impl Row for LineRow {
    fn is_same(&self) -> bool {
        self.kind == RowKind::Same
    }
}

impl Row for RungRow {
    fn is_same(&self) -> bool {
        self.kind == RowKind::Same
    }
}

/// Replaces long unchanged stretches by one row that tells their length.
fn shorten<T: Row>(rows: Vec<T>, full: bool, gap: impl Fn(u32) -> T) -> Vec<T> {
    if full {
        return rows;
    }
    let changed: Vec<usize> = (0..rows.len()).filter(|i| !rows[*i].is_same()).collect();
    let mut near = vec![false; rows.len()];
    for i in changed {
        let end = (i + CONTEXT + 1).min(rows.len());
        near[i.saturating_sub(CONTEXT)..end].fill(true);
    }
    let (mut out, mut hidden) = (vec![], 0);
    for (row, near) in rows.into_iter().zip(near) {
        if !near {
            hidden += 1;
            continue;
        }
        if hidden > 0 {
            out.push(gap(std::mem::take(&mut hidden)));
        }
        out.push(row);
    }
    if hidden > 0 {
        out.push(gap(hidden));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_unchanged_parts_are_folded() {
        let old: String = (1..=20).map(|i| format!("line {i}\n")).collect();
        let new = old.replace("line 10\n", "line ten\n");
        let TextView::Lines { rows, truncated } = text("a.txt", Some(&old), &new, false) else {
            panic!()
        };
        assert!(!truncated);
        let seen: Vec<_> = rows
            .iter()
            .map(|r| (r.kind, r.old, r.new, r.count))
            .collect();
        assert_eq!(seen[0], (RowKind::Gap, None, None, 6));
        assert_eq!(seen[1], (RowKind::Same, Some(7), Some(7), 1));
        assert_eq!(seen[4], (RowKind::Removed, Some(10), None, 1));
        assert_eq!(seen[5], (RowKind::Added, None, Some(10), 1));
        assert_eq!(seen[9], (RowKind::Gap, None, None, 7));
        let TextView::Lines { rows, .. } = text("a.txt", Some(&old), &new, true) else {
            panic!()
        };
        assert_eq!(rows.len(), 21);
    }

    #[test]
    fn an_edited_rung_is_one_changed_row() {
        let rung = |text: &str| ladder::Rung {
            text: text.into(),
            ..Default::default()
        };
        let old = vec![rung("A"), rung("B"), rung("C")];
        let new = vec![rung("A"), rung("B2"), rung("C"), rung("D")];
        let rows = rungs(old, new);
        let kinds: Vec<_> = rows.iter().map(|r| r.kind).collect();
        assert_eq!(
            kinds,
            [
                RowKind::Same,
                RowKind::Changed,
                RowKind::Same,
                RowKind::Added
            ]
        );
        assert_eq!(rows[1].old.as_ref().unwrap().number, 1);
        assert_eq!(rows[1].new.as_ref().unwrap().rung.text, "B2");
    }
}
