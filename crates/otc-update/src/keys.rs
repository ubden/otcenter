use base64::{Engine, prelude::BASE64_STANDARD};

/// The public halves of the keys that sign releases, one in a line.
pub const KEYS: &str = include_str!("../../../installer/release-keys.txt");

/// The public half of an Ed25519 key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key(pub(crate) [u8; 32]);

/// The keys of this program. Without one it takes no release.
pub fn built_in() -> Vec<Key> {
    read_keys(KEYS)
}

/// A line that is no key is left out: trusting less does no harm.
pub fn read_keys(text: &str) -> Vec<Key> {
    lines(text)
        .filter_map(|line| BASE64_STANDARD.decode(line).ok()?.try_into().ok())
        .map(Key)
        .collect()
}

fn lines(text: &str) -> impl Iterator<Item = &str> {
    // Editors of Windows like to put a mark at the beginning.
    let lines = text.trim_start_matches('\u{feff}').lines().map(str::trim);
    lines.filter(|line| !line.is_empty() && !line.starts_with('#'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_of_the_file_in_the_tree_is_a_key() {
        assert_eq!(built_in().len(), lines(KEYS).count());
    }

    #[test]
    fn comments_and_broken_lines_are_no_keys() {
        let key = BASE64_STANDARD.encode([7; 32]);
        let text = format!(
            "\u{feff}# {key}\r\n\r\n  {key}  \r\n{}\nnonsense\n",
            BASE64_STANDARD.encode([7; 31])
        );
        assert_eq!(read_keys(&text), [Key([7; 32])]);
        assert_eq!(read_keys(""), []);
    }
}
