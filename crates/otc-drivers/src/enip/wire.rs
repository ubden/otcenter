//! EtherNet/IP frames over TCP, the CIP messages in them and PCCC inside CIP.

use otc_core::{DriverError, DriverResult, Endpoint};

use super::{
    change::Change,
    device::{CipIdentity, Family},
    permit::{self, LIST_IDENTITY, REGISTER, SEND, Scope, UNREGISTER},
    refusal,
};
use crate::net::{Bytes, TcpLink};

pub const PORT: u16 = 44818;

const HEADER: usize = 24;
/// Answers to messages without a connection stay far below this.
const MAX_DATA: usize = 4096;
/// The largest rack has 17 slots.
const MAX_SLOT: u8 = 16;

/// Get_Attributes_All of the Identity object.
const IDENTITY: [u8; 6] = [0x01, 2, 0x20, 1, 0x24, 1];
/// Attribute 8, State.
const STATE: [u8; 8] = [0x0E, 3, 0x20, 1, 0x24, 1, 0x30, 8];
/// Class AC, attributes 1, 2, 3, 4 and 10: they move when tags or data types change.
const TAG_CHANGES: [u8; 20] = [
    0x03, 3, 0x20, 0xAC, 0x25, 0, 1, 0, 5, 0, 1, 0, 2, 0, 3, 0, 4, 0, 0x0A, 0,
];
/// Number and size of the same attributes.
const TAG_CHANGE_SIZES: [(u16, usize); 5] = [(1, 2), (2, 2), (3, 4), (4, 4), (10, 4)];
/// Unconnected Send of the Connection Manager, valid for 5 seconds.
const ROUTE: [u8; 8] = [0x52, 2, 0x20, 6, 0x24, 1, 0x0A, 5];
const EXECUTE_PCCC: [u8; 6] = [0x4B, 2, 0x20, 0x67, 0x24, 1];
/// Length, vendor and serial number of the one who asks; the answer repeats them.
const REQUESTER: [u8; 7] = [7, 9, 0x10, 9, 0x10, 0x19, 0x71];
/// DINT in the answer to a tag read.
const DINT: [u8; 2] = [0xC4, 0];

/// Zero makes [`TcpLink`] give up on a stream that is not EtherNet/IP.
fn frame_len(buf: &[u8]) -> Option<usize> {
    let command = buf.le16(0).ok()?;
    let len = usize::from(buf.le16(2).ok()?);
    let valid = matches!(command, LIST_IDENTITY | REGISTER | SEND) && len <= MAX_DATA;
    Some(if valid { HEADER + len } else { 0 })
}

fn foreign() -> DriverError {
    DriverError::protocol("reply belongs to another request")
}

/// Success needs the right amount of data as well.
fn exactly(data: Vec<u8>, len: usize) -> DriverResult<Vec<u8>> {
    if data.len() == len {
        return Ok(data);
    }
    Err(DriverError::protocol(format!(
        "{} data bytes instead of {len}",
        data.len()
    )))
}

fn words(data: &[u8]) -> Vec<u16> {
    let pairs = data.as_chunks::<2>().0;
    pairs.iter().map(|w| u16::from_le_bytes(*w)).collect()
}

/// The question who is there, for everybody in a network at once. The zeros behind it let the
/// devices spread their answers over two seconds.
pub fn who_is_there() -> DriverResult<[u8; HEADER]> {
    let mut frame = [0; HEADER];
    frame[..2].copy_from_slice(&LIST_IDENTITY.to_le_bytes());
    let nobody = Scope {
        family: Family::Other,
        slot: 0,
        change: None,
        session: 0,
    };
    permit::frame(&frame, &nobody)?;
    Ok(frame)
}

/// What one of them answers.
pub fn introduced(datagram: &[u8]) -> DriverResult<CipIdentity> {
    match datagram.split_at_checked(HEADER) {
        Some((head, data)) if frame_len(head) == Some(datagram.len()) => {
            if head.le16(0)? != LIST_IDENTITY || head.le32(8)? != 0 {
                return Err(foreign());
            }
            CipIdentity::listed(data)
        }
        _ => Err(foreign()),
    }
}

pub struct EnipClient {
    /// Comes back only with a correct answer; everything else closes the connection.
    link: Option<TcpLink>,
    scope: Scope,
    /// Repeated by the device, so that a late answer is not taken for the present one.
    context: u32,
    transaction: u16,
}

impl EnipClient {
    /// Connects and asks who is there, which needs no session.
    pub async fn connect(ep: &Endpoint) -> DriverResult<(Self, CipIdentity)> {
        let slot: u8 = ep.number("slot", 0)?;
        if slot > MAX_SLOT {
            return Err(DriverError::Precondition(format!(
                "slot must be 0-{MAX_SLOT}"
            )));
        }
        let change = ep.options.get("change_value").map_or("", |v| v.as_str());
        let mut client = Self {
            scope: Scope {
                family: Family::Other,
                slot,
                change: Change::parse(change)?,
                session: 0,
            },
            link: Some(TcpLink::open(ep, PORT).await?),
            context: 0,
            transaction: 0,
        };
        let device = CipIdentity::listed(&client.exchange(LIST_IDENTITY, &[]).await?)?;
        client.scope.family = device.family();
        Ok((client, device))
    }

    /// Opens the session that every further message needs.
    pub async fn register(&mut self) -> DriverResult<()> {
        let version = self.exchange(REGISTER, &[1, 0, 0, 0]).await?;
        if self.scope.session == 0 || version != [1, 0, 0, 0] {
            return Err(DriverError::protocol("the device opened no session"));
        }
        Ok(())
    }

    /// Gives the session back and passes `result` on. After an answer that made no sense
    /// nothing more is sent; closing the connection ends the session as well.
    pub async fn finish<T>(mut self, result: DriverResult<T>) -> DriverResult<T> {
        if self.scope.session != 0 && !matches!(result, Err(DriverError::Protocol(_))) {
            let _ = self.exchange(UNREGISTER, &[]).await;
        }
        result
    }

    /// The only way out: nothing is sent that the allow-list has not seen.
    pub async fn exchange(&mut self, command: u16, data: &[u8]) -> DriverResult<Vec<u8>> {
        let mut sent = Vec::with_capacity(HEADER + data.len());
        sent.extend(command.to_le_bytes());
        sent.extend((data.len() as u16).to_le_bytes());
        sent.extend(self.scope.session.to_le_bytes());
        sent.extend([0; 8]);
        sent.extend(self.context.to_le_bytes());
        sent.extend([0; 4]);
        sent.extend(data);
        permit::frame(&sent, &self.scope)?;
        self.context = self.context.wrapping_add(1);

        let closed = || DriverError::protocol("the connection is closed after a wrong answer");
        let mut link = self.link.take().ok_or_else(closed)?;
        link.send(&sent).await?;
        if command == UNREGISTER {
            // The device closes the connection instead of answering.
            return Ok(vec![]);
        }
        let mut reply = link.receive(frame_len).await?;
        let (session, status) = (reply.le32(4)?, reply.le32(8)?);
        if reply.le16(0)? != command || reply.slice(12, 8)? != sent.slice(12, 8)? {
            return Err(foreign());
        }
        if command != REGISTER && session != self.scope.session {
            return Err(DriverError::protocol("reply belongs to another session"));
        }
        self.link = Some(link);
        if status != 0 {
            return Err(refusal::of_header(status));
        }
        if command == REGISTER {
            self.scope.session = session;
        }
        Ok(reply.split_off(HEADER))
    }

    /// Sends one CIP message to the device or, on Logix, to the slot of the controller.
    pub async fn message(&mut self, cip: &[u8]) -> DriverResult<CipReply> {
        let routed = self.scope.family == Family::Logix;
        let message = if routed {
            let len = (cip.len() as u16).to_le_bytes();
            [&ROUTE[..], &len, cip, &[1, 0, 1, self.scope.slot]].concat()
        } else {
            cip.to_vec()
        };
        let mut data = vec![0, 0, 0, 0, 5, 0, 2, 0, 0, 0, 0, 0, 0xB2, 0];
        data.extend((message.len() as u16).to_le_bytes());
        data.extend(message);
        let answer = self.exchange(SEND, &data).await?;

        // Two items: an empty address and the message.
        let head = [answer.slice(0, 4)?, answer.slice(6, 8)?].concat();
        let message = answer.slice(16, answer.le16(14)?.into())?;
        if head != [0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0xB2, 0] || 16 + message.len() != answer.len() {
            return Err(DriverError::protocol("reply carries no CIP message"));
        }
        CipReply::parse(message, cip.u8_at(0)?, routed)
    }

    /// Runs a PCCC command of the older controllers.
    pub async fn pccc(&mut self, command: u8, function: u8, data: &[u8]) -> DriverResult<Vec<u8>> {
        self.transaction = self.transaction.wrapping_add(1);
        let [t1, t2] = self.transaction.to_le_bytes();
        let ask = [&REQUESTER[..], &[command, 0, t1, t2, function], data].concat();
        let reply = self.message(&[&EXECUTE_PCCC[..], &ask].concat()).await?;
        open_pccc(&ask, &reply.accept()?)
    }

    pub(super) fn slot(&self) -> u8 {
        self.scope.slot
    }

    pub(super) fn change(&self) -> Option<Change> {
        self.scope.change.clone()
    }

    pub(super) async fn identity(&mut self) -> DriverResult<CipIdentity> {
        CipIdentity::parse(&self.message(&IDENTITY).await?.accept()?)
    }

    pub(super) async fn state(&mut self) -> DriverResult<u8> {
        exactly(self.message(&STATE).await?.accept()?, 1)?.u8_at(0)
    }

    /// The five values of class AC as text.
    pub(super) async fn tag_changes(&mut self) -> DriverResult<String> {
        let reply = self.message(&TAG_CHANGES).await?;
        match reply.status {
            // 0A: an attribute is missing; each has a status of its own.
            0 | 0x0A => tag_changes(&reply.data),
            0x05 => Err(DriverError::Precondition(
                "a program is being downloaded".into(),
            )),
            0x10 => Err(DriverError::Protected(
                "the controller is locked with a password (CPU Lock)".into(),
            )),
            _ => Err(refusal::of_cip(reply.status, reply.extended)),
        }
    }

    /// The two DINTs of the tag that the person has named.
    pub(super) async fn tag(&mut self, name: &str) -> DriverResult<[u32; 2]> {
        let fill = name.len() % 2;
        let path = 2 + name.len() + fill;
        let mut ask = vec![0x4C, (path / 2) as u8, 0x91, name.len() as u8];
        ask.extend(name.as_bytes());
        ask.extend(&[0][..fill]);
        ask.extend([2, 0]);
        let reply = self.message(&ask).await?;
        if matches!(reply.status, 0x04 | 0x05) {
            return Err(DriverError::Precondition(format!(
                "tag {name} does not exist or is closed to external access"
            )));
        }
        let other_type = || DriverError::Precondition(format!("tag {name} is not of type DINT[2]"));
        // The tag ends before the second element.
        if (reply.status, reply.extended) == (0xFF, 0x2105) {
            return Err(other_type());
        }
        let data = reply.accept()?;
        if data.slice(0, 2)? != DINT {
            return Err(other_type());
        }
        let data = exactly(data, 10)?;
        Ok([data.le32(2)?, data.le32(6)?])
    }

    /// PCCC "diagnostic status", the one command all older controllers know.
    pub(super) async fn diagnosis(&mut self) -> DriverResult<Vec<u8>> {
        self.pccc(0x06, 0x03, &[]).await
    }

    /// S:0 to S:15 of an SLC 500 or MicroLogix.
    pub(super) async fn slc_status(&mut self) -> DriverResult<Vec<u16>> {
        let data = self.pccc(0x0F, 0xA2, &[32, 2, 0x84, 0, 0]).await?;
        Ok(words(&exactly(data, 32)?))
    }

    /// One word of an integer file.
    pub(super) async fn integer(&mut self, file: u8, element: u8) -> DriverResult<u16> {
        // 255 announces that the number follows in two bytes.
        let number = |n: u8| if n == 0xFF { vec![0xFF, n, 0] } else { vec![n] };
        let place = [&[2][..], &number(file), &[0x89], &number(element), &[0]].concat();
        exactly(self.pccc(0x0F, 0xA2, &place).await?, 2)?.le16(0)
    }

    /// Words of the status file of a PLC-5.
    pub(super) async fn plc5_status(&mut self, first: u8, count: u8) -> DriverResult<Vec<u16>> {
        let ask = [0, 0, count, 0, 6, 2, first, count * 2];
        let data = self.pccc(0x0F, 0x01, &ask).await?;
        Ok(words(&exactly(data, usize::from(count) * 2)?))
    }
}

pub struct CipReply {
    pub status: u8,
    /// First word of the additional status, 0 when there is none.
    pub extended: u16,
    pub data: Vec<u8>,
}

impl CipReply {
    fn parse(d: &[u8], service: u8, routed: bool) -> DriverResult<Self> {
        let expected = service | 0x80;
        let answered = d.u8_at(0)?;
        let relayed = routed && answered == ROUTE[0] | 0x80;
        if answered != expected && !relayed || d.u8_at(1)? != 0 {
            return Err(foreign());
        }
        let (status, more) = (d.u8_at(2)?, d.slice(4, usize::from(d.u8_at(3)?) * 2)?);
        let data = &d[4 + more.len()..];
        // Some modules wrap the whole answer of the controller, others only put their own
        // service code on it.
        if relayed && status == 0 && data.starts_with(&[expected, 0]) {
            return Self::parse(data, service, false);
        }
        Ok(Self {
            status,
            extended: more.le16(0).unwrap_or(0),
            data: data.to_vec(),
        })
    }

    pub fn accept(self) -> DriverResult<Vec<u8>> {
        match self.status {
            0 => Ok(self.data),
            status => Err(refusal::of_cip(status, self.extended)),
        }
    }
}

/// Checks that `reply` answers `ask`; both start with the requester.
fn open_pccc(ask: &[u8], reply: &[u8]) -> DriverResult<Vec<u8>> {
    let same = reply.slice(0, 7)? == ask.slice(0, 7)?
        && reply.u8_at(7)? == ask.u8_at(7)? | 0x40
        && reply.slice(9, 2)? == ask.slice(9, 2)?;
    if !same {
        return Err(foreign());
    }
    match reply.u8_at(8)? {
        0 => Ok(reply[11..].to_vec()),
        0xF0 => Err(refusal::of_pccc(0xF0, Some(reply.u8_at(11)?))),
        status => Err(refusal::of_pccc(status, None)),
    }
}

/// The manual prints a count of 2 in front of five records, so the count is not used.
fn tag_changes(data: &[u8]) -> DriverResult<String> {
    data.le16(0)?;
    let mut rest = &data[2..];
    let mut values: Vec<String> = Vec::new();
    for (number, size) in TAG_CHANGE_SIZES {
        if rest.is_empty() || rest.le16(2)? != 0 {
            return Err(DriverError::Unsupported(
                "the controller does not give all five change values".into(),
            ));
        }
        if rest.le16(0)? != number {
            return Err(foreign());
        }
        let value = rest.slice(4, size)?;
        values.push(value.iter().rev().map(|b| format!("{b:02X}")).collect());
        rest = &rest[4 + size..];
    }
    if !rest.is_empty() {
        return Err(DriverError::protocol("more change values than asked for"));
    }
    Ok(values.join("-"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Recorded between a Logix and a PLC-5: ten words of N7, asked with a command that
    /// this driver does not have.
    #[test]
    fn a_recorded_pccc_answer_is_opened() {
        let ask = [7, 1, 0, 0xF2, 0x0C, 2, 0, 0x0F, 0, 0x4C, 9, 0x68];
        let mut reply = vec![0xCB, 0, 0, 0, 7, 1, 0, 0xF2, 0x0C, 2, 0, 0x4F, 0, 0x4C, 9];
        let data = [0x99, 9, 0x15, 0x42, 0x55, 0x55, 0xAA, 0xAA];
        reply.extend(data);
        reply.resize(39, 0);
        let pccc = CipReply::parse(&reply, 0x4B, false).unwrap().accept();
        let words = open_pccc(&ask, &pccc.unwrap()).unwrap();
        assert_eq!((words.len(), &words[..8]), (24, &data[..]));
    }
}
