//! The allow-list, applied to the finished bytes just before they leave.
//!
//! 40 starts the program and is a slip of the finger away from 04; an M340 without an
//! application password obeys it even without a reservation. Some functions that only
//! read can stop an M580 until its power is cut. So a frame passes only if it is, byte
//! for byte, one of the four below (`docs/protokol/umas.md`, section 5).

use otc_core::{DriverError, DriverResult};

use super::wire::hex;

/// Modbus function, session and UMAS function. Session 00 is the one without a
/// reservation; no other may ever be sent.
pub const PLC_IDENT: &[u8] = &[0x5A, 0x00, 0x02];
pub const PROJECT_INFO: &[u8] = &[0x5A, 0x00, 0x03, 0x00];
pub const PLC_STATUS: &[u8] = &[0x5A, 0x00, 0x04];
pub const CARD_INFO: &[u8] = &[0x5A, 0x00, 0x06, 0x00];

const ALLOWED: [&[u8]; 4] = [PLC_IDENT, PROJECT_INFO, PLC_STATUS, CARD_INFO];

pub fn frame(frame: &[u8]) -> DriverResult<()> {
    // The transaction number in front is free.
    let [_, _, 0, 0, l1, l2, 0, request @ ..] = frame else {
        return Err(DriverError::Blocked("Modbus TCP header".into()));
    };
    if usize::from(u16::from_be_bytes([*l1, *l2])) != request.len() + 1 {
        return Err(DriverError::Blocked("Modbus TCP length".into()));
    }
    if !ALLOWED.contains(&request) {
        let start = &request[..request.len().min(8)];
        return Err(DriverError::Blocked(format!(
            "UMAS {} ({} bytes)",
            hex(start),
            request.len()
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_byte_of_a_frame_counts() {
        for request in ALLOWED {
            let good = super::super::wire::frame(0xCCB2, request);
            assert_eq!(frame(&good), Ok(()));
            for at in 0..good.len() {
                for value in (0..=255).filter(|v| *v != good[at]) {
                    let mut f = good.clone();
                    f[at] = value;
                    // 02 and 04 have the same shape, as have 03 and 06.
                    let another = ALLOWED.contains(&&f[7..]) && f[..7] == good[..7];
                    assert_eq!(frame(&f).is_ok(), at < 2 || another, "{f:02X?}");
                }
            }
            for len in 0..good.len() {
                assert!(frame(&good[..len]).is_err(), "{len} bytes of {good:02X?}");
            }
            assert!(frame(&[&good[..], &[0]].concat()).is_err());
        }
    }
}
