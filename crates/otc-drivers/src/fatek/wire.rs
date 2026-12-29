//! The connection to a FATEK controller and the list of requests that may leave.

use std::time::Duration;

use otc_core::{DriverError, DriverResult, Endpoint};
use tokio::time::timeout;

use super::{
    frame::{Framing, hex},
    place::io_end,
};
use crate::net::{Bytes, TcpLink};

/// FATEK server of the Ethernet boards and modules for FBs and B1. No document names a
/// standard port of the M series.
pub const PORT: u16 = 500;

/// 41, one digit away, starts and stops the program.
const STATUS: u8 = 0x40;
/// 45 writes points, 42 forces them.
const POINTS: u8 = 0x44;
/// 47 writes registers.
const REGISTERS: u8 = 0x46;
/// 49 writes as well.
const MIXED: u8 = 0x48;
const DETAIL: u8 = 0x53;

/// The only registers read from an FBs or B1.
const FBS_REGISTERS: &[u8] = b"07R04049R04136R04137R04138R04139R04157R04167";
/// The only registers read from an M series CPU: 13 from R35360 on.
const M_REGISTERS: &[u8] = &[13, b'R', 0x8A, 0x20];
/// M1912 stops the machine and M1913 switches its outputs off, so here they are only read.
const STOP_RELAYS: &[u8] = b"02M1912";

/// The most points one request can ask for. The count has one byte and 0 means 256.
const MAX_POINTS: u16 = 256;

/// The complete list of requests this driver can send. It covers station, addresses and
/// shape as well as the command, so a cut or damaged request does not reach a device either.
fn allowed(framing: Framing, station: u8, command: u8, data: &[u8]) -> bool {
    // Station 0 addresses every PLC on the line, 255 is the Ethernet module itself.
    (1..=254).contains(&station)
        && match (framing, command) {
            (_, STATUS) | (Framing::Ascii, DETAIL) => data.is_empty(),
            (Framing::Ascii, MIXED) => data == FBS_REGISTERS,
            (Framing::Binary, REGISTERS) => data == M_REGISTERS,
            (Framing::Ascii, POINTS) if data == STOP_RELAYS => true,
            (_, POINTS) => inputs_or_outputs(framing, data),
            _ => false,
        }
}

/// Whether the data of command 44 names only existing inputs or only existing outputs.
fn inputs_or_outputs(framing: Framing, data: &[u8]) -> bool {
    let (count, letter, first) = match (framing, data) {
        (Framing::Ascii, &[c1, c2, letter, ref number @ ..])
            if number.len() == 4 && number.iter().all(u8::is_ascii_digit) =>
        {
            let number = number.iter().fold(0, |n, d| n * 10 + u32::from(d - b'0'));
            match hex(&[c1, c2]) {
                Ok(count) if ![c1, c2].iter().any(u8::is_ascii_lowercase) => {
                    (count, letter, number)
                }
                _ => return false,
            }
        }
        (Framing::Binary, &[count, letter, a, b]) => {
            (count.into(), letter, u16::from_be_bytes([a, b]).into())
        }
        _ => return false,
    };
    let count = if count == 0 { MAX_POINTS.into() } else { count };
    matches!(letter, b'X' | b'Y') && first + count <= io_end(framing).into()
}

/// Translates an error code. The protocol has none for protection.
fn check(code: u8) -> DriverResult<()> {
    Err(match code {
        0 => return Ok(()),
        0x2 => DriverError::Io("the PLC refused a value of the request (2)".into()),
        0x4 | 0x9 => {
            DriverError::Unsupported(format!("the PLC does not execute this command ({code:X})"))
        }
        0xA => DriverError::Unsupported("the PLC does not have this address (A)".into()),
        _ => DriverError::Protocol(format!("PLC answered with error {code:X}")),
    })
}

/// Answer to command 53, as far as the manual explains it.
pub struct Detail {
    pub status: u8,
    /// `40` is V4.0x. The first digit is 3 on the older FB, FBE and FBN.
    pub os: u8,
    /// Size of the program memory in words, not of the program.
    pub program_words: u16,
}

/// Special registers of FBs.
pub struct FbsRegisters {
    pub stop_cause: u16,
    /// Present, longest and shortest scan time in ms.
    pub scan: [u16; 3],
    pub status: u16,
    pub os: u16,
    pub model: u16,
}

/// Special registers of the M series.
pub struct MRegisters {
    pub errors: u16,
    pub status: u32,
    /// Major version, then minor version and patch.
    pub os: [u16; 2],
    pub model: u16,
    /// Present, longest and shortest scan time in ms.
    pub scan: [u16; 3],
}

pub struct FatekClient {
    /// Empty after a failed exchange. Answers carry no request number, so one that
    /// arrives late could be taken for the answer to the next request.
    link: Option<TcpLink>,
    framing: Framing,
    station: u8,
    timeout: Duration,
}

impl FatekClient {
    pub async fn connect(ep: &Endpoint, framing: Framing) -> DriverResult<Self> {
        let station = ep.number("station", 1)?;
        if !(1..=254).contains(&station) {
            return Err(DriverError::Precondition(
                "the station number must be 1-254".into(),
            ));
        }
        if framing == Framing::Binary && ep.port.is_none() {
            return Err(DriverError::Precondition(
                "the port is missing; no standard one is documented for the M series".into(),
            ));
        }
        Ok(Self {
            link: Some(TcpLink::open(ep, PORT).await?),
            framing,
            station,
            timeout: ep.timeout,
        })
    }

    /// The only way to the wire. `size` is the length of the data in a successful answer.
    pub async fn request(
        &mut self,
        command: u8,
        data: &[u8],
        size: usize,
    ) -> DriverResult<Vec<u8>> {
        let (framing, station) = (self.framing, self.station);
        if !allowed(framing, station, command, data) {
            return Err(DriverError::Blocked(format!(
                "FATEK {command:02X} with {} data bytes",
                data.len()
            )));
        }
        let mut link = self
            .link
            .take()
            .ok_or_else(|| DriverError::protocol("connection was closed after a failure"))?;
        let exchange = async {
            // An answer does not repeat the address, so one that comes twice would pass
            // for the next. Whatever is here before the request cannot be its answer.
            tokio::select! {
                biased;
                early = link.receive(|buf| (!buf.is_empty()).then_some(buf.len())) => {
                    early?;
                    return Err(DriverError::protocol("an answer came without a request"));
                }
                () = std::future::ready(()) => {}
            }
            link.send(&framing.request(station, command, data)).await?;
            let frame = link.receive(|buf| framing.answer_len(buf, size)).await?;
            framing.answer(station, command, size, &frame)
        };
        let (code, data) = timeout(self.timeout, exchange)
            .await
            .map_err(|_| DriverError::Timeout)??;
        self.link = Some(link);
        check(code).map(|()| data)
    }

    /// The first status byte of command 40. The other two are reserved.
    pub async fn status(&mut self) -> DriverResult<u8> {
        match self.framing {
            Framing::Ascii => {
                let data = self.request(STATUS, &[], 6).await?;
                Ok((hex(&data)? >> 16) as u8)
            }
            Framing::Binary => self.request(STATUS, &[], 3).await?.u8_at(0),
        }
    }

    /// Main unit and system version of an FB, FBs or B1.
    pub async fn detail(&mut self) -> DriverResult<Detail> {
        let data = self.request(DETAIL, &[], 128).await?;
        let status = |n: usize, bytes: usize| hex(data.slice(n * 2 - 2, bytes * 2)?);
        Ok(Detail {
            status: status(1, 1)? as u8,
            os: status(4, 1)? as u8,
            program_words: status(5, 2)? as u16,
        })
    }

    pub async fn fbs_registers(&mut self) -> DriverResult<FbsRegisters> {
        let data = self.request(MIXED, FBS_REGISTERS, 7 * 4).await?;
        let mut r = [0; 7];
        for (value, digits) in r.iter_mut().zip(data.chunks(4)) {
            *value = hex(digits)? as u16;
        }
        let [stop_cause, now, longest, shortest, status, os, model] = r;
        Ok(FbsRegisters {
            stop_cause,
            scan: [now, longest, shortest],
            status,
            os,
            model,
        })
    }

    pub async fn m_registers(&mut self) -> DriverResult<MRegisters> {
        let data = self.request(REGISTERS, M_REGISTERS, 13 * 2).await?;
        let r = |number: usize| data.be16((number - 35360) * 2);
        Ok(MRegisters {
            errors: r(35360)?,
            status: u32::from(r(35362)?) << 16 | u32::from(r(35361)?),
            os: [r(35364)?, r(35365)?],
            model: r(35366)?,
            scan: [r(35370)?, r(35371)?, r(35372)?],
        })
    }

    /// M1912 and M1913: machine stopped, outputs switched off.
    pub async fn stop_relays(&mut self) -> DriverResult<[bool; 2]> {
        let data = self.request(POINTS, STOP_RELAYS, 2).await?;
        Ok([self.point(data.u8_at(0)?)?, self.point(data.u8_at(1)?)?])
    }

    /// Reads inputs (`X`) or outputs (`Y`).
    pub async fn points(&mut self, letter: u8, first: u16, count: u16) -> DriverResult<Vec<bool>> {
        let mut all = Vec::with_capacity(count.into());
        while all.len() < usize::from(count) {
            let done = all.len() as u16;
            let n = (count - done).min(MAX_POINTS);
            let ask = match self.framing {
                Framing::Ascii => format!(
                    "{:02X}{}{:04}",
                    n % MAX_POINTS,
                    char::from(letter),
                    first + done
                )
                .into_bytes(),
                Framing::Binary => {
                    let [a, b] = (first + done).to_be_bytes();
                    vec![(n % MAX_POINTS) as u8, letter, a, b]
                }
            };
            for state in self.request(POINTS, &ask, n.into()).await? {
                all.push(self.point(state)?);
            }
        }
        Ok(all)
    }

    fn point(&mut self, state: u8) -> DriverResult<bool> {
        match (self.framing, state) {
            (Framing::Ascii, b'0') | (Framing::Binary, 0) => Ok(false),
            (Framing::Ascii, b'1') | (Framing::Binary, 1) => Ok(true),
            _ => {
                self.link = None;
                Err(DriverError::protocol(format!(
                    "0x{state:02X} is not the state of a point"
                )))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_single_stations_can_be_addressed() {
        for framing in [Framing::Ascii, Framing::Binary] {
            for station in 0..=255 {
                let single = station != 0 && station != 255;
                assert_eq!(allowed(framing, station, STATUS, &[]), single);
            }
        }
    }

    #[test]
    fn error_codes_become_the_right_errors() {
        use otc_core::ErrorKind::*;
        assert_eq!(check(0), Ok(()));
        for (code, kind) in [
            (0x2, Io),
            (0x4, Unsupported),
            (0x9, Unsupported),
            (0xA, Unsupported),
            (0x3, Protocol),
            (0x5, Protocol),
            (0xF, Protocol),
        ] {
            assert_eq!(check(code).unwrap_err().kind(), kind, "{code:X}");
        }
    }
}
