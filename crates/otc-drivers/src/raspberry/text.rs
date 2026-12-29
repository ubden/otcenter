//! Words from a device, made fit to show, and small helpers for findings.

use otc_core::{Diagnostic, Metric, Severity, Text};

/// Cuts to `max` characters and drops what is invisible or turns the writing direction.
pub fn clean(text: &str, max: usize) -> String {
    let shown = text
        .chars()
        .filter(|c| !c.is_control() && !is_invisible(*c))
        .take(max);
    shown.collect::<String>().trim().to_owned()
}

fn is_invisible(c: char) -> bool {
    matches!(c, '\u{ad}' | '\u{61c}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
        | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{e0000}'..='\u{e007f}')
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
