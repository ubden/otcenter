//! One connection to a device. [`Link::send`] is the only way onto the wire.
//!
//! With a key everything travels in frames sealed by the Noise protocol; without one the
//! device speaks openly. The driver never changes from one to the other by itself.

use std::time::Duration;

use base64::{Engine, prelude::BASE64_STANDARD};
use otc_core::{DriverError, DriverResult, Endpoint};
use snow::TransportState;
use tokio::time::timeout;

use super::{
    permit::{self, DISCONNECT, DISCONNECT_ANSWER, GREETING, HELLO, PING, PING_ANSWER},
    proto::{Message, put_varint, varint},
};
use crate::{
    boards::{
        sign_in::{Account, Attempt},
        text::clean,
    },
    net::TcpLink,
};

pub const PORT: u16 = 6053;
const NOISE: &str = "Noise_NNpsk0_25519_ChaChaPoly_SHA256";
/// These words and the content of the first frame, which is empty.
const PROLOGUE: &[u8] = b"NoiseAPIInit\0\0";
/// Refusals are given in words. This one means that the keys differ.
const WRONG_KEY: &str = "Handshake MAC failure";
/// Seal of a frame, and room for the largest one the format allows.
const MAC: usize = 16;
const MAX_FRAME: usize = 1 << 16;
/// So many frames nobody asked for may arrive in a row.
const MAX_ASIDE: usize = 64;
/// A device that does not say goodbye does not have to be waited for.
const GOODBYE: Duration = Duration::from_millis(300);

pub struct Frame {
    pub kind: u16,
    pub data: Vec<u8>,
}

enum Codec {
    Open,
    Sealed(Box<TransportState>),
}

pub struct Link {
    tcp: TcpLink,
    codec: Codec,
    /// For one answer, together with everything that comes before it.
    wait: Duration,
}

/// The key as the text that stands in the configuration of the device.
fn key_text(ep: &Endpoint) -> Option<&str> {
    let password = ep.credentials.as_ref().map(|c| c.password.trim());
    password.filter(|p| !p.is_empty())
}

fn key_of(text: &str) -> DriverResult<[u8; 32]> {
    let key: Option<[u8; 32]> = BASE64_STANDARD
        .decode(text)
        .ok()
        .and_then(|k| k.try_into().ok());
    // A device that waits for its first key takes one of zeros from anybody.
    key.filter(|k| *k != [0; 32]).ok_or_else(|| {
        DriverError::Precondition(
            "the password is no key of ESPHome; enter the 44 characters after api: encryption: key:"
                .into(),
        )
    })
}

/// The memory of refused keys, or `None` without a key.
pub fn account(ep: &Endpoint) -> Option<Account> {
    let place = format!("esphome://{}:{}", ep.host, ep.port.unwrap_or(PORT));
    key_text(ep).map(|key| Account::of(&place, "", key))
}

impl Link {
    pub async fn open(ep: &Endpoint) -> DriverResult<Self> {
        let (tcp, codec) = match (key_text(ep), account(ep)) {
            (Some(key), Some(account)) => {
                let key = key_of(key)?;
                let attempt = account.attempt().await?;
                let mut tcp = TcpLink::open(ep, PORT).await?;
                let state = seal(&mut tcp, &key, attempt).await?;
                (tcp, Codec::Sealed(Box::new(state)))
            }
            _ => (TcpLink::open(ep, PORT).await?, Codec::Open),
        };
        let mut link = Self {
            tcp,
            codec,
            wait: ep.timeout,
        };
        link.send(HELLO, GREETING).await?;
        if !link.is_sealed() {
            // A device with a key answers in the other format, whose frames begin with 1.
            let first = |buf: &[u8]| match buf.first()? {
                0 => open_len(buf),
                1 => Some(1),
                _ => Some(0),
            };
            let frame = link.tcp.receive(first).await?;
            if frame == [1] {
                return Err(DriverError::Auth);
            }
            link.greeted(&open_frame(&frame)?)?;
        } else {
            let frame = link.receive().await?;
            link.greeted(&frame)?;
        }
        Ok(link)
    }

    fn greeted(&self, frame: &Frame) -> DriverResult<()> {
        if frame.kind != HELLO + 1 {
            return Err(DriverError::protocol("this is not the API of ESPHome"));
        }
        match Message::parse(&frame.data)?.number(1) {
            1 => Ok(()),
            other => Err(DriverError::Unsupported(format!(
                "version {other} of the ESPHome API"
            ))),
        }
    }

    pub fn is_sealed(&self) -> bool {
        matches!(self.codec, Codec::Sealed(_))
    }

    /// Everything that is not on the allow-list is `Blocked` before a byte leaves.
    pub async fn send(&mut self, kind: u16, data: &[u8]) -> DriverResult<()> {
        permit::check(kind, data)?;
        let frame = match &mut self.codec {
            Codec::Open => {
                let mut frame = vec![0];
                put_varint(&mut frame, data.len() as u64);
                put_varint(&mut frame, u64::from(kind));
                frame.extend(data);
                frame
            }
            Codec::Sealed(state) => {
                let len = u16::try_from(data.len())
                    .map_err(|_| DriverError::Io("message too long".into()))?;
                let mut plain = Vec::with_capacity(4 + data.len());
                plain.extend(kind.to_be_bytes());
                plain.extend(len.to_be_bytes());
                plain.extend(data);
                let mut sealed = vec![0; plain.len() + MAC];
                let n = state
                    .write_message(&plain, &mut sealed)
                    .map_err(|e| DriverError::Io(format!("Noise: {e}")))?;
                sealed_frame(&sealed[..n])?
            }
        };
        self.tcp.send(&frame).await
    }

    /// The next message. Questions of the device are dealt with here: a ping is answered,
    /// the wish for the time of day is not.
    pub async fn receive(&mut self) -> DriverResult<Frame> {
        timeout(self.wait, self.next())
            .await
            .map_err(|_| DriverError::Timeout)?
    }

    async fn next(&mut self) -> DriverResult<Frame> {
        for _ in 0..MAX_ASIDE {
            let frame = self.frame().await?;
            match frame.kind {
                PING => self.send(PING_ANSWER, &[]).await?,
                DISCONNECT => {
                    self.send(DISCONNECT_ANSWER, &[]).await?;
                    return Err(DriverError::Unreachable(
                        "the device ended the connection".into(),
                    ));
                }
                PING_ANSWER | TIME_QUESTION => {}
                _ => return Ok(frame),
            }
        }
        Err(DriverError::protocol(
            "the device does not get to the point",
        ))
    }

    async fn frame(&mut self) -> DriverResult<Frame> {
        match &mut self.codec {
            Codec::Open => open_frame(&self.tcp.receive(open_len).await?),
            Codec::Sealed(state) => {
                let frame = self.tcp.receive(sealed_len).await?;
                let mut plain = vec![0; frame.len()];
                let n = state
                    .read_message(&frame[3..], &mut plain)
                    .map_err(|_| DriverError::protocol("a frame with a broken seal"))?;
                plain.truncate(n);
                let [a, b, c, d, data @ ..] = &plain[..] else {
                    return Err(DriverError::protocol("a frame without content"));
                };
                let len = usize::from(u16::from_be_bytes([*c, *d]));
                let data = data
                    .get(..len)
                    .ok_or_else(|| DriverError::protocol("a frame that was cut short"))?;
                Ok(Frame {
                    kind: u16::from_be_bytes([*a, *b]),
                    data: data.to_vec(),
                })
            }
        }
    }

    /// Says goodbye, so that the device frees the connection at once: it has only a few.
    pub async fn close(mut self) {
        if self.send(DISCONNECT, &[]).await.is_ok() {
            let answer = async {
                while self
                    .frame()
                    .await
                    .is_ok_and(|f| f.kind != DISCONNECT_ANSWER)
                {}
            };
            let _ = timeout(GOODBYE, answer).await;
        }
    }
}

/// `GetTimeRequest`: the device asks its visitors for the time of day.
const TIME_QUESTION: u16 = 36;

/// Agrees with the device on the keys of this connection.
async fn seal(tcp: &mut TcpLink, key: &[u8; 32], attempt: Attempt) -> DriverResult<TransportState> {
    let noise = |e: snow::Error| DriverError::Io(format!("Noise: {e}"));
    tcp.send(&[1, 0, 0]).await?;
    let first = |buf: &[u8]| match buf.first()? {
        1 => sealed_len(buf),
        _ => Some(1),
    };
    let hello = tcp.receive(first).await?;
    match hello[..] {
        [0] => {
            return Err(DriverError::Precondition(
                "the device speaks without encryption although a key is entered here; \
                 install its program again with the key, or remove the key here"
                    .into(),
            ));
        }
        [1, _, _, 1, ..] => {}
        _ => return Err(DriverError::protocol("this is not the API of ESPHome")),
    }
    let pattern = NOISE.parse().map_err(noise)?;
    let mut state = snow::Builder::new(pattern)
        .prologue(PROLOGUE)
        .and_then(|b| b.psk(0, key))
        .and_then(|b| b.build_initiator())
        .map_err(noise)?;
    let mut message = [0u8; 128];
    let n = state.write_message(&[], &mut message).map_err(noise)?;
    tcp.send(&sealed_frame(&[&[0], &message[..n]].concat())?)
        .await?;
    let answer = tcp.receive(sealed_len).await?;
    match answer.get(3..) {
        Some([0, proof @ ..]) => {
            let mut nothing = vec![0; proof.len()];
            state.read_message(proof, &mut nothing).map_err(|_| {
                DriverError::protocol("the device cannot prove that it has the same key")
            })?;
        }
        Some([_, reason @ ..]) => {
            let reason = clean(&String::from_utf8_lossy(reason), 60);
            return Err(match reason == WRONG_KEY {
                true => attempt.refused().await,
                false => DriverError::protocol(format!(
                    "the device ended the encrypted greeting: {reason}"
                )),
            });
        }
        _ => return Err(DriverError::protocol("an empty greeting")),
    }
    attempt.accepted().await;
    state.into_transport_mode().map_err(noise)
}

fn sealed_frame(body: &[u8]) -> DriverResult<Vec<u8>> {
    let len = u16::try_from(body.len()).map_err(|_| DriverError::Io("message too long".into()))?;
    let mut frame = vec![1];
    frame.extend(len.to_be_bytes());
    frame.extend(body);
    Ok(frame)
}

fn sealed_len(buf: &[u8]) -> Option<usize> {
    match buf {
        [1, a, b, ..] => Some(3 + usize::from(u16::from_be_bytes([*a, *b]))),
        [1, ..] | [] => None,
        // Zero is reported as impossible.
        _ => Some(0),
    }
}

fn open_len(buf: &[u8]) -> Option<usize> {
    let (marker, rest) = buf.split_first()?;
    if *marker != 0 {
        return Some(0);
    }
    // Lengths and types have three bytes at most, as in the device itself.
    let next = |rest: &[u8]| match varint(&rest[..rest.len().min(3)]) {
        None if rest.len() >= 3 => Some(None),
        None => None,
        found => Some(found),
    };
    let Some((size, a)) = next(rest)? else {
        return Some(0);
    };
    let Some((_, b)) = next(&rest[a..])? else {
        return Some(0);
    };
    let size = usize::try_from(size).ok().filter(|s| *s <= MAX_FRAME);
    Some(size.map_or(0, |size| 1 + a + b + size))
}

fn open_frame(frame: &[u8]) -> DriverResult<Frame> {
    let short = || DriverError::protocol("a frame that was cut short");
    let rest = frame.get(1..).ok_or_else(short)?;
    let (_, a) = varint(rest).ok_or_else(short)?;
    let (kind, b) = varint(&rest[a..]).ok_or_else(short)?;
    Ok(Frame {
        kind: u16::try_from(kind).map_err(|_| DriverError::protocol("an unknown message"))?,
        data: rest[a + b..].to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_real_key_is_taken() {
        assert!(key_of(&BASE64_STANDARD.encode([7; 32])).is_ok());
        for wrong in [
            BASE64_STANDARD.encode([0; 32]),
            BASE64_STANDARD.encode([7; 31]),
            "geheim".into(),
            "=".repeat(44),
        ] {
            let error = key_of(&wrong).unwrap_err();
            assert!(matches!(error, DriverError::Precondition(_)));
            assert!(!error.to_string().contains(&wrong), "{error}");
        }
    }

    #[test]
    fn lengths_are_known_as_soon_as_the_head_is_there() {
        assert_eq!(open_len(&[0]), None);
        assert_eq!(open_len(&[0, 0x80]), None);
        assert_eq!(open_len(&[0, 2]), None);
        assert_eq!(open_len(&[0, 2, 9]), Some(5));
        assert_eq!(open_len(&[0, 0x80, 1, 9]), Some(4 + 128));
        assert_eq!(open_len(&[0, 0xff, 0xff, 0xff, 9]), Some(0));
        assert_eq!(open_len(&[0, 0xff, 0xff, 0x7f, 9]), Some(0));
        assert_eq!(open_len(b"SSH-2.0"), Some(0));
        assert_eq!(sealed_len(&[1, 1]), None);
        assert_eq!(sealed_len(&[1, 1, 2]), Some(3 + 258));
        assert_eq!(sealed_len(b"HTTP/1.1"), Some(0));
    }
}
