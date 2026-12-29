//! Who the device says it is. Only Omron and the GOT2000 name themselves, in the greeting.

use otc_core::Identity;

use super::profile::Brand;
use crate::boards::text::clean;

const LONGEST_VERSION: usize = 2000;

/// `version` is the control file of the firmware of an M241 or M251. Its form is not
/// documented, so its text is kept as it is.
pub fn identity(brand: Brand, greeting: &str, version: Option<&[u8]>) -> Identity {
    let mut id = Identity::default();
    let named = greeting.split_whitespace().find(|word| match brand {
        Brand::Omron => is_nj_or_nx(word),
        Brand::Got2000 => *word == "GOT2000",
        _ => false,
    });
    if let Some(model) = named {
        let vendor = match brand {
            Brand::Omron => "Omron",
            _ => "Mitsubishi Electric",
        };
        id.vendor = Some(vendor.into());
        id.model = Some(model.into());
    }
    if !greeting.is_empty() {
        id.extra.insert("greeting".into(), greeting.into());
    }
    if let Some(version) = version {
        let text = String::from_utf8_lossy(version);
        let lines = text.lines().map(|line| clean(line, 200));
        let lines: Vec<_> = lines.filter(|line| !line.is_empty()).collect();
        let text = lines.join("\n").chars().take(LONGEST_VERSION).collect();
        id.extra.insert("version_ini".into(), text);
    }
    id
}

/// Such as `NJ501-1500` or `NX1P2-9024DT`.
fn is_nj_or_nx(word: &str) -> bool {
    let rest = word.strip_prefix("NJ").or_else(|| word.strip_prefix("NX"));
    rest.and_then(|rest| rest.split_once('-'))
        .is_some_and(|(series, kind)| {
            let fits = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit();
            series.starts_with(|c: char| c.is_ascii_digit())
                && series.chars().all(fits)
                && !kind.is_empty()
                && kind.chars().all(|c| fits(c) || c == '-')
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_model_is_taken_for_one() {
        let model = |brand, greeting| identity(brand, greeting, None).model;
        let omron = |greeting| model(Brand::Omron, greeting);
        assert_eq!(
            omron("NJ501-1500 FTP server ready.").as_deref(),
            Some("NJ501-1500")
        );
        assert_eq!(omron("NX1P2-9024DT FTP").as_deref(), Some("NX1P2-9024DT"));
        for greeting in ["FTP server ready.", "NJ-1 x", "NXfoo-1", "NJ501", "ProFTPD"] {
            assert_eq!(omron(greeting), None, "{greeting}");
        }
        let got = "GOT2000 FTP server ready.";
        assert_eq!(model(Brand::Got2000, got).as_deref(), Some("GOT2000"));
        assert_eq!(model(Brand::Weintek, got), None);
    }
}
