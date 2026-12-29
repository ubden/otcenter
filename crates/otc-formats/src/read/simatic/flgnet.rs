//! LAD and FBD networks: a list of parts and the wires between their pins.
//!
//! The first connection of a wire is its source. A wire between an operand and a pin
//! gives the pin its value, a wire between pins carries the result of logic.

use std::collections::{HashMap, HashSet};

use super::{OUTLINE, tokens};
use crate::ladder::{Element, MAX_DEPTH, instruction, operand, print};
use crate::read::network::{Link, series_parallel};
use crate::read::xml::Node;

/// Electrical nodes of a LAD network; the wires follow with their own numbers.
const LEFT_RAIL: usize = 0;
const RIGHT_RAIL: usize = 1;
const FIRST_WIRE: usize = 2;

/// The network as a rung without its `;`, or as a list of parts in braces when it is
/// not made of series and parallel branches only.
pub fn rung(net: &Node) -> String {
    let network = Network::read(net);
    match network.series() {
        Some(series) => print(&series),
        None => network.listing(),
    }
}

enum Source {
    Rail,
    /// Index of a part and the name of its pin.
    Part(usize, String),
}

struct Input {
    pin: String,
    from: Source,
    wire: usize,
    /// Position among all connections, which follows the drawing from top to bottom.
    order: usize,
}

struct Part<'n, 'a> {
    node: &'n Node<'a>,
    /// Unique within the network, such as `Contact#2`.
    label: String,
    negated: HashSet<&'n str>,
    /// Pins with a value.
    operands: Vec<(String, String)>,
    inputs: Vec<Input>,
    /// Pins whose result goes to other parts, with the wire.
    outputs: Vec<(String, usize)>,
    /// Pins drawn without a connection.
    open: Vec<String>,
}

struct Network<'n, 'a> {
    parts: Vec<Part<'n, 'a>>,
    has_rail: bool,
    /// Wires that carry a result to parts and to an operand at once.
    mixed: bool,
    /// Wires that this reader does not understand, and operands without a wire.
    unknown: Vec<String>,
}

impl<'n, 'a> Network<'n, 'a> {
    fn read(net: &'n Node<'a>) -> Self {
        let mut network = Self {
            parts: Vec::new(),
            has_rail: false,
            mixed: false,
            unknown: Vec::new(),
        };
        let mut operands: HashMap<&str, String> = HashMap::new();
        let mut index: HashMap<&str, usize> = HashMap::new();
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for node in net.child("Parts").into_iter().flat_map(Node::nodes) {
            let id = node.attr("UId").unwrap_or_default();
            if node.name == "Access" {
                operands.insert(id, tokens::access(node));
                continue;
            }
            let kind = node.attr("Name").unwrap_or(node.name);
            let count = counts.entry(kind).or_default();
            *count += 1;
            index.insert(id, network.parts.len());
            network.parts.push(Part {
                node,
                label: format!("{kind}#{count}"),
                negated: node.all("Negated").filter_map(|n| n.attr("Name")).collect(),
                operands: Vec::new(),
                inputs: Vec::new(),
                outputs: Vec::new(),
                open: Vec::new(),
            });
        }
        let mut order = 0;
        for (i, wire) in net
            .child("Wires")
            .into_iter()
            .flat_map(Node::nodes)
            .enumerate()
        {
            if network
                .connect(wire, FIRST_WIRE + i, &operands, &index, &mut order)
                .is_none()
            {
                let wire = OUTLINE.inline(wire);
                network.unknown.push(format!("wire not understood: {wire}"));
            }
        }
        network.unknown.extend(unused_operands(net));
        for part in &mut network.parts {
            part.operands.sort();
        }
        network
    }

    fn connect(
        &mut self,
        wire: &Node,
        number: usize,
        operands: &HashMap<&str, String>,
        index: &HashMap<&str, usize>,
        order: &mut usize,
    ) -> Option<()> {
        let mut rail = false;
        let mut open = false;
        let mut values = Vec::new();
        let mut pins = Vec::new();
        for connection in wire.nodes() {
            let id = connection.attr("UId").unwrap_or_default();
            match connection.name {
                "Powerrail" => rail = true,
                "OpenCon" => open = true,
                "IdentCon" => values.push(operands.get(id)?.clone()),
                "NameCon" => pins.push((*index.get(id)?, connection.attr("Name")?.to_owned())),
                _ => return None,
            }
        }
        let value_first = wire.nodes().next()?.name == "IdentCon";
        let value = values.join(", ");
        self.has_rail |= rail;
        if rail {
            if !values.is_empty() {
                return None;
            }
            self.feed(pins, &Source::Rail, LEFT_RAIL, order);
        } else if value_first {
            for (part, pin) in pins {
                self.parts[part].operands.push((pin, value.clone()));
            }
        } else {
            if pins.is_empty() {
                return None;
            }
            let (from, pin) = pins.remove(0);
            if !values.is_empty() {
                self.parts[from].operands.push((pin.clone(), value));
                self.mixed |= !pins.is_empty();
            }
            if !pins.is_empty() {
                self.parts[from].outputs.push((pin.clone(), number));
                self.feed(pins, &Source::Part(from, pin), number, order);
            } else if open {
                self.parts[from].open.push(pin);
            }
        }
        Some(())
    }

    fn feed(&mut self, pins: Vec<(usize, String)>, from: &Source, wire: usize, order: &mut usize) {
        for (part, pin) in pins {
            *order += 1;
            self.parts[part].inputs.push(Input {
                pin,
                from: match from {
                    Source::Rail => Source::Rail,
                    Source::Part(part, pin) => Source::Part(*part, pin.clone()),
                },
                wire,
                order: *order,
            });
        }
    }

    fn series(&self) -> Option<Vec<Element>> {
        if self.mixed || !self.unknown.is_empty() {
            None
        } else if self.has_rail {
            self.ladder()
        } else {
            self.function_blocks()
        }
    }

    /// LAD: every part lies between the wire at its input and the wire at its output.
    fn ladder(&self) -> Option<Vec<Element>> {
        let mut links = Vec::new();
        for part in &self.parts {
            let to = match &part.outputs[..] {
                [] => RIGHT_RAIL,
                [(_, wire)] => *wire,
                _ => return None,
            };
            if part.name() == "O" && part.operands.is_empty() && part.negated.is_empty() {
                // Only joins branches.
                links.extend(part.inputs.iter().map(|input| Link {
                    from: input.wire,
                    to,
                    order: input.order,
                    elements: Vec::new(),
                }));
                continue;
            }
            let [input] = &part.inputs[..] else {
                return None;
            };
            links.push(Link {
                from: input.wire,
                to,
                order: input.order,
                elements: vec![part.element()?],
            });
        }
        series_parallel(links, LEFT_RAIL, RIGHT_RAIL)
    }

    /// FBD: a tree of And and Or boxes, followed by a chain of boxes and assignments.
    /// Everything else, such as a negated result inside a tree, has no ladder form that
    /// means the same.
    fn function_blocks(&self) -> Option<Vec<Element>> {
        let mut last = self.parts.iter().filter(|p| p.outputs.is_empty());
        let mut current = last.next()?;
        // A contact belongs to a ladder, so its rail is missing.
        let is_ladder = self.parts.iter().any(|p| p.name() == "Contact");
        if last.next().is_some() || is_ladder || self.fans_out() {
            return None;
        }
        let mut chain = Vec::new();
        let mut visited = 0;
        let mut series = loop {
            if matches!(current.name(), "A" | "O") {
                break self.logic(current, 0, &mut visited)?;
            }
            visited += 1;
            chain.push(current.element()?);
            match &current.inputs[..] {
                [] => break current.leading_contact().into_iter().collect(),
                [input] if !current.negated.contains(input.pin.as_str()) => {
                    current = self.source(input)?;
                }
                _ => return None,
            }
        };
        series.extend(chain.into_iter().rev());
        (visited == self.parts.len()).then_some(series)
    }

    /// Whether one result goes to more than one place.
    fn fans_out(&self) -> bool {
        let used: usize = self.parts.iter().map(|p| p.inputs.len()).sum();
        let given = self.parts.iter().filter(|p| !p.outputs.is_empty()).count();
        used != given || self.parts.iter().any(|p| p.outputs.len() > 1)
    }

    fn source(&self, input: &Input) -> Option<&Part<'n, 'a>> {
        match input.from {
            Source::Rail => None,
            Source::Part(part, _) => self.parts.get(part),
        }
    }

    fn logic(&self, part: &Part, depth: usize, visited: &mut usize) -> Option<Vec<Element>> {
        *visited += 1;
        if depth >= MAX_DEPTH || !part.other_negated().is_empty() {
            return None;
        }
        if is_comparison(part.name()) && part.inputs.is_empty() {
            return Some(vec![part.element()?]);
        }
        if !matches!(part.name(), "A" | "O") || !part.open.is_empty() {
            return None;
        }
        let mut pins: Vec<(usize, Vec<Element>)> = Vec::new();
        for (pin, value) in &part.operands {
            pins.push((pin_number(pin)?, vec![part.contact(pin, value)]));
        }
        for input in &part.inputs {
            if part.negated.contains(input.pin.as_str()) {
                return None;
            }
            let series = self.logic(self.source(input)?, depth + 1, visited)?;
            pins.push((pin_number(&input.pin)?, series));
        }
        pins.sort_by_key(|p| p.0);
        let branches: Vec<_> = pins.into_iter().map(|p| p.1).collect();
        Some(if part.name() == "A" {
            branches.concat()
        } else {
            vec![Element::Parallel { branches }]
        })
    }

    /// One line per part with everything connected to it.
    fn listing(&self) -> String {
        let mut out = String::from("{\n");
        for part in &self.parts {
            let mut items = part.settings();
            items.extend(part.values());
            for input in &part.inputs {
                let not = part.not(&input.pin);
                let source = match &input.from {
                    Source::Rail => "rail".to_owned(),
                    Source::Part(from, pin) => format!("{}.{pin}", self.parts[*from].label),
                };
                items.push(format!("{} <- {not}{source}", input.pin));
            }
            items.extend(part.other_negated());
            items.extend(part.open.iter().map(|pin| format!("{pin} open")));
            let line = format!("  {} {}", part.label, items.join(", "));
            out.push_str(line.replace(char::is_control, " ").trim_end());
            out.push('\n');
        }
        for problem in &self.unknown {
            out.push_str(&format!("  {}\n", problem.replace(char::is_control, " ")));
        }
        out.push('}');
        out
    }
}

fn unused_operands(net: &Node) -> Vec<String> {
    let wires = net.child("Wires").into_iter().flat_map(Node::nodes);
    let used: HashSet<&str> = wires
        .flat_map(|wire| wire.all("IdentCon"))
        .filter_map(|c| c.attr("UId"))
        .collect();
    let operands = net.child("Parts").into_iter().flat_map(|p| p.all("Access"));
    operands
        .filter(|o| !used.contains(o.attr("UId").unwrap_or_default()))
        .map(|o| format!("operand without a wire: {}", tokens::access(o)))
        .collect()
}

fn is_comparison(name: &str) -> bool {
    matches!(
        name,
        "Eq" | "Ne" | "Gt" | "Ge" | "Lt" | "Le" | "InRange" | "OutRange"
    )
}

/// 2 for `in2`.
fn pin_number(pin: &str) -> Option<usize> {
    pin.strip_prefix("in")?.parse().ok()
}

impl Part<'_, '_> {
    fn name(&self) -> &str {
        self.node.attr("Name").unwrap_or(self.node.name)
    }

    /// Negated pins that carry no operand and no input, such as an output.
    fn other_negated(&self) -> Vec<String> {
        let is_input = |pin: &str| self.inputs.iter().any(|i| i.pin == pin);
        let has_value = |pin: &str| self.operands.iter().any(|(p, _)| p == pin);
        let pins = self.negated.iter();
        let mut others: Vec<String> = pins
            .filter(|pin| !is_input(pin) && !has_value(pin))
            .map(|pin| format!("NOT {pin}"))
            .collect();
        others.sort_unstable();
        others
    }

    fn not(&self, pin: &str) -> &'static str {
        if self.negated.contains(pin) {
            "NOT "
        } else {
            ""
        }
    }

    fn contact(&self, pin: &str, value: &str) -> Element {
        let op = if self.negated.contains(pin) {
            "NC"
        } else {
            "NO"
        };
        instruction(op, vec![operand(value)])
    }

    /// The contact in front of an FBD assignment whose input is a plain operand.
    fn leading_contact(&self) -> Option<Element> {
        self.coil()?;
        let (pin, value) = self.operands.iter().find(|(pin, _)| pin == "in")?;
        Some(self.contact(pin, value))
    }

    /// Neutral names of plain coils.
    fn coil(&self) -> Option<&'static str> {
        Some(match (self.name(), self.negated.contains("operand")) {
            ("Coil", false) => "COIL",
            ("Coil", true) => "COIL_N",
            ("SCoil", false) => "SET",
            ("RCoil", false) => "RESET",
            _ => return None,
        })
    }

    /// Contacts and coils get neutral names, everything else becomes a box that names
    /// each connected pin.
    fn element(&self) -> Option<Element> {
        let target = self.operands.iter().find(|(pin, _)| pin == "operand");
        let usual = |pin: &str| matches!(pin, "operand" | "in");
        let simple = self.operands.iter().all(|(pin, _)| usual(pin))
            && self.other_negated().is_empty()
            && !self
                .inputs
                .iter()
                .any(|i| self.negated.contains(i.pin.as_str()));
        if let Some((_, target)) = target.filter(|_| simple) {
            if self.name() == "Contact" {
                return Some(self.contact("operand", target));
            }
            if let Some(op) = self.coil() {
                return Some(instruction(op, vec![operand(target)]));
            }
        }
        let mut items = self.settings();
        items.extend(self.values());
        items.extend(self.other_negated());
        // The pins that the current runs through, unless they are the usual ones.
        for input in &self.inputs {
            if !matches!(input.pin.as_str(), "en" | "pre" | "in")
                || !self.not(&input.pin).is_empty()
            {
                items.push(format!("{} <- {}rung", input.pin, self.not(&input.pin)));
            }
        }
        for (pin, _) in &self.outputs {
            if !matches!(pin.as_str(), "eno" | "out") {
                items.push(format!("{pin} -> rung"));
            }
        }
        let args = items.iter().map(|i| operand(i)).collect();
        let name = self.name();
        let is_word = name.starts_with(char::is_alphabetic)
            && name.chars().all(|c| c.is_alphanumeric() || c == '_');
        is_word.then(|| instruction(name, args))
    }

    fn values(&self) -> Vec<String> {
        let list = self.operands.iter();
        list.map(|(pin, value)| format!("{pin} := {}{value}", self.not(pin)))
            .collect()
    }

    /// Block, instance, data types and other settings of the part itself.
    fn settings(&self) -> Vec<String> {
        let mut items = Vec::new();
        let call = self.node.child("CallInfo");
        if let Some(name) = call.and_then(|c| c.attr("Name")) {
            items.push(format!("\"{name}\""));
        }
        let instance = call.unwrap_or(self.node).child("Instance");
        items.extend(instance.map(tokens::instance));
        for (key, value) in &self.node.attrs {
            if !matches!(*key, "Name" | "UId") {
                items.push(format!("{key}={value}"));
            }
        }
        for part in self.node.nodes() {
            match part.name {
                "TemplateValue" if part.attr("Name") == Some("Card") => {} // number of pins
                "TemplateValue" => {
                    let name = part.attr("Name").unwrap_or("?");
                    items.push(format!("{name}={}", part.text().trim()));
                }
                // How the editor shows the part, or handled elsewhere.
                "Negated" | "Instance" | "CallInfo" | "Invisible" | "AutomaticTyped" => {}
                _ => items.push(OUTLINE.inline(part)),
            }
        }
        items
    }
}
