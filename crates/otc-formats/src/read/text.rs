//! Decoding and tidying of text, whatever tool wrote it.

use std::borrow::Cow;

/// How much of a file is looked at to recognise it.
pub const HEAD: usize = 64 << 10;

const UTF8_BOM: &[u8] = b"\xEF\xBB\xBF";

/// Never fails: bytes that fit no rule become replacement characters, so that a damaged
/// spot stays visible and the rest can still be compared.
pub fn decode(bytes: &[u8]) -> Cow<'_, str> {
    if let Some(rest) = bytes.strip_prefix(UTF8_BOM) {
        return String::from_utf8_lossy(rest);
    }
    if let Some(text) = decode_utf16(bytes) {
        return Cow::Owned(text);
    }
    match std::str::from_utf8(bytes) {
        Ok(text) => Cow::Borrowed(text),
        // Cut inside a character, or a damaged spot in a file that says it is UTF-8.
        Err(e) if e.error_len().is_none() || declares(bytes, &["utf-8"]) => {
            String::from_utf8_lossy(bytes)
        }
        Err(_) => {
            let western = declares(bytes, &["windows-1252", "iso-8859-1\"", "iso-8859-1'"]);
            Cow::Owned(bytes.iter().map(|b| single_byte(*b, western)).collect())
        }
    }
}

/// Whether the XML declaration names one of the encodings.
fn declares(bytes: &[u8], encodings: &[&str]) -> bool {
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(200)]).to_ascii_lowercase();
    head.starts_with("<?xml") && encodings.iter().any(|e| head.contains(e))
}

fn decode_utf16(bytes: &[u8]) -> Option<String> {
    let (big_endian, rest) = match bytes {
        [0xFF, 0xFE, rest @ ..] => (false, rest),
        [0xFE, 0xFF, rest @ ..] => (true, rest),
        _ => (utf16_without_bom(bytes)?, bytes),
    };
    let units = rest.as_chunks().0.iter().map(|unit| {
        if big_endian {
            u16::from_be_bytes(*unit)
        } else {
            u16::from_le_bytes(*unit)
        }
    });
    Some(
        char::decode_utf16(units)
            .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER))
            .collect(),
    )
}

/// Mostly Latin text in UTF-16 has a zero in nearly every second byte and nowhere else.
/// Returns whether the high byte comes first.
fn utf16_without_bom(bytes: &[u8]) -> Option<bool> {
    let head = &bytes[..bytes.len().min(512)];
    let zeros = |offset: usize| {
        head.iter()
            .skip(offset)
            .step_by(2)
            .filter(|b| **b == 0)
            .count()
    };
    let (even, odd) = (zeros(0), zeros(1));
    let many = head.len() / 2 * 7 / 10;
    if head.len() < 4 || even.max(odd) < many.max(2) || even.min(odd) > 0 {
        return None;
    }
    Some(even > odd)
}

/// Windows-1252, but with the six Turkish letters of Windows-1254 unless the file names
/// 1252 itself: the Icelandic letters in those places are not expected in a plant.
fn single_byte(b: u8, western: bool) -> char {
    const HIGH: [char; 32] = [
        '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8D}', 'Ž',
        '\u{8F}', '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9D}',
        'ž', 'Ÿ',
    ];
    match b {
        0x80..=0x9F => HIGH[usize::from(b - 0x80)],
        0xD0 if !western => 'Ğ',
        0xDD if !western => 'İ',
        0xDE if !western => 'Ş',
        0xF0 if !western => 'ğ',
        0xFD if !western => 'ı',
        0xFE if !western => 'ş',
        _ => char::from(b),
    }
}

/// Whether the start of a file is text in one of the encodings above.
pub fn looks_like_text(bytes: &[u8]) -> bool {
    let head = &bytes[..bytes.len().min(HEAD)];
    let control =
        |c: char| c.is_ascii_control() && !matches!(c, '\t' | '\n' | '\r' | '\x0C' | '\x1A');
    !decode(head).contains(control)
}

/// Line feeds only, no blanks at line ends, exactly one line feed at the end.
pub fn tidy(text: &str) -> String {
    let unix;
    let text = if text.contains('\r') {
        unix = text.replace("\r\n", "\n").replace('\r', "\n");
        &unix
    } else {
        text
    };
    let mut out = String::with_capacity(text.len() + 1);
    for line in text.split('\n') {
        out.push_str(line.trim_end());
        out.push('\n');
    }
    out.truncate(out.trim_end().len());
    if !out.is_empty() {
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_supported_encoding_gives_the_same_text() {
        let text = "Başlat := İĞŞ ığş çöü;";
        let utf16le: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
        let utf16be: Vec<u8> = text.encode_utf16().flat_map(u16::to_be_bytes).collect();
        let windows = b"Ba\xFElat := \xDD\xD0\xDE \xFD\xF0\xFE \xE7\xF6\xFC;";
        assert_eq!(decode(text.as_bytes()), text);
        assert_eq!(decode(&[UTF8_BOM, text.as_bytes()].concat()), text);
        assert_eq!(decode(&[&[0xFF, 0xFE], &utf16le[..]].concat()), text);
        assert_eq!(decode(&[&[0xFE, 0xFF], &utf16be[..]].concat()), text);
        assert_eq!(decode(windows), text);
        let ascii: Vec<u8> = "VAR x : BOOL;"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        assert_eq!(decode(&ascii), "VAR x : BOOL;");
    }

    #[test]
    fn a_declared_western_code_page_is_respected() {
        let xml = b"<?xml version=\"1.0\" encoding=\"windows-1252\"?><a>\xF0\x80</a>";
        assert!(decode(xml).ends_with("<a>ð€</a>"));
    }

    #[test]
    fn a_file_cut_inside_a_character_stays_readable() {
        assert_eq!(
            decode("Motor ş".as_bytes().split_last().unwrap().1),
            "Motor \u{FFFD}"
        );
    }

    #[test]
    fn text_is_told_from_binary() {
        assert!(looks_like_text("FUNCTION \"Üst\" : Void\r\n".as_bytes()));
        assert!(!looks_like_text(&[0x57, 1, 1, 0, 0, 0, 0, 0]));
        assert!(!looks_like_text(b"abc\0def"));
    }

    #[test]
    fn line_ends_and_trailing_blanks_are_tidied() {
        assert_eq!(tidy("a \r\n\tb\t\rc\n\n \n"), "a\n\tb\nc\n");
        assert_eq!(tidy(" \r\n"), "");
    }
}
