//! Asks once who announces itself in the local network (RFC 6762 and 6763).
//!
//! A single question from an ordinary port is answered straight to that port, so nothing has
//! to be opened in the firewall and nobody else is disturbed.

use std::collections::BTreeMap;

use otc_core::{DriverError, DriverResult};

use crate::net::Bytes;

pub const PORT: u16 = 5353;
pub const GROUP: std::net::Ipv4Addr = std::net::Ipv4Addr::new(224, 0, 0, 251);

/// The only names that are ever asked for.
pub const SERVICES: [&str; 5] = [
    "_shelly._tcp.local",
    // Shelly of the first generation has no name of its own there.
    "_http._tcp.local",
    "_esphomelib._tcp.local",
    "_mqtt._tcp.local",
    "_slzb-06._tcp.local",
];

const PTR: u16 = 12;
const TXT: u16 = 16;
const SRV: u16 = 33;
const INTERNET: u16 = 1;
/// More would be a broken or an evil answer.
const MOST_RECORDS: usize = 100;
const MOST_JUMPS: usize = 20;

/// The allow-list applied to the finished bytes: one question for one of [`SERVICES`].
pub fn question(service: &str) -> DriverResult<Vec<u8>> {
    let mut out = vec![0; 12];
    out[5] = 1;
    for label in service.split('.') {
        out.push(label.len() as u8);
        out.extend(label.bytes());
    }
    out.push(0);
    out.extend(PTR.to_be_bytes());
    out.extend(INTERNET.to_be_bytes());
    permitted(&out)?;
    Ok(out)
}

pub fn permitted(packet: &[u8]) -> DriverResult<()> {
    let asks = |service: &&str| {
        let labels = service.split('.');
        let name: Vec<u8> = labels
            .flat_map(|l| [&[l.len() as u8], l.as_bytes()].concat())
            .collect();
        let head = [0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
        packet == [&head[..], &name, &[0, 0, PTR as u8, 0, INTERNET as u8]].concat()
    };
    SERVICES.iter().any(asks).then_some(()).ok_or_else(|| {
        let start = &packet[..packet.len().min(40)];
        DriverError::Blocked(format!("mDNS {start:02X?}"))
    })
}

/// One thing a device announces.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Announcement {
    /// One of [`SERVICES`].
    pub service: String,
    /// The name of the device, without the service.
    pub name: String,
    pub port: Option<u16>,
    /// Keys in small letters.
    pub text: BTreeMap<String, String>,
}

/// What an answer announces. Anything that is not about our questions is left out.
pub fn announcements(packet: &[u8]) -> DriverResult<Vec<Announcement>> {
    if packet.be16(2)? & 0x8000 == 0 {
        return Err(DriverError::protocol("a question and no answer"));
    }
    let [questions, answers, authorities, more] = [
        packet.be16(4)?,
        packet.be16(6)?,
        packet.be16(8)?,
        packet.be16(10)?,
    ]
    .map(usize::from);
    if questions + answers + authorities + more > MOST_RECORDS {
        return Err(DriverError::protocol("too many records"));
    }
    let mut at = 12;
    for _ in 0..questions {
        name(packet, &mut at)?;
        at += 4;
    }
    let mut found: Vec<Announcement> = Vec::new();
    let mut ports = BTreeMap::new();
    let mut texts = BTreeMap::new();
    for _ in 0..answers + authorities + more {
        let owner = name(packet, &mut at)?;
        let kind = packet.be16(at)?;
        let len = usize::from(packet.be16(at + 8)?);
        let start = at + 10;
        let data = packet.slice(start, len)?;
        at = start + len;
        match kind {
            PTR => {
                let whole = name(packet, &mut start.clone())?;
                let service = SERVICES.iter().find(|s| owner.eq_ignore_ascii_case(s));
                if let Some(service) = service
                    && let Some(cut) = whole.len().checked_sub(service.len() + 1)
                    && whole.is_char_boundary(cut)
                    && whole[cut + 1..].eq_ignore_ascii_case(service)
                {
                    found.push(Announcement {
                        service: (*service).into(),
                        name: whole[..cut].into(),
                        ..Announcement::default()
                    });
                }
            }
            SRV => {
                ports.insert(owner.to_lowercase(), data.be16(4)?);
            }
            TXT => {
                texts.insert(owner.to_lowercase(), pairs(data));
            }
            _ => {}
        }
    }
    for a in &mut found {
        let whole = format!("{}.{}", a.name, a.service).to_lowercase();
        a.port = ports.get(&whole).copied();
        a.text = texts.get(&whole).cloned().unwrap_or_default();
        a.name = clean(&a.name);
    }
    Ok(found)
}

/// Reads a name at `at` and moves on behind it. The rest of a name can stand earlier in the
/// packet; jumps go only backwards and are counted, so that no packet keeps us busy.
fn name(packet: &[u8], at: &mut usize) -> DriverResult<String> {
    let mut out = String::new();
    let mut here = *at;
    let mut end = None;
    for _ in 0..MOST_JUMPS + 128 {
        let len = packet.u8_at(here)?;
        match len >> 6 {
            0 if len == 0 => {
                *at = end.unwrap_or(here + 1);
                return Ok(out);
            }
            0 => {
                let label = packet.slice(here + 1, len.into())?;
                if !out.is_empty() {
                    out.push('.');
                }
                out.push_str(&String::from_utf8_lossy(label));
                here += 1 + usize::from(len);
            }
            3 => {
                let to = usize::from(packet.be16(here)? & 0x3FFF);
                end.get_or_insert(here + 2);
                if to >= here {
                    return Err(DriverError::protocol("a name that points forward"));
                }
                here = to;
            }
            _ => return Err(DriverError::protocol("unknown kind of name")),
        }
    }
    Err(DriverError::protocol("a name without an end"))
}

fn pairs(mut data: &[u8]) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    while let Some((len, rest)) = data.split_first() {
        let Some((one, rest)) = rest.split_at_checked(usize::from(*len)) else {
            break;
        };
        data = rest;
        let one = String::from_utf8_lossy(one);
        let (key, value) = one.split_once('=').unwrap_or((&one, ""));
        if !key.is_empty() {
            // The first one counts (RFC 6763, 6.4).
            out.entry(key.to_lowercase())
                .or_insert_with(|| clean(value));
        }
    }
    out
}

fn clean(text: &str) -> String {
    let shown = text.chars().filter(|c| !c.is_control()).take(80);
    shown.collect::<String>().trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(name: &str) -> Vec<u8> {
        let mut out: Vec<u8> = name
            .split('.')
            .flat_map(|l| [&[l.len() as u8], l.as_bytes()].concat())
            .collect();
        out.push(0);
        out
    }

    fn record(owner: &[u8], kind: u16, data: &[u8]) -> Vec<u8> {
        let head = [&kind.to_be_bytes()[..], &[0x80, 1, 0, 0, 0, 10]].concat();
        [owner, &head, &(data.len() as u16).to_be_bytes(), data].concat()
    }

    /// The question of RFC 6762 for ESPHome, written out from the table in the note.
    #[test]
    fn a_question_looks_as_the_standard_says() {
        let q = question("_esphomelib._tcp.local").unwrap();
        assert_eq!(q.len(), 40);
        assert_eq!(q[..13], [0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0x0B]);
        assert_eq!(q[q.len() - 5..], [0, 0, 12, 0, 1]);
    }

    #[test]
    fn nothing_else_leaves() {
        for service in SERVICES {
            assert!(question(service).is_ok());
        }
        for other in ["_ssh._tcp.local", "_services._dns-sd._udp.local", "", "x"] {
            assert!(matches!(question(other), Err(DriverError::Blocked(_))));
        }
        let good = question(SERVICES[0]).unwrap();
        for i in 0..good.len() {
            let mut bad = good.clone();
            bad[i] ^= 1;
            assert!(permitted(&bad).is_err(), "byte {i}");
        }
        assert!(permitted(&[&good[..], &[0]].concat()).is_err());
    }

    #[test]
    fn an_answer_with_shortened_names_is_read() {
        let service = labels("_esphomelib._tcp.local");
        let mut packet = vec![0, 0, 0x84, 0, 0, 0, 0, 1, 0, 0, 0, 2];
        // The instance ends with a pointer to the service at offset 12.
        let instance = [&[5][..], b"depo1", &[0xC0, 12]].concat();
        packet.extend(record(&service, PTR, &instance));
        let at = packet.len() - instance.len();
        let owner = [0xC0, at as u8];
        packet.extend(record(&owner, SRV, &[0, 0, 0, 0, 0x17, 0xA5, 0]));
        let text = [
            &[14][..],
            b"Version=2026.1",
            &[14],
            b"api_encryption",
            &[9],
            b"mac=a4cf1",
        ]
        .concat();
        packet.extend(record(&owner, TXT, &text));
        let found = announcements(&packet).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "depo1");
        assert_eq!(found[0].port, Some(6053));
        assert_eq!(found[0].text["version"], "2026.1");
        assert_eq!(found[0].text["api_encryption"], "");
        assert_eq!(found[0].text["mac"], "a4cf1");
        for cut in 0..packet.len() {
            let _ = announcements(&packet[..cut]);
        }
    }

    #[test]
    fn a_name_cannot_lead_in_circles() {
        let mut packet = vec![0, 0, 0x84, 0, 0, 0, 0, 1, 0, 0, 0, 0];
        packet.extend([0xC0, 12, 0, 12, 0, 1, 0, 0, 0, 1, 0, 0]);
        assert!(announcements(&packet).is_err());
        // A label and then a jump back to it.
        let mut packet = vec![0, 0, 0x84, 0, 0, 0, 0, 1, 0, 0, 0, 0];
        packet.extend([1, b'a', 0xC0, 12, 0, 12, 0, 1, 0, 0, 0, 1, 0, 0]);
        assert!(announcements(&packet).is_err());
        assert!(announcements(&question(SERVICES[0]).unwrap()).is_err());
    }
}
