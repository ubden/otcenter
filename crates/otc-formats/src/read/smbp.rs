//! Schneider EcoStruxure Machine Expert - Basic (SoMachine Basic) projects for the M221.
//!
//! Written after the description of one public sample of version 1.6. Everything that is
//! not known from it is printed as it stands, and a rung whose drawing does not add up is
//! shown as the instruction list that the project holds next to it.
//!
//! Left out: the path of the file on the PC, the version of the tool and its language, and
//! everything but the switches of the protection settings, which can hold passwords. A rung
//! that is shown as a drawing is not repeated as an instruction list.

use std::collections::BTreeMap;

use super::network::{Link, series_parallel};
use super::out::{Lines, Output, braces, remark};
use super::xml::{Node, Outline};
use crate::Lang;
use crate::ladder::{Element, instruction, operand, print};

const OUTLINE: Outline = Outline {
    skip: &["FullName", "ProjectVersion", "CurrentCultureName"],
    special,
};

pub fn read(root: &Node, out: &mut Output) -> Result<(), String> {
    let version = root.child_text("ProjectVersion").unwrap_or_default();
    out.tool = Some(
        format!("Machine Expert - Basic {version}")
            .trim_end()
            .to_owned(),
    );
    out.protected = root.find(&is_active_protection).is_some();

    let mut units = Lines::default();
    let mut symbols = Vec::new();
    let mut settings = Lines::default();
    for part in root.nodes() {
        collect_symbols(part, &mut symbols);
        match part.name {
            "SoftwareConfiguration" => {
                for item in part.nodes() {
                    if has_units(item) {
                        program_units(item, &mut units, out);
                    } else {
                        OUTLINE.write(&mut settings, 0, item);
                    }
                }
            }
            "HardwareConfiguration" => {
                let mut lines = Lines::default();
                OUTLINE.write_children(&mut lines, 0, part);
                out.add(&["hardware"], Lang::Plain, lines);
            }
            _ => OUTLINE.write(&mut settings, 0, part),
        }
    }
    let mut table = Lines::default();
    // By address, with %MW2 before %MW10.
    symbols.sort();
    for (_, line) in symbols {
        table.line(0, &line);
    }
    out.add(&["program units"], Lang::Plain, units);
    out.add(&["symbols"], Lang::Data, table);
    out.add(&["settings"], Lang::Plain, settings);
    Ok(())
}

fn is_protection(node: &Node) -> bool {
    node.name.ends_with("Protection") && node.nodes().next().is_some()
}

/// The switch is called `Active`. Others next to it, such as `CanView`, are also set in
/// projects without protection.
fn is_active_protection(node: &Node) -> bool {
    let on = |n: &Node| n.name.ends_with("Active") && switch(n) == Some(true);
    is_protection(node) && node.find(&on).is_some()
}

fn switch(node: &Node) -> Option<bool> {
    match node.text().trim() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

fn special(lines: &mut Lines, indent: usize, node: &Node) -> bool {
    if is_protection(node) {
        let parts = node.nodes().map(|part| match switch(part) {
            Some(value) => format!("{}={value}", part.name),
            None => format!("{} (not shown)", part.name),
        });
        let parts = braces(&parts.collect::<Vec<_>>());
        lines.line(indent, &format!("{}{parts}", node.name));
        return true;
    }
    // Printed to the symbol table instead.
    is_symbol_list(node)
}

/// Whether this part of the project holds rungs, at any depth.
fn has_units(node: &Node) -> bool {
    node.find(&|n| n.child("Rungs").is_some()).is_some()
}

/// Program units at any depth, in the order in which they run.
fn program_units(node: &Node, list: &mut Lines, out: &mut Output) {
    if let Some(rungs) = node.child("Rungs") {
        let name = node.child_text("Name").unwrap_or_else(|| "unnamed".into());
        list.line(0, &name);
        for setting in node.nodes().filter(|n| !matches!(n.name, "Name" | "Rungs")) {
            OUTLINE.write(list, 1, setting);
        }
        program_unit(&name, rungs, out);
    } else if has_units(node) {
        node.nodes().for_each(|part| program_units(part, list, out));
    } else {
        OUTLINE.write(list, 0, node);
    }
}

fn program_unit(name: &str, rungs: &Node, out: &mut Output) {
    let mut ladder = Lines::default();
    let mut list = Lines::default();
    for rung in rungs.nodes() {
        heading(&mut ladder, rung);
        if let Some(series) = drawing(rung) {
            ladder.line(0, &format!("{};", print(&series)));
            continue;
        }
        ladder.line(0, "{ shown as an instruction list };");
        heading(&mut list, rung);
        instructions(&mut list, rung);
    }
    out.add(&["programs", name], Lang::Ladder, ladder);
    out.add(&["programs", name], Lang::Il, list);
}

/// Name, label and comment. The label is the target of jumps, so it matters.
fn heading(lines: &mut Lines, rung: &Node) {
    let name = rung.child_text("Name").unwrap_or_default();
    let label = rung.child_text("Label").unwrap_or_default();
    lines.comment(0, format!("{label} {name}").trim());
    lines.comment(0, &rung.child_text("MainComment").unwrap_or_default());
    const KNOWN: [&str; 6] = [
        "Name",
        "Label",
        "MainComment",
        "LadderElements",
        "InstructionLines",
        "IsLadderSelected",
    ];
    for other in rung.nodes().filter(|n| !KNOWN.contains(&n.name)) {
        lines.comment(0, &OUTLINE.inline(other));
    }
}

fn instructions(lines: &mut Lines, rung: &Node) {
    let entries: Vec<&Node> = rung
        .child("InstructionLines")
        .map(|l| l.nodes().collect())
        .unwrap_or_default();
    if entries.is_empty() {
        lines.line(
            0,
            "(* no instruction list in the file; elements as drawn: *)",
        );
        if let Some(elements) = rung.child("LadderElements") {
            OUTLINE.write_children(lines, 0, elements);
        }
    }
    for entry in entries {
        let text = entry.child_text("InstructionLine").unwrap_or_default();
        let comment = entry
            .child_text("Comment")
            .map(|c| format!(" (* {c} *)"))
            .unwrap_or_default();
        lines.line(0, &format!("{text}{comment}"));
    }
}

/// One cell of the ladder grid.
struct Cell<'n, 'a> {
    row: u32,
    column: u32,
    kind: String,
    left: bool,
    right: bool,
    up: bool,
    down: bool,
    node: &'n Node<'a>,
}

impl<'n, 'a> Cell<'n, 'a> {
    fn read(node: &'n Node<'a>) -> Option<Self> {
        let sides = node.child_text("ChosenConnection").unwrap_or_default();
        let has = |side: &str| sides.split(',').any(|s| s.trim() == side);
        Some(Self {
            row: node.child_text("Row")?.parse().ok()?,
            column: node.child_text("Column")?.parse().ok()?,
            kind: node.child_text("ElementType")?,
            left: has("Left"),
            right: has("Right"),
            up: has("Up"),
            down: has("Down"),
            node,
        })
    }

    /// Column of the right edge. A comparison is drawn two cells wide.
    fn edge(&self) -> u32 {
        self.column
            .saturating_add(u32::from(self.kind == "Comparison"))
    }

    fn is_wire(&self) -> bool {
        matches!(self.kind.as_str(), "Line" | "VerticalLine")
    }

    /// Elements that pass power on. All others may end a rung.
    fn is_contact(&self) -> bool {
        matches!(
            self.kind.as_str(),
            "NormalContact"
                | "NegatedContact"
                | "RisingEdge"
                | "FallingEdge"
                | "Comparison"
                | "Xor"
        )
    }

    /// Contacts and coils get the neutral names, everything else keeps its own.
    fn element(&self) -> Element {
        let op = match self.kind.as_str() {
            "NormalContact" => "NO",
            "NegatedContact" => "NC",
            "Coil" => "COIL",
            "SetCoil" | "Set" => "SET",
            "ResetCoil" | "Reset" => "RESET",
            own => own,
        };
        let mut args = Vec::new();
        for part in self.node.nodes() {
            let text = part.text();
            match part.name {
                "ElementType" | "Row" | "Column" | "ChosenConnection" => {}
                _ if text.trim().is_empty() => {}
                "Descriptor" | "Symbol" | "OperationExpression" | "ComparisonExpression" => {
                    args.push(operand(&text));
                }
                other => args.push(operand(&format!("{other}: {}", text.trim()))),
            }
        }
        instruction(op, args)
    }
}

/// The rung as series and parallel elements, or `None` when the drawing is not that
/// simple or when the user wrote the rung as an instruction list.
///
/// Neighbours in a row touch at the edge between them. `Up` and `Down` connect the right
/// edges of two cells in the same column.
fn drawing(rung: &Node) -> Option<Vec<Element>> {
    let entries = rung.child("LadderElements")?;
    let as_list = rung.child_text("IsLadderSelected").as_deref() == Some("false");
    let mut cells = Vec::new();
    for node in entries.nodes() {
        let cell = Cell::read(node)?;
        // An open place in the grid.
        if cell.kind != "Open" || cell.left || cell.right || cell.up || cell.down {
            cells.push(cell);
        }
    }
    if cells.is_empty() {
        let empty = rung
            .child("InstructionLines")
            .is_none_or(|l| l.nodes().next().is_none());
        return empty.then(Vec::new);
    }
    if as_list {
        return None;
    }
    cells.sort_by_key(|c| (c.row, c.column));

    // Node 0 is the left rail, node 1 the right one, the others are right edges of cells.
    let node_of = |cell: usize| cell + 2;
    let mut nodes = Joined::new(cells.len() + 2);
    let edges: BTreeMap<(u32, u32), usize> = cells
        .iter()
        .enumerate()
        .map(|(i, c)| ((c.row, c.edge()), i))
        .collect();
    if edges.len() != cells.len() {
        return None;
    }
    for (i, cell) in cells.iter().enumerate() {
        if cell.down {
            let below = *edges.get(&(cell.row.checked_add(1)?, cell.edge()))?;
            if !cells[below].up {
                return None;
            }
            nodes.join(node_of(i), node_of(below));
        }
        if cell.up {
            let above = *edges.get(&(cell.row.checked_sub(1)?, cell.edge()))?;
            if !cells[above].down {
                return None;
            }
        }
    }

    let mut links = Vec::new();
    for (i, cell) in cells.iter().enumerate() {
        if !cell.left {
            if cell.kind == "VerticalLine" {
                continue;
            }
            return None;
        }
        let from = match cell.column.checked_sub(1) {
            None => 0,
            Some(column) => {
                let neighbour = *edges.get(&(cell.row, column))?;
                if !cells[neighbour].right {
                    return None;
                }
                node_of(neighbour)
            }
        };
        let ends = !(cell.right || cell.up || cell.down);
        if ends && (cell.is_wire() || cell.is_contact()) {
            return None;
        }
        let to = if ends { 1 } else { node_of(i) };
        if cell.is_wire() {
            nodes.join(from, to);
        } else {
            links.push((from, to, i));
        }
    }
    let links = links
        .into_iter()
        .map(|(from, to, i)| Link {
            from: nodes.find(from),
            to: nodes.find(to),
            order: i,
            elements: vec![cells[i].element()],
        })
        .collect();
    let (start, end) = (nodes.find(0), nodes.find(1));
    series_parallel(links, start, end)
}

/// Electrical nodes that wires make one.
struct Joined(Vec<usize>);

impl Joined {
    fn new(count: usize) -> Self {
        Self((0..count).collect())
    }

    fn find(&mut self, mut node: usize) -> usize {
        while self.0[node] != node {
            self.0[node] = self.0[self.0[node]];
            node = self.0[node];
        }
        node
    }

    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.find(a), self.find(b));
        self.0[a.max(b)] = a.min(b);
    }
}

type Address = (String, u64, String);

/// Splits `%MW10` into a form that sorts by number.
fn address_key(address: &str) -> Address {
    let split = address
        .find(|c: char| c.is_ascii_digit())
        .unwrap_or(address.len());
    let (area, rest) = address.split_at(split);
    let digits = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    let number = rest[..digits].parse().unwrap_or(u64::MAX);
    (area.to_owned(), number, rest[digits..].to_owned())
}

/// A list whose entries all have an address, such as memory words, timers or inputs.
fn is_symbol_list(node: &Node) -> bool {
    node.nodes().next().is_some() && node.nodes().all(|n| n.child("Address").is_some())
}

/// Finds the symbol lists at any depth.
fn collect_symbols(node: &Node, symbols: &mut Vec<(Address, String)>) {
    if is_symbol_list(node) {
        symbols.extend(node.nodes().map(symbol));
    } else {
        for part in node.nodes() {
            collect_symbols(part, symbols);
        }
    }
}

/// `symbol AT address : kind {settings} := value // comment`
fn symbol(entry: &Node) -> (Address, String) {
    let address = entry.child_text("Address").unwrap_or_default();
    let name = match entry.child_text("Symbol") {
        Some(symbol) => format!("{symbol} AT {address}"),
        None => address.clone(),
    };
    let mut settings = Vec::new();
    for part in entry.nodes() {
        match part.name {
            // The index is the number in the address.
            "Address" | "Symbol" | "Comment" | "Index" | "Value" => {}
            _ if part.children.is_empty() => {}
            _ if part.nodes().next().is_none() => {
                settings.push(format!("{}={}", part.name, part.text().trim()));
            }
            _ => settings.push(OUTLINE.inline(part)),
        }
    }
    let value = entry.child_text("Value").map(|v| format!(" := {v}"));
    let line = format!(
        "{name} : {}{}{}{}",
        entry.name,
        braces(&settings),
        value.unwrap_or_default(),
        remark(&entry.child_text("Comment").unwrap_or_default())
    );
    (address_key(&address), line)
}
