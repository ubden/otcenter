//! Turns a drawn network into series and parallel elements.
//!
//! A network is a set of links between electrical nodes, from the left power rail to the
//! right one. Links in a row become a series, links between the same two nodes become
//! branches. A bridge or a dead end cannot be written that way and gives `None`.

use std::collections::HashMap;

use crate::ladder::{Element, MAX_DEPTH};

/// Larger networks are listed instead. Real ones have a few dozen elements.
const MAX_LINKS: usize = 4000;

/// Something between two nodes: an instruction, or a plain wire when `elements` is empty.
pub struct Link {
    pub from: usize,
    pub to: usize,
    /// Position in the drawing, which decides the order of parallel branches.
    pub order: usize,
    pub elements: Vec<Element>,
}

struct Path {
    from: usize,
    to: usize,
    /// More than one entry means parallel branches that are not joined to anything yet.
    branches: Vec<(usize, Vec<Element>)>,
    depth: usize,
}

impl Path {
    fn order(&self) -> usize {
        self.branches.first().map_or(0, |b| b.0)
    }

    fn into_series(mut self) -> Vec<Element> {
        if self.branches.len() == 1 {
            return self.branches.pop().unwrap_or_default().1;
        }
        self.branches.sort_by_key(|b| b.0);
        vec![Element::Parallel {
            branches: self.branches.into_iter().map(|b| b.1).collect(),
        }]
    }

    fn series_depth(&self) -> usize {
        self.depth + usize::from(self.branches.len() > 1)
    }

    /// Appends the path that begins where this one ends.
    fn then(self, next: Path) -> Path {
        let (from, to) = (self.from, next.to);
        let order = self.order();
        let depth = self.series_depth().max(next.series_depth());
        let mut series = self.into_series();
        series.extend(next.into_series());
        Path {
            from,
            to,
            branches: vec![(order, series)],
            depth,
        }
    }
}

pub fn series_parallel(links: Vec<Link>, start: usize, end: usize) -> Option<Vec<Element>> {
    if links.len() > MAX_LINKS {
        return None;
    }
    let mut paths: Vec<Path> = links
        .into_iter()
        .map(|l| Path {
            from: l.from,
            to: l.to,
            branches: vec![(l.order, l.elements)],
            depth: 0,
        })
        .collect();
    loop {
        let before = paths.len();
        paths = join_parallel(join_series(paths, start, end));
        if paths.iter().any(|p| p.series_depth() > MAX_DEPTH) {
            return None;
        }
        if paths.len() == before {
            break;
        }
    }
    let whole = paths.pop()?;
    (paths.is_empty() && whole.from == start && whole.to == end).then(|| whole.into_series())
}

/// Joins paths at every node that has exactly one way in and one way out.
fn join_series(paths: Vec<Path>, start: usize, end: usize) -> Vec<Path> {
    let mut ways: HashMap<usize, (usize, usize)> = HashMap::new();
    for p in &paths {
        ways.entry(p.to).or_default().0 += 1;
        ways.entry(p.from).or_default().1 += 1;
    }
    let passes = |node: usize| node != start && node != end && ways.get(&node) == Some(&(1, 1));
    let (middles, heads): (Vec<_>, Vec<_>) = paths.into_iter().partition(|p| passes(p.from));
    let mut middles: HashMap<usize, Path> = middles.into_iter().map(|p| (p.from, p)).collect();
    let mut joined = Vec::with_capacity(heads.len());
    for mut path in heads {
        while passes(path.to)
            && let Some(next) = middles.remove(&path.to)
        {
            path = path.then(next);
        }
        joined.push(path);
    }
    // What is left runs in a circle and will not be reduced further.
    joined.extend(middles.into_values());
    joined
}

fn join_parallel(paths: Vec<Path>) -> Vec<Path> {
    let mut joined: Vec<Path> = Vec::with_capacity(paths.len());
    let mut place: HashMap<(usize, usize), usize> = HashMap::new();
    for path in paths {
        match place.get(&(path.from, path.to)) {
            Some(&i) => {
                joined[i].depth = joined[i].depth.max(path.depth);
                joined[i].branches.extend(path.branches);
            }
            None => {
                place.insert((path.from, path.to), joined.len());
                joined.push(path);
            }
        }
    }
    joined
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ladder::{instruction, print};

    /// `(from, to, name)`; an empty name is a wire. Node 0 is the left rail, 9 the right one.
    fn solve(links: &[(usize, usize, &str)]) -> Option<String> {
        let links = links
            .iter()
            .enumerate()
            .map(|(order, (from, to, name))| Link {
                from: *from,
                to: *to,
                order,
                elements: if name.is_empty() {
                    vec![]
                } else {
                    vec![instruction(name, vec![])]
                },
            })
            .collect();
        series_parallel(links, 0, 9).map(|s| print(&s))
    }

    #[test]
    fn series_parallel_networks_are_reduced() {
        assert_eq!(solve(&[(0, 1, "a"), (1, 9, "b")]).unwrap(), "a()b()");
        assert_eq!(
            solve(&[
                (0, 1, "a"),
                (0, 1, "b"),
                (1, 2, "c"),
                (2, 9, "x"),
                (2, 9, "y")
            ])
            .unwrap(),
            "[a(),b()]c()[x(),y()]"
        );
        assert_eq!(
            solve(&[
                (0, 1, "a"),
                (1, 2, "b"),
                (1, 3, "c"),
                (3, 2, "d"),
                (0, 2, "e"),
                (2, 9, "x")
            ])
            .unwrap(),
            "[a()[b(),c()d()],e()]x()"
        );
        assert_eq!(
            solve(&[(0, 1, "a"), (0, 1, ""), (1, 9, "x")]).unwrap(),
            "[a(),]x()"
        );
    }

    #[test]
    fn branches_keep_the_order_of_the_drawing() {
        assert_eq!(
            solve(&[(0, 9, "a"), (0, 1, "b"), (0, 9, "d"), (1, 9, "c")]).unwrap(),
            "[a(),b()c(),d()]"
        );
    }

    #[test]
    fn bridges_dead_ends_and_circles_are_refused() {
        let bridge = [
            (0, 1, "a"),
            (0, 2, "b"),
            (1, 2, "c"),
            (1, 9, "x"),
            (2, 9, "y"),
        ];
        assert_eq!(solve(&bridge), None);
        assert_eq!(solve(&[(0, 1, "a"), (1, 9, "b"), (1, 5, "c")]), None);
        assert_eq!(solve(&[(0, 9, "a"), (3, 4, "b"), (4, 3, "c")]), None);
        assert_eq!(solve(&[(0, 1, "a"), (1, 1, "b"), (1, 9, "c")]), None);
        assert_eq!(solve(&[]), None);
    }

    #[test]
    fn a_very_deep_network_is_refused_instead_of_overflowing() {
        // Every step puts all of the previous network into one branch.
        let mut links = Vec::new();
        let steps = 500;
        for i in 0..steps {
            let to = if i + 1 == steps { 9 } else { 10 + i };
            links.push((if i == 0 { 0 } else { 9 + i }, to, "a"));
            links.push((0, to, "b"));
        }
        assert_eq!(solve(&links), None);
    }
}
