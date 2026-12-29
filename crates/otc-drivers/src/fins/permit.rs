//! The allow-list, applied to the finished bytes just before they leave.
//!
//! Checking the command code alone would not do. RUN (0401) sent without its data
//! starts the program of a CS, CJ or CP CPU, and cycle time read (0620) with `00`
//! instead of `01` erases the statistics. So the header, the data and the length of
//! every frame have to match one of the shapes below.

use std::fmt;

use otc_core::{DriverError, DriverResult};

/// MRC and SRC of a request. A type of its own, because 0401 is the command RUN and
/// at the same time the end code for "undefined command".
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Command(pub u8, pub u8);

impl fmt::Debug for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02X}{:02X}", self.0, self.1)
    }
}

pub const MEMORY: Command = Command(0x01, 0x01);
pub const PARAMETERS: Command = Command(0x02, 0x01);
pub const PROGRAM: Command = Command(0x03, 0x06);
pub const CPU_DATA: Command = Command(0x05, 0x01);
pub const UNITS: Command = Command(0x05, 0x02);
pub const STATUS: Command = Command(0x06, 0x01);
pub const CYCLE_TIME: Command = Command(0x06, 0x20);

/// CIO words together with their forced status.
pub const CIO_FORCED: u8 = 0xF0;
pub const AUXILIARY: u8 = 0xB3;
/// Racks can place their terminals anywhere below this word.
pub const IO_WORDS: u16 = 1000;
pub const MAX_IO_WORDS: u16 = 64;
/// A90 to A99: dates of the last change and the read locks.
pub const CHANGE_DATES: (u16, u16) = (90, 10);
/// One block of either kind still fits into the 1016 bytes a CP1L accepts.
pub const MAX_PROGRAM_BYTES: u16 = 992;
pub const MAX_PARAMETER_WORDS: u16 = 498;

/// Parameter areas with their size in words.
pub const PARAMETER_AREAS: [(u16, u16); 4] =
    [(0x8010, 512), (0x8012, 1280), (0x8013, 512), (0x8002, 5184)];

/// Asks a FINS/TCP server for a node number. The only TCP packet without a FINS frame.
pub const NODE_REQUEST: [u8; 20] = *b"FINS\0\0\0\x0C\0\0\0\0\0\0\0\0\0\0\0\0";

/// Header of a FINS/TCP packet that carries `frame` bytes.
pub fn tcp_header(frame: usize) -> [u8; 16] {
    let mut head = *b"FINS\0\0\0\0\0\0\0\x02\0\0\0\0";
    head[4..8].copy_from_slice(&(frame as u32 + 8).to_be_bytes());
    head
}

pub fn tcp_packet(packet: &[u8]) -> DriverResult<()> {
    if packet == NODE_REQUEST {
        return Ok(());
    }
    match packet.split_at_checked(16) {
        Some((head, body)) if head == tcp_header(body.len()) => frame(body),
        _ => Err(DriverError::Blocked("FINS/TCP packet".into())),
    }
}

/// Only the CPU of the connected PLC may be addressed: other units give the same
/// codes another meaning, and node 255 is a broadcast.
pub fn frame(frame: &[u8]) -> DriverResult<()> {
    let [
        0x80,
        0,
        2,
        0,
        node,
        0,
        0,
        own_node,
        0,
        _,
        main,
        sub,
        data @ ..,
    ] = frame
    else {
        return Err(DriverError::Blocked("FINS header".into()));
    };
    let command = Command(*main, *sub);
    if *node == 0xFF || *own_node == 0xFF || !only_reads(command, data) {
        return Err(DriverError::Blocked(format!(
            "FINS {command:?} with {} data bytes",
            data.len()
        )));
    }
    Ok(())
}

fn only_reads(command: Command, data: &[u8]) -> bool {
    let word = |high: u8, low: u8| u16::from_be_bytes([high, low]);
    // Never more than `max` at once and never past the end.
    let within = |start: u16, count: u16, max: u16, end: u16| {
        (1..=max).contains(&count) && u32::from(start) + u32::from(count) <= u32::from(end)
    };
    match (command, data) {
        (STATUS, []) | (CPU_DATA, [0x00]) | (CYCLE_TIME, [0x01]) => true,
        (UNITS, [_, count]) => (1..=25).contains(count),
        (MEMORY, &[CIO_FORCED, s1, s2, 0, n1, n2]) => {
            within(word(s1, s2), word(n1, n2), MAX_IO_WORDS, IO_WORDS)
        }
        (MEMORY, &[AUXILIARY, s1, s2, 0, n1, n2]) => (word(s1, s2), word(n1, n2)) == CHANGE_DATES,
        (PARAMETERS, &[a1, a2, s1, s2, n1, n2]) => PARAMETER_AREAS.iter().any(|(area, size)| {
            *area == word(a1, a2) && within(word(s1, s2), word(n1, n2), MAX_PARAMETER_WORDS, *size)
        }),
        (PROGRAM, &[0xFF, 0xFF, _, _, _, s4, n1, n2]) => {
            let count = word(n1, n2);
            s4 % 4 == 0 && count % 4 == 0 && (4..=MAX_PROGRAM_BYTES).contains(&count)
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATUS_FRAME: [u8; 12] = [0x80, 0, 2, 0, 0, 0, 0, 0x63, 0, 0x10, 6, 1];

    #[test]
    fn every_header_byte_counts() {
        assert_eq!(frame(&STATUS_FRAME), Ok(()));
        // Node numbers and the sequence number are free, except for the broadcast node.
        let free = |at: usize, value: u8| match at {
            4 | 7 => value != 0xFF,
            9 => true,
            _ => false,
        };
        for at in 0..10 {
            for value in 0..=255u8 {
                let mut f = STATUS_FRAME;
                f[at] = value;
                let allowed = value == STATUS_FRAME[at] || free(at, value);
                assert_eq!(frame(&f).is_ok(), allowed, "byte {at} = {value:02X}");
            }
        }
        for len in 0..12 {
            assert!(frame(&STATUS_FRAME[..len]).is_err(), "{len} bytes");
        }
    }

    #[test]
    fn a_tcp_packet_must_announce_exactly_what_it_carries() {
        let packet = [&tcp_header(12)[..], &STATUS_FRAME].concat();
        assert_eq!(tcp_packet(&packet), Ok(()));
        assert_eq!(tcp_packet(&NODE_REQUEST), Ok(()));
        for at in 0..16 {
            let mut p = packet.clone();
            p[at] ^= 1;
            assert!(tcp_packet(&p).is_err(), "byte {at}");
        }
        assert!(tcp_packet(&packet[..packet.len() - 1]).is_err());
        assert!(tcp_packet(&NODE_REQUEST[..19]).is_err());
        let mut fixed_node = NODE_REQUEST;
        fixed_node[19] = 5;
        assert!(tcp_packet(&fixed_node).is_err());
    }
}
