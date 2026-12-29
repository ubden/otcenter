//! The allow-list, applied to the finished bytes just before they leave.
//!
//! A service code says little by itself: 4C reads a tag but starts a download on the
//! file object, and one flipped bit makes 4D of it, which writes the tag. PCCC function
//! 01 reads and 00 writes. So every frame has to match one of the shapes below from the
//! first byte to the last, on a device of the right family.

use otc_core::{DriverError, DriverResult};

use super::{change::Change, device::Family};

pub const LIST_IDENTITY: u16 = 0x63;
pub const REGISTER: u16 = 0x65;
pub const UNREGISTER: u16 = 0x66;
/// Carries one CIP message without a connection.
pub const SEND: u16 = 0x6F;

/// What this connection may ask. The family comes from the answer to ListIdentity, the
/// slot and the change value from the person.
pub struct Scope {
    pub family: Family,
    pub slot: u8,
    pub change: Option<Change>,
    /// 0 until the device has given one.
    pub session: u32,
}

pub fn frame(frame: &[u8], scope: &Scope) -> DriverResult<()> {
    let split = frame.split_first_chunk::<24>();
    if split.is_some_and(|(head, data)| permitted(head, data, scope)) {
        return Ok(());
    }
    let start = |from: usize, len: usize| {
        let part = frame.get(from..).unwrap_or_default();
        part[..part.len().min(len)].to_vec()
    };
    Err(DriverError::Blocked(format!(
        "EtherNet/IP {:02X?} with {} bytes, message {:02X?}",
        start(0, 2),
        frame.len(),
        start(40, 8)
    )))
}

fn permitted(head: &[u8; 24], data: &[u8], scope: &Scope) -> bool {
    let word = |i: usize| u16::from_le_bytes([head[i], head[i + 1]]);
    let session = u32::from_le_bytes([head[4], head[5], head[6], head[7]]);
    // Status, the front half of the context and the options. In ListIdentity the context
    // starts with the time a device may wait before it answers.
    let zeros = head[8..16].iter().chain(&head[20..]).all(|b| *b == 0);
    if usize::from(word(2)) != data.len() || session != scope.session || !zeros {
        return false;
    }
    match (word(0), data) {
        (LIST_IDENTITY, []) | (REGISTER, [1, 0, 0, 0]) => session == 0,
        (UNREGISTER, []) => session != 0,
        #[rustfmt::skip]
        (SEND, [0, 0, 0, 0, 5, 0, 2, 0, 0, 0, 0, 0, 0xB2, 0, n1, n2, message @ ..]) => {
            session != 0
                && usize::from(u16::from_le_bytes([*n1, *n2])) == message.len()
                && only_reads(message, scope)
        },
        _ => false,
    }
}

fn only_reads(message: &[u8], scope: &Scope) -> bool {
    match scope.family {
        Family::Logix => routed(message, scope),
        Family::Micro800 => matches!(
            message,
            [0x01, 2, 0x20, 1, 0x24, 1] | [0x0E, 3, 0x20, 1, 0x24, 1, 0x30, 8]
        ),
        Family::Slc | Family::Plc5 => pccc(message, scope),
        Family::Other => false,
    }
}

/// Exactly one step over the backplane, to the slot the person has given. The message
/// inside is checked as well and cannot be routed any further.
fn routed(message: &[u8], scope: &Scope) -> bool {
    let [0x52, 2, 0x20, 6, 0x24, 1, 0x0A, 5, n1, n2, rest @ ..] = message else {
        return false;
    };
    let Some((inner, path)) = rest.split_at_checked(u16::from_le_bytes([*n1, *n2]).into()) else {
        return false;
    };
    let reads = match (inner, &scope.change) {
        ([0x01, 2, 0x20, 1, 0x24, 1], _) => true,
        #[rustfmt::skip]
        ([3, 3, 0x20, 0xAC, 0x25, 0, 1, 0, 5, 0, 1, 0, 2, 0, 3, 0, 4, 0, 0x0A, 0], _) => true,
        ([0x4C, words, 0x91, len, rest @ ..], Some(Change::Tag(name))) => {
            let fill: &[u8] = if name.len() % 2 == 1 { &[0] } else { &[] };
            usize::from(*len) == name.len()
                && usize::from(*words) * 2 == 2 + name.len() + fill.len()
                && rest.strip_prefix(name.as_bytes()) == Some(&[fill, &[2, 0]].concat())
        }
        _ => false,
    };
    reads && path == [1, 0, 1, scope.slot]
}

fn pccc(message: &[u8], scope: &Scope) -> bool {
    #[rustfmt::skip]
    let [0x4B, 2, 0x20, 0x67, 0x24, 1, 7, 9, 0x10, 9, 0x10, 0x19, 0x71,
         command, 0, _, _, function, rest @ ..] = message
    else {
        return false;
    };
    match (scope.family, command, function, rest) {
        (_, 0x06, 0x03, []) => true,
        // Number and type of the file belong together. A read with a wrong type has
        // stopped a MicroLogix 1100 until somebody cleared the fault by hand.
        (Family::Slc, 0x0F, 0xA2, [0x20, 2, 0x84, 0, 0]) => true,
        (Family::Slc, 0x0F, 0xA2, [2, place @ ..]) => match scope.change {
            Some(Change::Word { file, element }) => match place {
                [f, 0x89, e, 0] => *f == file && *e == element && file < 0xFF && element < 0xFF,
                [0xFF, 0xFF, 0, 0x89, e, 0] => file == 0xFF && *e == element && element < 0xFF,
                [f, 0x89, 0xFF, 0xFF, 0, 0] => *f == file && file < 0xFF && element == 0xFF,
                [0xFF, 0xFF, 0, 0x89, 0xFF, 0xFF, 0, 0] => (file, element) == (0xFF, 0xFF),
                _ => false,
            },
            _ => false,
        },
        // Words of the status file: S:0 to S:14, and the program checksum in S:57.
        (Family::Plc5, 0x0F, 0x01, [0, 0, 15, 0, 6, 2, 0, 30] | [0, 0, 1, 0, 6, 2, 57, 2]) => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scope(session: u32) -> Scope {
        Scope {
            family: Family::Micro800,
            slot: 0,
            change: None,
            session,
        }
    }

    fn whole(command: u16, session: u32, data: &[u8]) -> Vec<u8> {
        let mut out = command.to_le_bytes().to_vec();
        out.extend((data.len() as u16).to_le_bytes());
        out.extend(session.to_le_bytes());
        out.resize(24, 0);
        out.extend(data);
        out
    }

    /// The integration tests change the data; the header is built by the client.
    #[test]
    fn a_header_must_be_right_in_every_byte() {
        let identity = [
            0, 0, 0, 0, 5, 0, 2, 0, 0, 0, 0, 0, 0xB2, 0, 6, 0, 1, 2, 0x20, 1, 0x24, 1,
        ];
        for (good, session) in [
            (whole(LIST_IDENTITY, 0, &[]), 0),
            (whole(REGISTER, 0, &[1, 0, 0, 0]), 0),
            (whole(UNREGISTER, 0x1234, &[]), 0x1234),
            (whole(SEND, 0x1234, &identity), 0x1234),
        ] {
            let scope = scope(session);
            assert_eq!(frame(&good, &scope), Ok(()));
            for at in 0..24 {
                for value in (0..=u8::MAX).filter(|v| *v != good[at]) {
                    let mut bad = good.clone();
                    bad[at] = value;
                    // The counter that the device repeats.
                    let free = (16..20).contains(&at);
                    assert_eq!(frame(&bad, &scope).is_ok(), free, "{at} {value}");
                }
            }
            for len in 0..good.len() {
                assert!(frame(&good[..len], &scope).is_err());
            }
            assert!(frame(&[&good[..], &[0]].concat(), &scope).is_err());
        }
    }
}
