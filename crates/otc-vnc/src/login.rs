//! The client side of the RFB handshake (RFC 6143, section 7.1 to 7.3), as far as panels need it.

use std::time::Duration;

use des::{
    Des,
    cipher::{BlockCipherEncrypt, KeyInit},
};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
    net::TcpStream,
    time::timeout,
};

use crate::VncError;

const NONE: u32 = 1;
const PASSWORD: u32 = 2;
/// TightVNC and the servers derived from it, among them the ones in Siemens panels.
const TIGHT: u32 = 16;
/// Longer texts are not reasons or names but a sign that the stream is something else.
const TEXT_LIMIT: u32 = 4096;

#[derive(Debug, Clone)]
pub struct Target {
    pub host: String,
    pub port: u16,
    pub password: Option<String>,
    /// For the connection, and again for the login.
    pub timeout: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScreenInfo {
    pub width: u16,
    pub height: u16,
    pub pixel_format: [u8; 16],
    pub name: String,
    /// The panel lets anybody in without a password.
    pub open: bool,
}

impl ScreenInfo {
    /// The message that tells a client about the screen.
    pub fn server_init(&self) -> Vec<u8> {
        let mut m = Vec::with_capacity(24 + self.name.len());
        m.extend(self.width.to_be_bytes());
        m.extend(self.height.to_be_bytes());
        m.extend(self.pixel_format);
        m.extend((self.name.len() as u32).to_be_bytes());
        m.extend(self.name.as_bytes());
        m
    }
}

pub async fn connect(target: &Target) -> Result<(TcpStream, ScreenInfo), VncError> {
    let opening = TcpStream::connect((target.host.as_str(), target.port));
    let mut stream = timeout(target.timeout, opening)
        .await
        .unwrap_or_else(|_| Err(std::io::ErrorKind::TimedOut.into()))
        .map_err(VncError::Unreachable)?;
    let _ = stream.set_nodelay(true);
    let info = timeout(
        target.timeout,
        login(&mut stream, target.password.as_deref()),
    )
    .await
    .map_err(|_| VncError::Timeout)??;
    Ok((stream, info))
}

async fn text<S: AsyncRead + Unpin>(s: &mut S) -> Result<String, VncError> {
    let len = s.read_u32().await?;
    if len > TEXT_LIMIT {
        return Err(VncError::NotVnc("a text is too long".into()));
    }
    let mut raw = vec![0; len as usize];
    s.read_exact(&mut raw).await?;
    Ok(String::from_utf8_lossy(&raw)
        .trim_matches('\0')
        .trim()
        .to_string())
}

/// Logs in and asks for a shared session, so that others who are watching stay connected.
pub async fn login<S: AsyncRead + AsyncWrite + Unpin>(
    s: &mut S,
    password: Option<&str>,
) -> Result<ScreenInfo, VncError> {
    let password = password.filter(|p| !p.is_empty());
    let mut hello = [0; 12];
    s.read_exact(&mut hello).await?;
    let version = std::str::from_utf8(&hello)
        .ok()
        .and_then(|v| v.strip_prefix("RFB ")?.strip_suffix('\n'))
        .and_then(|v| v.split_once('.'))
        .and_then(|(major, minor)| Some((major.parse().ok()?, minor.parse().ok()?)))
        .ok_or_else(|| VncError::NotVnc(String::from_utf8_lossy(&hello).trim().to_string()))?;
    // Everything unusual between the published versions behaves like the one below it.
    let minor: u32 = match version {
        (3, 0..=6) => 3,
        (3, 7) => 7,
        (3, _) | (4.., _) => 8,
        _ => {
            return Err(VncError::NotVnc(format!(
                "version {}.{}",
                version.0, version.1
            )));
        }
    };
    s.write_all(format!("RFB 003.00{minor}\n").as_bytes())
        .await?;

    let (method, open) = if minor == 3 {
        match s.read_u32().await? {
            0 => return Err(VncError::Refused(text(s).await?)),
            NONE => (NONE, true),
            PASSWORD => (PASSWORD, false),
            other => return Err(VncError::Security(vec![other])),
        }
    } else {
        let count = s.read_u8().await?;
        if count == 0 {
            return Err(VncError::Refused(text(s).await?));
        }
        let mut offered = vec![0; count.into()];
        s.read_exact(&mut offered).await?;
        let offered: Vec<u32> = offered.into_iter().map(u32::from).collect();
        let has = |t| offered.contains(&t);
        let choice = if password.is_some() && has(PASSWORD) {
            PASSWORD
        } else if has(NONE) {
            NONE
        } else if has(TIGHT) && !(has(PASSWORD) && password.is_none()) {
            TIGHT
        } else if has(PASSWORD) {
            return Err(VncError::PasswordNeeded);
        } else {
            return Err(VncError::Security(offered));
        };
        s.write_u8(choice as u8).await?;
        (choice, has(NONE))
    };

    let (sub, tight) = if method == TIGHT {
        (tight_method(s, password.is_some()).await?, true)
    } else {
        (method, false)
    };
    if sub == PASSWORD {
        let password = password.ok_or(VncError::PasswordNeeded)?;
        let mut challenge = [0; 16];
        s.read_exact(&mut challenge).await?;
        s.write_all(&answer(password.as_bytes(), challenge)).await?;
    }
    // Before 3.8 a server without a password goes straight on.
    if sub == PASSWORD || minor >= 8 {
        match s.read_u32().await? {
            0 => {}
            code => {
                let reason = if minor >= 8 && code == 1 {
                    text(s).await.unwrap_or_default()
                } else {
                    String::new()
                };
                return Err(if sub == PASSWORD && code == 1 {
                    VncError::WrongPassword
                } else if code == 2 {
                    VncError::Refused("too many attempts".into())
                } else {
                    VncError::Refused(reason)
                });
            }
        }
    }

    s.write_u8(1).await?;
    let (width, height) = (s.read_u16().await?, s.read_u16().await?);
    let mut pixel_format = [0; 16];
    s.read_exact(&mut pixel_format).await?;
    let name = text(s).await?;
    if width == 0 || height == 0 {
        return Err(VncError::NotVnc("the screen has no size".into()));
    }
    if tight {
        // Lists of extra messages that are not used here.
        let mut lists = 0u64;
        for _ in 0..3 {
            lists += u64::from(s.read_u16().await?);
        }
        let mut rest = s.take(2 + lists * 16);
        tokio::io::copy(&mut rest, &mut tokio::io::sink()).await?;
    }
    Ok(ScreenInfo {
        width,
        height,
        pixel_format,
        name,
        open: open || (tight && sub == NONE),
    })
}

/// The second negotiation inside the Tight security type. Returns `NONE` or `PASSWORD`.
async fn tight_method<S: AsyncRead + AsyncWrite + Unpin>(
    s: &mut S,
    have_password: bool,
) -> Result<u32, VncError> {
    let list = async |s: &mut S| -> Result<Vec<(u32, [u8; 12])>, VncError> {
        let count = s.read_u32().await?;
        if count > 256 {
            return Err(VncError::NotVnc("a list is too long".into()));
        }
        let mut out = vec![];
        for _ in 0..count {
            let code = s.read_u32().await?;
            let mut name = [0; 12];
            s.read_exact(&mut name).await?;
            out.push((code, name));
        }
        Ok(out)
    };
    let tunnels = list(s).await?;
    if !tunnels.is_empty() {
        // Siemens panels accept a plain connection but only announce their own tunnel.
        let plain = |(code, name): &(u32, [u8; 12])| *code == 0 || name == b"SICRSCHANNEL";
        if !tunnels.iter().any(plain) {
            return Err(VncError::Security(vec![TIGHT]));
        }
        s.write_u32(0).await?;
    }
    let methods = list(s).await?;
    if methods.is_empty() {
        return Ok(NONE);
    }
    let has = |t| methods.iter().any(|(code, _)| *code == t);
    let choice = if have_password && has(PASSWORD) {
        PASSWORD
    } else if has(NONE) {
        NONE
    } else if has(PASSWORD) {
        return Err(VncError::PasswordNeeded);
    } else {
        return Err(VncError::Security(methods.iter().map(|m| m.0).collect()));
    };
    s.write_u32(choice).await?;
    Ok(choice)
}

/// DES with the password as key. RFB takes the bits of each key byte in reverse order.
fn answer(password: &[u8], challenge: [u8; 16]) -> [u8; 16] {
    let mut key = [0u8; 8];
    for (k, b) in key.iter_mut().zip(password) {
        *k = b.reverse_bits();
    }
    let des = Des::new(&key.into());
    let mut out = challenge;
    for block in out.as_chunks_mut::<8>().0 {
        let mut b = (*block).into();
        des.encrypt_block(&mut b);
        *block = b.into();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_answer_is_des_with_reversed_key_bits() {
        // The textbook vector: key 133457799BBCDFF1, text 0123456789ABCDEF.
        let key = [0x13, 0x34, 0x57, 0x79, 0x9B, 0xBC, 0xDF, 0xF1u8].map(u8::reverse_bits);
        let text = [0x01, 0x23, 0x45, 0x67, 0x89, 0xAB, 0xCD, 0xEFu8];
        let out = answer(&key, [text, text].concat().try_into().unwrap());
        let expected = [0x85, 0xE8, 0x13, 0x54, 0x0F, 0x0A, 0xB4, 0x05];
        assert_eq!(out[..], [expected, expected].concat());
    }

    #[test]
    fn only_the_first_eight_characters_count() {
        let c = [7; 16];
        assert_eq!(answer(b"12345678", c), answer(b"12345678-and-more", c));
        assert_ne!(answer(b"12345678", c), answer(b"1234567", c));
    }

    #[test]
    fn the_screen_message_has_the_documented_layout() {
        let info = ScreenInfo {
            width: 800,
            height: 480,
            pixel_format: [9; 16],
            name: "HMI".into(),
            open: false,
        };
        let m = info.server_init();
        assert_eq!(&m[..4], [3, 32, 1, 224]);
        assert_eq!(&m[4..20], [9; 16]);
        assert_eq!(&m[20..], [0, 0, 0, 3, b'H', b'M', b'I']);
    }
}
