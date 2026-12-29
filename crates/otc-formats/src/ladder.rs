//! One neutral notation for ladder logic of every brand.
//!
//! ```text
//! // Conveyor start with seal-in
//! XIC(Start)[XIC(Auto),XIC(Run)]XIO(Stop)OTE(Run);
//! ```
//! Elements side by side are in series, `[a,b]` are parallel branches (a branch may be empty),
//! `;` ends a rung, and lines starting with `//` before a rung are its comment.
//! Mnemonics and operands stay those of the brand; only the structure is common.

use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Rung {
    pub comment: String,
    /// The rung as written, for comparing.
    pub text: String,
    pub series: Vec<Element>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum Element {
    Instruction {
        op: String,
        args: Vec<String>,
        shape: Shape,
    },
    Parallel {
        branches: Vec<Vec<Element>>,
    },
}

/// How the element is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Shape {
    /// `-| |-`
    Open,
    /// `-|/|-`
    Closed,
    /// `-( )-`
    Coil,
    /// `-(L)-` or `-(S)-`
    Set,
    /// `-(U)-` or `-(R)-`
    Reset,
    /// Anything with a name and parameters.
    Box,
}

/// Branches inside branches. Real programs stay below ten; the limit protects the stack.
pub(crate) const MAX_DEPTH: usize = 100;

/// Splits a ladder text into rungs. A rung that cannot be understood keeps its text and
/// has an empty `series`, so that nothing is hidden.
pub fn parse(text: &str) -> Vec<Rung> {
    let mut rungs = Vec::new();
    let mut comment: Vec<&str> = Vec::new();
    let mut rest = text.trim_start();
    while !rest.is_empty() {
        if let Some(line) = rest.strip_prefix("//") {
            let (line, tail) = line.split_once('\n').unwrap_or((line, ""));
            comment.push(line.strip_prefix(' ').unwrap_or(line).trim_end());
            rest = tail.trim_start();
            continue;
        }
        let (rung, tail) = rest.split_at(rung_len(rest));
        rungs.push(Rung {
            comment: comment.join("\n"),
            text: rung.trim_end().to_owned(),
            series: read_series(rung).unwrap_or_default(),
        });
        comment.clear();
        rest = tail.trim_start();
    }
    if !comment.is_empty() {
        rungs.push(Rung {
            comment: comment.join("\n"),
            ..Rung::default()
        });
    }
    rungs
}

/// Length of the first rung with its `;`. A `;` at the end of a line always ends the rung,
/// so that a damaged rung cannot swallow the ones after it.
fn rung_len(text: &str) -> usize {
    let bytes = text.as_bytes();
    let (mut depth, mut quote, mut i) = (0usize, None, 0);
    while let Some(&b) = bytes.get(i) {
        match b {
            b';' if (depth == 0 && quote.is_none()) || ends_line(&bytes[i + 1..]) => return i + 1,
            b'$' if quote.is_some() => i += 1,
            _ if quote.is_some() => quote = quote.filter(|q| *q != b),
            b'\'' | b'"' => quote = Some(b),
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth = depth.saturating_sub(1),
            _ => {}
        }
        i += 1;
    }
    bytes.len()
}

fn ends_line(rest: &[u8]) -> bool {
    let next = rest.iter().find(|b| !matches!(b, b' ' | b'\t'));
    matches!(next, None | Some(b'\n' | b'\r'))
}

/// The elements of one rung, with or without its `;`.
fn read_series(rung: &str) -> Option<Vec<Element>> {
    let mut p = Parser { text: rung, pos: 0 };
    let series = p.series(0)?;
    if p.peek() == Some(b';') {
        p.pos += 1;
    }
    p.skip_blanks();
    p.peek().is_none().then_some(series)
}

struct Parser<'a> {
    text: &'a str,
    pos: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.pos).copied()
    }

    fn skip_blanks(&mut self) {
        while self.peek().is_some_and(|b| b.is_ascii_whitespace()) {
            self.pos += 1;
        }
    }

    fn series(&mut self, depth: usize) -> Option<Vec<Element>> {
        let mut series = Vec::new();
        loop {
            self.skip_blanks();
            series.push(match self.peek() {
                None | Some(b',' | b']' | b';') => return Some(series),
                Some(b'[') if depth < MAX_DEPTH => self.parallel(depth + 1)?,
                Some(_) => self.instruction()?,
            });
        }
    }

    fn parallel(&mut self, depth: usize) -> Option<Element> {
        let mut branches = Vec::new();
        loop {
            self.pos += 1; // the opening bracket or the comma
            branches.push(self.series(depth)?);
            match self.peek()? {
                b',' => {}
                b']' => {
                    self.pos += 1;
                    return Some(Element::Parallel { branches });
                }
                _ => return None,
            }
        }
    }

    fn instruction(&mut self) -> Option<Element> {
        let rest = &self.text[self.pos..];
        if !rest.starts_with(|c: char| c.is_alphabetic() || c == '_') {
            return None;
        }
        let len = rest
            .find(|c: char| !(c.is_alphanumeric() || "_.:=<>+-*/&#".contains(c)))
            .unwrap_or(rest.len());
        self.pos += len;
        self.skip_blanks();
        let args = match self.peek() {
            Some(b'(') => self.operands()?,
            _ => Vec::new(),
        };
        Some(instruction(&rest[..len], args))
    }

    /// Splits at the commas that are not inside brackets or quotes.
    fn operands(&mut self) -> Option<Vec<String>> {
        let mut closers = Vec::new();
        let mut args = Vec::new();
        let mut start = self.pos + 1;
        loop {
            let b = self.peek()?;
            match b {
                b'(' => closers.push(b')'),
                b'[' => closers.push(b']'),
                b'{' => closers.push(b'}'),
                b')' | b']' | b'}' if closers.pop() != Some(b) => return None,
                b'\'' | b'"' => self.skip_quoted(b)?,
                _ => {}
            }
            let done = closers.is_empty();
            if done || (b == b',' && closers.len() == 1) {
                let arg = self.text[start..self.pos].trim();
                if !(done && args.is_empty() && arg.is_empty()) {
                    args.push(arg.to_owned());
                }
                start = self.pos + 1;
            }
            self.pos += 1;
            if done {
                return Some(args);
            }
        }
    }

    /// Moves to the closing quote. `$` protects the next character, as in Logix and IEC strings.
    fn skip_quoted(&mut self, quote: u8) -> Option<()> {
        loop {
            self.pos += 1;
            match self.peek()? {
                b'$' => self.pos += 1,
                b if b == quote => return Some(()),
                _ => {}
            }
        }
    }
}

/// Rockwell mnemonics, and the neutral ones that the readers of other brands write for
/// plain contacts and coils.
fn shape_of(op: &str) -> Shape {
    match op {
        "XIC" | "NO" => Shape::Open,
        "XIO" | "NC" => Shape::Closed,
        "OTE" | "COIL" => Shape::Coil,
        "OTL" | "SET" => Shape::Set,
        "OTU" | "RESET" => Shape::Reset,
        _ => Shape::Box,
    }
}

pub(crate) fn instruction(op: &str, args: Vec<String>) -> Element {
    Element::Instruction {
        op: op.to_owned(),
        args,
        shape: shape_of(op),
    }
}

/// Writes elements in the notation that [`parse`] reads, without the final `;`.
pub(crate) fn print(series: &[Element]) -> String {
    let mut out = String::new();
    print_into(series, &mut out);
    out
}

fn print_into(series: &[Element], out: &mut String) {
    for element in series {
        match element {
            Element::Instruction { op, args, .. } => {
                out.push_str(op);
                out.push('(');
                out.push_str(&args.join(","));
                out.push(')');
            }
            Element::Parallel { branches } => {
                for (i, branch) in branches.iter().enumerate() {
                    out.push(if i == 0 { '[' } else { ',' });
                    print_into(branch, out);
                }
                out.push(']');
            }
        }
    }
}

/// An operand as it can stand in the notation: quoted when its own characters would
/// otherwise be taken for commas, brackets or quotes.
pub(crate) fn operand(text: &str) -> String {
    let text = text.trim().replace(char::is_control, " ");
    let plain = [Element::Instruction {
        op: "X".into(),
        args: vec![text.clone()],
        shape: Shape::Box,
    }];
    if !text.is_empty() && read_series(&print(&plain)).as_deref() == Some(&plain) {
        return text;
    }
    format!("\"{}\"", text.replace('$', "$$").replace('"', "$\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn series(text: &str) -> Vec<Element> {
        let rungs = parse(text);
        assert_eq!(rungs.len(), 1, "{text}");
        rungs[0].series.clone()
    }

    fn args(text: &str) -> Vec<String> {
        match &series(text)[..] {
            [Element::Instruction { args, .. }] => args.clone(),
            other => panic!("one instruction expected, got {other:?}"),
        }
    }

    #[test]
    fn reads_the_documented_example() {
        let rungs = parse(
            "// Conveyor start with seal-in\nXIC(Start)[XIC(Auto),XIC(Run)]XIO(Stop)OTE(Run);\n",
        );
        assert_eq!(rungs.len(), 1);
        assert_eq!(rungs[0].comment, "Conveyor start with seal-in");
        assert_eq!(
            rungs[0].text,
            "XIC(Start)[XIC(Auto),XIC(Run)]XIO(Stop)OTE(Run);"
        );
        let [
            Element::Instruction { shape: a, .. },
            Element::Parallel { branches },
            Element::Instruction { shape: b, .. },
            Element::Instruction { shape: c, .. },
        ] = &rungs[0].series[..]
        else {
            panic!("{:?}", rungs[0].series);
        };
        assert_eq!((*a, *b, *c), (Shape::Open, Shape::Closed, Shape::Coil));
        assert_eq!(branches.len(), 2);
    }

    #[test]
    fn keeps_difficult_operands_whole() {
        assert_eq!(args("CPT(Dest,(A+B)*C);"), ["Dest", "(A+B)*C"]);
        assert_eq!(args("MOV(Arr[i,2],X.Y[3]);"), ["Arr[i,2]", "X.Y[3]"]);
        assert_eq!(args("CONCAT(S,'a,b;)$'[',D);"), ["S", "'a,b;)$'['", "D"]);
        assert_eq!(args("CMP(LIMIT(1, B , 3)<>Data[0,N[1,2]]);").len(), 1);
        assert_eq!(args("TON(Timer1,?,?);"), ["Timer1", "?", "?"]);
        assert_eq!(args("MSG(a,,b);"), ["a", "", "b"]);
        assert_eq!(args("CALL(\"Motor (1), left\", in := 5);").len(), 2);
        assert!(args("NOP();").is_empty());
        assert!(args("AFI;").is_empty());
        assert_eq!(series("AFI XIC (a) NOP OTE(b)").len(), 4);
    }

    #[test]
    fn reads_nested_and_empty_branches() {
        let s = series("[XIC(a) ,[XIC(b),]XIO(c) , ]OTE(d);");
        let [Element::Parallel { branches }, _] = &s[..] else {
            panic!("{s:?}");
        };
        assert_eq!(branches.len(), 3);
        assert!(branches[2].is_empty());
        let [Element::Parallel { branches: inner }, _] = &branches[1][..] else {
            panic!("{branches:?}");
        };
        assert_eq!((inner.len(), inner[1].len()), (2, 0));
    }

    #[test]
    fn printing_and_reading_again_gives_the_same_structure() {
        for text in [
            "XIC(Start)[XIC(Auto),XIC(Run)]XIO(Stop)OTE(Run);",
            "[XIC(a),[XIC(b),]XIO(c),]OTE(d);",
            "CPT(Dest,(A+B)*C)MOV(Arr[i,2],X.Y[3])MSG(a,,b)NOP();",
            "XIC(a)[OTE(b),XIC(c)OTL(d),OTU(e)CONCAT(S,'x$'),(',D)];",
        ] {
            let first = series(text);
            assert!(!first.is_empty(), "{text}");
            let printed = print(&first) + ";";
            assert_eq!(printed, text);
            assert_eq!(series(&printed), first);
        }
    }

    #[test]
    fn unreadable_rungs_keep_their_text_and_do_not_disturb_the_others() {
        for bad in [
            "XIC(a;",
            "XIC(a))OTE(b);",
            "[XIC(a)OTE(b);",
            "XIC(a]);",
            "XIC('a);",
            ")(;",
            "{ TON#1: IN <- rail };",
            "XIC(a)]OTE(b);",
            "=1;",
        ] {
            let text = format!("XIC(x)OTE(y);\n// broken\n{bad}\nXIC(z)OTE(w);\n");
            let rungs = parse(&text);
            assert_eq!(rungs.len(), 3, "{bad}");
            assert_eq!(rungs[1].text, bad);
            assert_eq!(rungs[1].comment, "broken");
            assert!(rungs[1].series.is_empty(), "{bad}");
            assert_eq!(rungs[2].series.len(), 2, "{bad}");
        }
    }

    #[test]
    fn comments_at_the_end_and_several_rungs_on_one_line_are_kept() {
        let rungs = parse("NOP(); XIC(a)OTE(b);;\r\n//first\r\n//\r\n//  third");
        assert_eq!(rungs.len(), 4);
        assert_eq!(rungs[2].text, ";");
        assert_eq!(rungs[3].comment, "first\n\n third");
        assert_eq!(rungs[3].text, "");
    }

    #[test]
    fn nesting_is_limited() {
        let nested = |n: usize| format!("{}XIC(a){};", "[".repeat(n), "]".repeat(n));
        assert_eq!(series(&nested(MAX_DEPTH)).len(), 1);
        assert!(series(&nested(MAX_DEPTH + 1)).is_empty());
        assert!(series(&nested(200_000)).is_empty());
        assert_eq!(
            args(&format!("CMP({}a{});", "(".repeat(5000), ")".repeat(5000))).len(),
            1
        );
    }

    #[test]
    fn operands_are_quoted_only_when_needed() {
        assert_eq!(operand("%MW0 := %MW1 + 1"), "%MW0 := %MW1 + 1");
        assert_eq!(operand("\"Tag, 1\".x"), "\"Tag, 1\".x");
        for difficult in ["a,b", "a)", "it's", "5\" pipe", "", "a$'"] {
            let quoted = operand(difficult);
            assert_eq!(args(&format!("X({quoted});")), [quoted.as_str()]);
        }
    }
}
