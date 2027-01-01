//! Who made a network card, from its first digits. A hint and no proof: the card can be of
//! another maker than the device, and a number can be changed.

use std::sync::LazyLock;

pub struct Maker {
    pub name: &'static str,
    /// The same maker in the library, if it has devices of it.
    pub vendor: Option<&'static str>,
    digits: Vec<&'static str>,
}

static MAKERS: LazyLock<Vec<Maker>> = LazyLock::new(|| {
    let lines = include_str!("makers.txt").lines();
    lines
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let mut parts = l.split('\t');
            let id = parts.next()?;
            Some(Maker {
                vendor: (id != "-").then_some(id),
                name: parts.next()?,
                digits: parts.next()?.split(' ').collect(),
            })
        })
        .collect()
});

pub fn maker_of(mac: [u8; 6]) -> Option<&'static Maker> {
    let mac: String = mac.iter().map(|b| format!("{b:02X}")).collect();
    let fits = |m: &&Maker| m.digits.iter().any(|d| mac.starts_with(d));
    MAKERS.iter().find(fits)
}

/// The maker in the library that a device names itself.
pub fn vendor_named(name: &str) -> Option<&'static str> {
    MAKERS
        .iter()
        .find(|m| m.name == name)
        .and_then(|m| m.vendor)
}

pub fn shown(mac: [u8; 6]) -> String {
    mac.map(|b| format!("{b:02X}")).join(":")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_digits_name_the_maker() {
        let of = |mac| maker_of(mac).map(|m| (m.name, m.vendor));
        assert_eq!(
            of([0x00, 0x18, 0x23, 1, 2, 3]),
            Some(("Delta Electronics", Some("delta")))
        );
        assert_eq!(
            of([0x00, 0x0C, 0x26, 1, 2, 3]),
            Some(("Weintek", Some("weintek")))
        );
        assert_eq!(of([0x00, 0x01, 0x05, 1, 2, 3]), Some(("Beckhoff", None)));
        assert_eq!(of([0x02, 0x00, 0x00, 1, 2, 3]), None);
        assert_eq!(shown([0, 0x18, 0x23, 0xAB, 2, 3]), "00:18:23:AB:02:03");
        assert_eq!(vendor_named("Rockwell Automation"), Some("rockwell"));
        assert_eq!(vendor_named("Reliance Electric"), None);
        assert_eq!(MAKERS.len(), 31);
        let hex = |d: &&str| (6..=9).contains(&d.len()) && d.bytes().all(|b| b.is_ascii_hexdigit());
        assert!(MAKERS.iter().all(|m| m.digits.iter().all(hex)));
    }
}
