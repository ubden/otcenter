//! Words from the runtime, made fit to show.

use otc_core::{Diagnostic, Metric, Severity, Text};

/// Cuts to `max` characters and drops what is invisible or turns the writing direction,
/// so a name can neither break a line nor pass for another one.
pub fn clean(text: &str, max: usize) -> String {
    let hidden = |c: &char| {
        c.is_control()
            || matches!(c, '\u{ad}' | '\u{61c}' | '\u{200b}'..='\u{200f}'
                | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}'
                | '\u{e0000}'..='\u{e007f}')
    };
    let shown: String = text.chars().filter(|c| !hidden(c)).take(max).collect();
    shown.trim().to_owned()
}

/// Like [`clean`], with `None` when nothing is left.
pub fn cleaned(text: Option<&str>, max: usize) -> Option<String> {
    text.map(|t| clean(t, max)).filter(|t| !t.is_empty())
}

/// The first few of a list, and how many more there are.
pub fn some_of(names: &[String]) -> Text {
    const SHOWN: usize = 5;
    let list = names[..names.len().min(SHOWN)].join(", ");
    match names.len().saturating_sub(SHOWN) {
        0 => Text::new(&list, &list),
        more => Text::new(
            format!("{list} ve {more} tane daha"),
            format!("{list} and {more} more"),
        ),
    }
}

pub fn finding(
    severity: Severity,
    code: &str,
    tr: impl Into<String>,
    en: impl Into<String>,
) -> Diagnostic {
    Diagnostic {
        severity,
        code: code.into(),
        text: Text::new(tr, en),
    }
}

pub fn metric(id: &str, label: (&str, &str), value: f64, unit: &str) -> Metric {
    Metric {
        id: id.into(),
        label: Text::new(label.0, label.1),
        value,
        unit: unit.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_lists_are_cut_and_say_so() {
        let names: Vec<String> = (1..=7).map(|n| format!("t{n}")).collect();
        assert_eq!(some_of(&names[..2]).tr, "t1, t2");
        assert_eq!(some_of(&names).tr, "t1, t2, t3, t4, t5 ve 2 tane daha");
        assert_eq!(some_of(&names).en, "t1, t2, t3, t4, t5 and 2 more");
    }

    #[test]
    fn tricks_are_taken_out_and_letters_stay() {
        assert_eq!(clean(" Şişe\u{202e} sayacı\r\n\u{0} ", 40), "Şişe sayacı");
        assert_eq!(cleaned(Some("\u{200b} "), 9), None);
    }
}
