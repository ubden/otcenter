//! Error codes of the three layers. Protection is a status of its own, never a reason
//! to try harder.

use otc_core::DriverError;

/// Status in the header of every EtherNet/IP frame.
pub fn of_header(status: u32) -> DriverError {
    let code = format!("EtherNet/IP status {status:04X}");
    match status {
        0x01 | 0x69 => DriverError::Unsupported(code),
        0x02 => DriverError::Unreachable(format!("the device has no memory left ({code})")),
        0x64 => DriverError::Unreachable(format!("the device ended the session ({code})")),
        0x6A => DriverError::Protected(format!(
            "this port gives no access; CIP Security may be in use ({code})"
        )),
        _ => DriverError::Protocol(code),
    }
}

/// General status of a CIP answer with the first word of its extension.
pub fn of_cip(status: u8, extended: u16) -> DriverError {
    let code = format!("CIP status {status:02X}, {extended:04X}");
    match (status, extended) {
        (0x01, _) => {
            DriverError::Unreachable(format!("nothing answers in this slot of the rack ({code})"))
        }
        (0x02, _) => DriverError::Io(format!("the controller is too busy ({code})")),
        (0x04 | 0x05 | 0x08 | 0x14 | 0x16, _) => DriverError::Unsupported(code),
        (0x0F, _) | (0xFF, 0x2100 | 0x2102 | 0x2103) => {
            DriverError::Protected(format!("the controller refuses access ({code})"))
        }
        (0x10, _) | (0xFF, 0x2101 | 0x2108) => {
            DriverError::Precondition(format!("not possible at the moment ({code})"))
        }
        _ => DriverError::Protocol(code),
    }
}

/// Status byte of a PCCC answer; F0 points to the extended one.
pub fn of_pccc(status: u8, extended: Option<u8>) -> DriverError {
    let code = match extended {
        Some(e) => format!("PCCC status {status:02X}, {e:02X}"),
        None => format!("PCCC status {status:02X}"),
    };
    match (status, extended) {
        (0x60, _) | (0xF0, Some(0x0B | 0x10 | 0x1E)) => {
            DriverError::Protected(format!("the processor refuses access ({code})"))
        }
        (0xF0, Some(0x1A | 0x1B)) => DriverError::Precondition(format!(
            "somebody works on the program with the engineering software ({code})"
        )),
        (0x70 | 0xB0, _) | (0xF0, Some(0x0E)) => {
            DriverError::Precondition(format!("not possible at the moment ({code})"))
        }
        (0x30, _) => DriverError::Unreachable(format!("no processor answers ({code})")),
        (0x10 | 0x50, _) | (0xF0, Some(0x01..=0x07 | 0x09 | 0x0A | 0x11..=0x13 | 0x17)) => {
            DriverError::Unsupported(format!("not available in this processor ({code})"))
        }
        _ => DriverError::Io(format!("the processor could not answer ({code})")),
    }
}
