//! The allow-list, applied to the finished request just before it leaves.
//!
//! The function code alone would not do: %MW62000 to %MW62199 of a Schneider controller
//! are its command registers, and the relays that stop a DVP or erase it lie among those
//! that tell its state. So a profile names every block it reads, and nothing else passes.

use std::fmt;

use otc_core::{DriverError, DriverResult};

use super::profile::Profile;

pub const COILS: u8 = 1;
/// Function 02 only reads. A DVP gives its X inputs to no other one.
pub const INPUTS: u8 = 2;
pub const REGISTERS: u8 = 3;
/// Function 43 with type 14. Type 13 of the same function is CANopen, which can write.
const IDENTITY: [u8; 2] = [0x2B, 0x0E];
/// Vendor, product and version, in as many answers as the device likes.
const BASIC: u8 = 1;
pub const LAST_BASIC: u8 = 2;
/// The smallest limit for one request in the manuals of the profiles, DVP and FBs.
pub const MAX_POINTS: u16 = 255;

/// Neighbouring coils, inputs or registers, by the address in the frame, which begins at 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Block {
    pub function: u8,
    pub first: u16,
    pub count: u16,
}

impl Block {
    pub const fn coils(first: u16, count: u16) -> Self {
        Self {
            function: COILS,
            first,
            count,
        }
    }

    pub const fn registers(first: u16, count: u16) -> Self {
        Self {
            function: REGISTERS,
            first,
            count,
        }
    }

    pub fn request(self) -> [u8; 5] {
        let ([a, b], [n, m]) = (self.first.to_be_bytes(), self.count.to_be_bytes());
        [self.function, a, b, n, m]
    }
}

/// Function and first address, as a finding or an error names them.
impl fmt::Display for Block {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FC{:02} {}", self.function, self.first)
    }
}

pub fn identity(object: u8) -> [u8; 4] {
    let [function, kind] = IDENTITY;
    [function, kind, BASIC, object]
}

/// A request that has passed. Nothing that writes can be expressed with it.
pub enum Ask {
    Coils(Block),
    Inputs(Block),
    Registers(Block),
    Identity(u8),
}

pub fn check(profile: &Profile, request: &[u8]) -> DriverResult<Ask> {
    allowed(profile, request).ok_or_else(|| {
        let shown = request.iter().take(5).map(|b| format!("{b:02X}"));
        DriverError::Blocked(format!(
            "Modbus {} with {} bytes ({})",
            shown.collect::<String>(),
            request.len(),
            profile.id
        ))
    })
}

fn allowed(profile: &Profile, request: &[u8]) -> Option<Ask> {
    match *request {
        [0x2B, 0x0E, BASIC, object @ 0..=LAST_BASIC] => Some(Ask::Identity(object)),
        [function, a, b, n, m] => {
            let block = Block {
                function,
                first: u16::from_be_bytes([a, b]),
                count: u16::from_be_bytes([n, m]),
            };
            let listed = profile.blocks.contains(&block);
            match function {
                COILS if listed || of_terminals(profile, block) => Some(Ask::Coils(block)),
                INPUTS if of_terminals(profile, block) => Some(Ask::Inputs(block)),
                REGISTERS if listed => Some(Ask::Registers(block)),
                _ => None,
            }
        }
        _ => None,
    }
}

fn of_terminals(profile: &Profile, block: Block) -> bool {
    let end = u32::from(block.first) + u32::from(block.count);
    (1..=MAX_POINTS).contains(&block.count)
        && profile.terminals.iter().any(|t| {
            block.function == t.function
                && block.first >= t.base
                && end <= u32::from(t.base) + u32::from(t.count)
        })
}

#[cfg(test)]
mod tests {
    use super::{super::profile::ALL, *};

    /// Section 8 of the protocol note, written down a second time.
    #[test]
    fn no_profile_names_an_address_that_must_not_be_read() {
        for p in ALL {
            for b in p.blocks {
                let end = b.first + b.count;
                assert!([COILS, REGISTERS].contains(&b.function), "{}", p.id);
                assert!(b.count <= 100, "{} {b:?}: more than a DVP gives", p.id);
                if p.id.starts_with("schneider") {
                    let inside = b.first >= 60_000 && end <= 60_200;
                    assert!(inside && b.function == REGISTERS, "{} {b:?}", p.id);
                }
            }
        }
    }

    /// Every function with every address and the counts that matter, for every profile.
    #[test]
    fn only_the_blocks_of_the_table_pass() {
        let terminals = |id: &str, b: Block| {
            let areas: &[(u8, u32, u32)] = match id {
                "delta-dvp" => &[(INPUTS, 0x0400, 0x0500), (COILS, 0x0500, 0x0600)],
                "fatek-fbs" => &[(COILS, 0, 256), (COILS, 1000, 1256)],
                _ => &[],
            };
            let (first, end) = (b.first.into(), u32::from(b.first) + u32::from(b.count));
            let inside = |a: &(u8, u32, u32)| a.0 == b.function && a.1 <= first && end <= a.2;
            (1..=255).contains(&b.count) && areas.iter().any(inside)
        };
        for p in ALL {
            let mut passed = 0;
            for function in 0..=u8::MAX {
                let step = if [COILS, INPUTS, REGISTERS].contains(&function) {
                    1
                } else {
                    997
                };
                for first in (0..=u16::MAX).step_by(step) {
                    for count in (0..=17).chain([255, 256]) {
                        let block = Block {
                            function,
                            first,
                            count,
                        };
                        let ok = allowed(p, &block.request()).is_some();
                        let listed = p.blocks.contains(&block);
                        assert_eq!(ok, listed || terminals(p.id, block), "{} {block:?}", p.id);
                        passed += usize::from(listed);
                    }
                }
            }
            assert_eq!(passed, p.blocks.len(), "{}: a block is never tried", p.id);
        }
    }
}
