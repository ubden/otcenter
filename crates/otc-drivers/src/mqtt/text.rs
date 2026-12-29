//! Words that strangers put on a broker, made fit to show.

use otc_core::{Diagnostic, Metric, Severity, Text};

/// Cuts to `max` characters and drops what is invisible or turns the writing direction,
/// so a name can neither break a line nor pass for another one.
pub fn clean(text: &str, max: usize) -> String {
    let shown = text.chars().filter(|c| is_visible(*c)).take(max);
    shown.collect::<String>().trim().to_owned()
}

/// Like [`clean`], with `None` when nothing is left.
pub fn cleaned(text: &Option<String>, max: usize) -> Option<String> {
    text.as_deref()
        .map(|t| clean(t, max))
        .filter(|t| !t.is_empty())
}

pub fn is_visible(c: char) -> bool {
    !c.is_control()
        && !matches!(c, '\u{ad}' | '\u{61c}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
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

/// Whether this can be the strength of a received signal in dBm. Without a connection
/// ESP chips give 0 or 31.
pub fn is_signal(dbm: i32) -> bool {
    (-127..0).contains(&dbm)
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
    fn tricks_are_taken_out_and_letters_stay() {
        assert_eq!(clean(" Şişe\u{202e} sensörü\r\n\u{0} ", 40), "Şişe sensörü");
        assert_eq!(clean("ğğğğ", 2), "ğğ");
        assert_eq!(cleaned(&Some("\u{200b} ".into()), 9), None);
    }
}
