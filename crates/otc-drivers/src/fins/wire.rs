//! FINS frames over UDP and TCP.

use std::{
    net::{IpAddr, SocketAddr},
    time::Duration,
};

use otc_core::{DriverError, DriverResult, Endpoint};
use tokio::{net::UdpSocket, time::sleep};

use super::permit::{self, *};
use crate::net::{Bytes, TcpLink, UdpLink, resolve, text};

pub const PORT: u16 = 9600;

/// Wait before asking a CPU again that is busy with the requests of others.
const BUSY: Duration = Duration::from_millis(100);
/// Largest value of the FINS/TCP length field.
const MAX_TCP_LENGTH: usize = 0x7E4;
const TCP_PROBE: u32 = 6;

enum Link {
    Udp(UdpLink),
    Tcp(TcpLink),
}

impl Link {
    /// The only way out: nothing is sent that the allow-list has not seen.
    async fn exchange(&mut self, packet: &[u8]) -> DriverResult<Vec<u8>> {
        match self {
            Self::Udp(link) => {
                permit::frame(packet)?;
                // Late answers to an earlier request carry another sequence number.
                link.exchange(packet, |r| r.get(9..12) == packet.get(9..12))
                    .await
            }
            Self::Tcp(link) => {
                permit::tcp_packet(packet)?;
                link.send(packet).await?;
                // The PLC may ask in between whether the connection is still alive.
                for _ in 0..4 {
                    let reply = link.receive(tcp_len).await?;
                    tcp_error(reply.be32(12)?)?;
                    if reply.be32(8)? != TCP_PROBE {
                        return Ok(reply);
                    }
                }
                Err(DriverError::protocol(
                    "connection checks instead of a reply",
                ))
            }
        }
    }
}

/// Zero makes [`TcpLink`] give up on a stream that is not FINS/TCP.
fn tcp_len(buf: &[u8]) -> Option<usize> {
    let head = buf.get(..8)?;
    let len = head.be32(4).ok()? as usize;
    let valid = head.starts_with(b"FINS") && (8..=MAX_TCP_LENGTH).contains(&len);
    Some(if valid { len + 8 } else { 0 })
}

fn tcp_error(code: u32) -> DriverResult<()> {
    match code {
        0 => Ok(()),
        0x20 => Err(DriverError::Unreachable(
            "all FINS/TCP connections of the PLC are in use".into(),
        )),
        0x21 | 0x25 => Err(DriverError::Unreachable(
            "the PLC has no free FINS node number".into(),
        )),
        0x22 => Err(DriverError::Precondition(
            "the PLC does not accept connections from this IP address".into(),
        )),
        _ => Err(DriverError::protocol(format!(
            "FINS/TCP error 0x{code:02X}"
        ))),
    }
}

/// MRES and SRES without the flags: a CPU with an empty battery answers every
/// successful request with 0040.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct EndCode(u16);

impl EndCode {
    fn is_busy(self) -> bool {
        matches!(self.0, 0x0204 | 0x2605)
    }

    /// Protection is a status of its own, never a reason to try harder.
    fn check(self, command: Command) -> DriverResult<()> {
        let code = format!("{command:?}, end code {:04X}", self.0);
        Err(match self.0 {
            0 => return Ok(()),
            0x2002 | 0x2604 => DriverError::Protected(format!("read protection is set ({code})")),
            0x0401 | 0x0402 => DriverError::Unsupported(format!("FINS command {code}")),
            0x1101 | 0x1103 | 0x1104 | 0x1108 if matches!(command, MEMORY | PARAMETERS | UNITS) => {
                DriverError::Unsupported(format!("address not in this CPU ({code})"))
            }
            0x2003..=0x2007 | 0x2301..=0x2303 => {
                DriverError::Unsupported(format!("not present in this CPU ({code})"))
            }
            0x2201..=0x2208 => {
                DriverError::Precondition(format!("not possible in this mode ({code})"))
            }
            0x3001 => {
                DriverError::Precondition(format!("another device holds the access right ({code})"))
            }
            _ => DriverError::Io(format!("CPU refused FINS command {code}")),
        })
    }
}

fn frame(node: u8, own_node: u8, sid: u8, command: Command, data: &[u8]) -> Vec<u8> {
    let header = [0x80, 0, 2, 0, node, 0, 0, own_node, 0, sid];
    [&header[..], &[command.0, command.1], data].concat()
}

/// Checks that `reply` answers `sent` and splits it into end code and data.
fn open_reply(sent: &[u8], reply: &[u8]) -> DriverResult<(EndCode, Vec<u8>)> {
    let (main, sub) = (reply.u8_at(12)?, reply.u8_at(13)?);
    if reply.u8_at(0)? & 0x40 == 0 {
        return Err(DriverError::protocol("not a FINS response"));
    }
    if reply.slice(9, 3)? != sent.slice(9, 3)? {
        return Err(DriverError::protocol("reply belongs to another request"));
    }
    // Node 0 means "the connected one"; the reply then names the real number.
    let same_node = |a: u8, b: u8| a == b || a == 0 || b == 0;
    let source_fits = same_node(reply.u8_at(7)?, sent.u8_at(4)?) && reply.u8_at(8)? == 0;
    if !source_fits || !same_node(reply.u8_at(4)?, sent.u8_at(7)?) {
        return Err(DriverError::protocol(format!(
            "reply comes from node {} unit {}",
            reply.u8_at(7)?,
            reply.u8_at(8)?
        )));
    }
    if main & 0x80 != 0 {
        return Err(DriverError::Io(format!(
            "relay error {:02X}{sub:02X} in network {} at node {}",
            main,
            reply.u8_at(14)?,
            reply.u8_at(15)?
        )));
    }
    let code = EndCode(u16::from_be_bytes([main, sub & 0x3F]));
    Ok((code, reply[14..].to_vec()))
}

/// An NJ answers "normal" to some commands that it does not carry out, so success
/// needs the right amount of data as well.
fn exactly(data: Vec<u8>, len: usize) -> DriverResult<Vec<u8>> {
    if data.len() == len {
        return Ok(data);
    }
    Err(DriverError::protocol(format!(
        "{} data bytes instead of {len}",
        data.len()
    )))
}

/// One word of the CIO area: which bits are forced, and the bits themselves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IoWord {
    pub forced: u16,
    pub value: u16,
}

pub struct FinsClient {
    link: Link,
    node: u8,
    own_node: u8,
    sid: u8,
}

impl FinsClient {
    pub async fn connect(ep: &Endpoint) -> DriverResult<Self> {
        let transport = ep.options.get("transport").map_or("", |t| t.trim());
        match transport.to_ascii_lowercase().as_str() {
            "" | "udp" => Self::over_udp(ep).await,
            "tcp" => Self::over_tcp(ep).await,
            other => Err(DriverError::Precondition(format!(
                "option transport: '{other}' is neither udp nor tcp"
            ))),
        }
    }

    async fn over_udp(ep: &Endpoint) -> DriverResult<Self> {
        let node: u8 = ep.number("node", 0)?;
        let own_node = own_node(resolve(ep, PORT).await?).await?;
        if node == 0xFF || matches!(own_node, 0 | 0xFF) {
            return Err(DriverError::Precondition(format!(
                "node numbers go from 1 to 254; PLC {node}, this computer {own_node}"
            )));
        }
        Ok(Self {
            link: Link::Udp(UdpLink::open(ep, PORT).await?),
            node,
            own_node,
            sid: 0,
        })
    }

    async fn over_tcp(ep: &Endpoint) -> DriverResult<Self> {
        let mut link = Link::Tcp(TcpLink::open(ep, PORT).await?);
        let reply = link.exchange(&NODE_REQUEST).await?;
        let (own_node, node) = (reply.be32(16)?, reply.be32(20)?);
        let valid = |n: u32| u8::try_from(n).ok().filter(|n| !matches!(n, 0 | 0xFF));
        match (valid(node), valid(own_node)) {
            (Some(node), Some(own_node)) if reply.be32(8)? == 1 && reply.len() == 24 => Ok(Self {
                link,
                node,
                own_node,
                sid: 0,
            }),
            _ => Err(DriverError::protocol("no node numbers from the PLC")),
        }
    }

    /// Sends one command if the allow-list has it in exactly this form.
    pub async fn request(&mut self, command: Command, data: &[u8]) -> DriverResult<Vec<u8>> {
        let mut again = 2;
        loop {
            let (code, reply) = self.once(command, data).await?;
            if again == 0 || !code.is_busy() {
                return code.check(command).map(|()| reply);
            }
            again -= 1;
            sleep(BUSY).await;
        }
    }

    async fn once(&mut self, command: Command, data: &[u8]) -> DriverResult<(EndCode, Vec<u8>)> {
        self.sid = self.sid.wrapping_add(1);
        let sent = frame(self.node, self.own_node, self.sid, command, data);
        if let Link::Udp(_) = self.link {
            return open_reply(&sent, &self.link.exchange(&sent).await?);
        }
        let packet = [&tcp_header(sent.len())[..], &sent].concat();
        let reply = self.link.exchange(&packet).await?;
        if reply.be32(8)? != 2 {
            return Err(DriverError::protocol("FINS/TCP packet without a frame"));
        }
        open_reply(&sent, &reply[16..])
    }

    pub(super) async fn cpu_data(&mut self) -> DriverResult<Vec<u8>> {
        exactly(self.request(CPU_DATA, &[0]).await?, 92)
    }

    pub(super) async fn status(&mut self) -> DriverResult<Vec<u8>> {
        exactly(self.request(STATUS, &[]).await?, 26)
    }

    /// Average, longest and shortest cycle in units of 0.1 ms.
    pub(super) async fn cycle_time(&mut self) -> DriverResult<[u32; 3]> {
        let d = exactly(self.request(CYCLE_TIME, &[1]).await?, 12)?;
        Ok([d.be32(0)?, d.be32(4)?, d.be32(8)?])
    }

    /// Unit address and model of everything on the CPU bus.
    pub(super) async fn units(&mut self) -> DriverResult<Vec<(u8, String)>> {
        let mut units = Vec::new();
        let mut from = 0u8;
        loop {
            let d = self.request(UNITS, &[from, 25]).await?;
            let count = usize::from(d.u8_at(0)? & 0x7F);
            let list = exactly(d[1..].to_vec(), count * 21)?;
            let list = list.as_chunks::<21>().0;
            for unit in list {
                if unit[0] < from {
                    return Err(DriverError::protocol("list of units starts over"));
                }
                units.extend(text(&unit[1..]).map(|model| (unit[0], model)));
            }
            let next = list.last().and_then(|unit| unit[0].checked_add(1));
            match next {
                Some(next) if d[0] & 0x80 == 0 => from = next,
                _ => return Ok(units),
            }
        }
    }

    async fn memory(&mut self, area: u8, start: u16, count: u16) -> DriverResult<Vec<u8>> {
        let ([s1, s2], [n1, n2]) = (start.to_be_bytes(), count.to_be_bytes());
        self.request(MEMORY, &[area, s1, s2, 0, n1, n2]).await
    }

    pub(super) async fn change_dates(&mut self) -> DriverResult<Vec<u8>> {
        let (start, count) = CHANGE_DATES;
        let data = self.memory(AUXILIARY, start, count).await?;
        exactly(data, usize::from(count) * 2)
    }

    pub(super) async fn io_words(&mut self, start: u16, count: u16) -> DriverResult<Vec<IoWord>> {
        let mut words = Vec::with_capacity(count.into());
        for first in (start..start + count).step_by(MAX_IO_WORDS.into()) {
            let part = (start + count - first).min(MAX_IO_WORDS);
            let data = self.memory(CIO_FORCED, first, part).await?;
            let data = exactly(data, usize::from(part) * 4)?;
            for w in data.as_chunks::<4>().0 {
                words.push(IoWord {
                    forced: w.be16(0)?,
                    value: w.be16(2)?,
                });
            }
        }
        Ok(words)
    }

    /// Words of a parameter area, and whether the last word of the area is among them.
    pub(super) async fn parameters(
        &mut self,
        area: u16,
        start: u16,
        count: u16,
    ) -> DriverResult<(Vec<u8>, bool)> {
        let ([s1, s2], [n1, n2]) = (start.to_be_bytes(), count.to_be_bytes());
        let [a1, a2] = area.to_be_bytes();
        let d = self.request(PARAMETERS, &[a1, a2, s1, s2, n1, n2]).await?;
        let found = d.be16(4)?;
        if d.slice(0, 4)? != [a1, a2, s1, s2] || found & 0x7FFF != count {
            return Err(DriverError::protocol("reply shows another parameter block"));
        }
        let words = exactly(d[6..].to_vec(), usize::from(count) * 2)?;
        Ok((words, found & 0x8000 != 0))
    }

    /// Up to 992 bytes of the program, and whether they reach the end of the program.
    /// Only the last block may be shorter than asked for.
    pub(super) async fn program(&mut self, start: u32) -> DriverResult<(Vec<u8>, bool)> {
        let place = [&[0xFF, 0xFF][..], &start.to_be_bytes()].concat();
        let ask = [&place[..], &MAX_PROGRAM_BYTES.to_be_bytes()].concat();
        let d = self.request(PROGRAM, &ask).await?;
        let (count, last) = (d.be16(6)? & 0x7FFF, d.be16(6)? & 0x8000 != 0);
        let short = count < MAX_PROGRAM_BYTES && !last;
        if d.slice(0, 6)? != place || short || count == 0 || count > MAX_PROGRAM_BYTES {
            return Err(DriverError::protocol("reply shows another program block"));
        }
        Ok((exactly(d[8..].to_vec(), count.into())?, last))
    }
}

/// By convention the node number is the last part of the IP address. Connecting a UDP
/// socket only looks up the route and sends nothing.
async fn own_node(plc: SocketAddr) -> DriverResult<u8> {
    if !plc.is_ipv4() {
        return Err(DriverError::Precondition(
            "FINS needs an IPv4 address".into(),
        ));
    }
    let socket = UdpSocket::bind("0.0.0.0:0").await?;
    socket.connect(plc).await?;
    match socket.local_addr()?.ip() {
        IpAddr::V4(ip) => Ok(ip.octets()[3]),
        IpAddr::V6(_) => Err(DriverError::Precondition(
            "FINS needs an IPv4 address".into(),
        )),
    }
}
