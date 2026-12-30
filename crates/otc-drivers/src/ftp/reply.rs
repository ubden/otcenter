//! Replies on the control connection (RFC 959, RFC 3659). Decisions follow the
//! code; the text differs between manufacturers.

use otc_core::{DriverError, DriverResult};

use crate::boards::text::clean;

const LONGEST: usize = 16 << 10;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub code: u16,
    /// Text of the last line, fit to show.
    pub text: String,
}

impl Reply {
    /// The reply at the start of `buf` and its length, or `None` until all of it is there.
    pub fn parse(buf: &[u8]) -> DriverResult<Option<(Self, usize)>> {
        let wrong = || DriverError::protocol("this is not a reply of a file server");
        let mut first = None;
        let mut at = 0;
        while let Some(end) = buf[at..].iter().position(|b| *b == b'\n') {
            let line = buf[at..at + end].trim_ascii_end();
            at += end + 1;
            let code = line.get(..3).and_then(code_of);
            let is_last = matches!(line.get(3), None | Some(b' '));
            match (first, code) {
                (None, Some(code)) if !is_last && line[3] == b'-' => first = Some(code),
                (None, Some(code)) if is_last => return Ok(Some((Self::new(code, line), at))),
                (None, _) => return Err(wrong()),
                (Some(open), Some(code)) if is_last && open == code => {
                    return Ok(Some((Self::new(code, line), at)));
                }
                (Some(_), _) => {}
            }
        }
        // What is no reply is recognised without waiting for the end of its line.
        let is_open = first.is_some() || buf.iter().take(3).all(u8::is_ascii_digit);
        match is_open && buf.len() <= LONGEST {
            true => Ok(None),
            false => Err(wrong()),
        }
    }

    fn new(code: u16, line: &[u8]) -> Self {
        let text = String::from_utf8_lossy(line.get(4..).unwrap_or_default());
        Self {
            code,
            text: clean(&text, 200),
        }
    }

    pub fn is_done(&self) -> bool {
        self.code / 100 == 2
    }

    /// No connection is free. Omron answers 530, GOT2000 421, each with these words.
    pub fn is_full(&self) -> bool {
        let says = |word| self.text.to_ascii_lowercase().contains(word);
        self.code == 530 && says("busy") || self.code == 421 && says("limit")
    }

    pub fn shown(&self) -> String {
        format!("{} {}", self.code, self.text).trim_end().to_owned()
    }

    /// RFC 959: the same request may succeed later. This says nothing about rights.
    pub fn is_temporary(&self) -> bool {
        self.code / 100 == 4
    }

    pub fn not_now(&self, what: &str) -> DriverError {
        DriverError::Precondition(format!(
            "{what} cannot be read right now ({})",
            self.shown()
        ))
    }

    /// For a reply that does not fit the question.
    pub fn unexpected(&self) -> DriverError {
        DriverError::protocol(format!("the file server answered '{}'", self.shown()))
    }

    /// The port of `227 ... (h1,h2,h3,h4,p1,p2)`. The address in it is not used: behind a
    /// router it is wrong, and it could send us to another device.
    pub fn passive_port(&self) -> DriverResult<u16> {
        let mut numbers = self
            .text
            .split(|c: char| !c.is_ascii_digit() && c != ',')
            .map(|part| part.split(',').map(str::parse).collect::<Result<_, _>>())
            .filter_map(|numbers: Result<Vec<u8>, _>| numbers.ok());
        match numbers.find(|n| n.len() == 6).as_deref() {
            Some(&[.., high, low]) if (high, low) != (0, 0) => Ok(u16::from_be_bytes([high, low])),
            _ => Err(self.unexpected()),
        }
    }

    /// The number in `213 1234`.
    pub fn size(&self) -> DriverResult<u64> {
        self.text.parse().map_err(|_| self.unexpected())
    }
}

fn code_of(digits: &[u8]) -> Option<u16> {
    let is_code = matches!(digits[0], b'1'..=b'5') && digits.iter().all(u8::is_ascii_digit);
    is_code.then(|| {
        digits
            .iter()
            .fold(0, |code, digit| code * 10 + u16::from(digit - b'0'))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> DriverResult<Option<(Reply, usize)>> {
        Reply::parse(text.as_bytes())
    }

    fn reply(text: &str) -> Reply {
        parse(text).unwrap().unwrap().0
    }

    #[test]
    fn a_reply_ends_with_its_own_code() {
        let one = "220 GOT2000 FTP server ready.\r\n";
        let (found, len) = parse(&format!("{one}331 x\r\n")).unwrap().unwrap();
        assert_eq!((found.code, len), (220, one.len()));
        assert_eq!(found.text, "GOT2000 FTP server ready.");

        let many =
            "220-Welcome\r\n221 not the end\r\n 220 nor this\r\n220-or this\r\n220 Ready\r\n";
        let (found, len) = parse(many).unwrap().unwrap();
        assert_eq!((found.text.as_str(), len), ("Ready", many.len()));
        assert_eq!(reply("234\r\n").code, 234);
        for cut in 0..one.len() {
            assert_eq!(parse(&one[..cut]), Ok(None), "{cut}");
        }
    }

    #[test]
    fn anything_else_is_no_reply() {
        for text in [
            "SSH-2.0-OpenSSH_9.2\r\n",
            "HTTP/1.1 400",
            "\r\n",
            "22 x\r\n",
            "920 x\r\n",
            "2200 x\r\n",
            "\u{16}\u{3}\u{1}",
        ] {
            assert!(parse(text).is_err(), "{text:?}");
        }
        assert!(parse(&format!("220-{}", "x".repeat(LONGEST))).is_err());
    }

    #[test]
    fn a_port_is_read_as_the_standard_writes_it() {
        let passive = |text: &str| reply(&format!("227 {text}\r\n")).passive_port().ok();
        assert_eq!(
            passive("Entering Passive Mode (192,168,1,5,4,1)."),
            Some(1025)
        );
        assert_eq!(passive("192,168,1,5,64,0"), Some(16384));
        for wrong in ["", "(1,2,3,4,5)", "(1,2,3,4,5,256)", "(1,2,3,4,0,0)"] {
            assert_eq!(passive(wrong), None, "{wrong}");
        }
    }
}
