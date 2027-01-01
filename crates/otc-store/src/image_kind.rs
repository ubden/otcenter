//! What sort of file an image is. OTCenter writes only a bare copy to a card; every other file
//! is kept as it came, for the program that can bring it back.

use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    path::Path,
};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ImageKind {
    /// Bit by bit copy in whole sectors.
    #[default]
    Raw,
    /// Something that has to be unpacked first, such as `.img.xz`.
    Packed,
    /// Files of one Windows volume (`.wim`).
    Wim,
    /// Disk of a virtual machine (`.vhd`, `.vhdx`, `.vmdk`, `.qcow2`).
    Virtual,
    /// A whole folder in one `.tar`, as of Clonezilla or of the backup of Windows.
    Folder,
    /// Known by the ending of its name only.
    Other,
}

const SECTOR: u64 = 512;
/// The mark of a `.tar` stands at byte 257.
const HEAD: usize = 512;

/// What files of other programs begin with.
const MARKS: [(&[u8], ImageKind); 12] = [
    (b"\x1f\x8b\x08", ImageKind::Packed),
    (b"\xfd7zXZ\0", ImageKind::Packed),
    (b"\x28\xb5\x2f\xfd", ImageKind::Packed),
    (b"BZh", ImageKind::Packed),
    (b"PK\x03\x04", ImageKind::Packed),
    (b"7z\xbc\xaf\x27\x1c", ImageKind::Packed),
    (b"Rar!\x1a\x07", ImageKind::Packed),
    (b"MSWIM\0\0\0", ImageKind::Wim),
    (b"vhdxfile", ImageKind::Virtual),
    (b"conectix", ImageKind::Virtual),
    (b"KDMV", ImageKind::Virtual),
    (b"QFI\xfb", ImageKind::Virtual),
];

/// Endings of backup programs whose files say nothing at their beginning that is documented.
const ENDINGS: [&str; 11] = [
    "ffu", "tib", "tibx", "mrimg", "mrbak", "gho", "adi", "pbd", "v2i", "spf", "sna",
];

fn ending(name: &str) -> String {
    let ending = name.rsplit_once('.').map(|(_, e)| e);
    ending.unwrap_or_default().to_ascii_lowercase()
}

impl ImageKind {
    /// `None` when nothing speaks for an image. `foot` is the last sector.
    pub fn of(name: &str, size: u64, head: &[u8], foot: &[u8]) -> Option<Self> {
        if let Some((_, kind)) = MARKS.iter().find(|(mark, _)| head.starts_with(mark)) {
            return Some(*kind);
        }
        if head.get(257..262) == Some(b"ustar") {
            return Some(Self::Folder);
        }
        // A `.vhd` of a fixed size is a bare copy with one more sector.
        if foot.starts_with(b"conectix") {
            return Some(Self::Virtual);
        }
        if ENDINGS.contains(&&*ending(name)) {
            return Some(Self::Other);
        }
        (size > 0 && size.is_multiple_of(SECTOR)).then_some(Self::Raw)
    }

    pub fn of_file(name: &str, path: &Path) -> io::Result<Option<Self>> {
        let mut file = File::open(path)?;
        let size = file.metadata()?.len();
        let mut head = Vec::with_capacity(HEAD);
        (&mut file).take(HEAD as u64).read_to_end(&mut head)?;
        let mut foot = Vec::new();
        file.seek(SeekFrom::Start(size.saturating_sub(SECTOR)))?;
        file.take(SECTOR).read_to_end(&mut foot)?;
        Ok(Self::of(name, size, &head, &foot))
    }

    /// Whether a file of this name and size can be an image at all, before it is sent.
    pub fn is_possible(name: &str, size: u64) -> bool {
        const KNOWN: [&str; 14] = [
            "gz", "xz", "zst", "bz2", "zip", "7z", "rar", "wim", "vhd", "vhdx", "vmdk", "qcow2",
            "tar", "tgz",
        ];
        let ending = ending(name);
        size > 0
            && (size.is_multiple_of(SECTOR)
                || KNOWN.contains(&&*ending)
                || ENDINGS.contains(&&*ending))
    }
}

/// The ending with which a file is given back, so that its program knows it again.
pub fn image_ending(name: &str, kind: ImageKind) -> String {
    let own = ending(name);
    let is_plain = (1..=5).contains(&own.len()) && own.bytes().all(|b| b.is_ascii_alphanumeric());
    match kind {
        ImageKind::Raw => "img".into(),
        _ if is_plain => {
            // `.img.xz` says more than `.xz`.
            let stem = &name[..name.len() - own.len() - 1];
            match (kind, ending(stem)) {
                (ImageKind::Packed, inner) if matches!(&*inner, "img" | "tar" | "wim" | "vhd") => {
                    format!("{inner}.{own}")
                }
                _ => own,
            }
        }
        _ => "bin".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_known_by_its_first_and_last_bytes() {
        use ImageKind::*;
        let mut tar = vec![0; 512];
        tar[257..262].copy_from_slice(b"ustar");
        for (name, size, head, foot, kind) in [
            ("a.img", 1024, &b"\xfa\xb8"[..], &b""[..], Some(Raw)),
            ("a.img", 1000, b"\xfa\xb8", b"", None),
            ("a.img", 0, b"", b"", None),
            ("a.txt", 1000, b"hello", b"", None),
            // What is inside counts, not what somebody called it.
            ("a.img", 1024, b"\x1f\x8b\x08\0", b"", Some(Packed)),
            ("a.img.xz", 77, b"\xfd7zXZ\0\0", b"", Some(Packed)),
            ("line.wim", 5001, b"MSWIM\0\0\0\xd0", b"", Some(Wim)),
            ("a.vhdx", 1024, b"vhdxfile", b"", Some(Virtual)),
            ("a.vhd", 1024, b"\xfa\xb8", b"conectix\0", Some(Virtual)),
            ("pc.tar", 10240, &tar, b"", Some(Folder)),
            ("Panel.TIBX", 77, b"????", b"", Some(Other)),
        ] {
            assert_eq!(ImageKind::of(name, size, head, foot), kind, "{name} {size}");
        }
    }

    #[test]
    fn a_wrong_file_is_seen_before_it_is_sent() {
        assert!(ImageKind::is_possible("a.img", 1024));
        assert!(ImageKind::is_possible("a.WIM", 1001));
        assert!(!ImageKind::is_possible("a.img", 1001));
        assert!(!ImageKind::is_possible("a.wim", 0));
        assert!(!ImageKind::is_possible("report.pdf", 1001));
    }

    #[test]
    fn a_file_goes_back_with_the_ending_its_program_wants() {
        use ImageKind::*;
        assert_eq!(image_ending("card.IMG", Raw), "img");
        assert_eq!(image_ending("card", Raw), "img");
        assert_eq!(image_ending("a.img.xz", Packed), "img.xz");
        assert_eq!(image_ending("a.zip", Packed), "zip");
        assert_eq!(image_ending("Panel PC.WIM", Wim), "wim");
        assert_eq!(image_ending("x.we ird", Other), "bin");
        assert_eq!(image_ending("nothing", Virtual), "bin");
        // A name is never cut inside a letter.
        assert_eq!(image_ending("ğ.vhdx", Virtual), "vhdx");
    }

    #[test]
    fn a_stored_file_is_read_at_both_ends() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("x");
        let mut data = vec![7; 4096];
        std::fs::write(&path, &data).unwrap();
        let kind = || ImageKind::of_file("x.img", &path).unwrap();
        assert_eq!(kind(), Some(ImageKind::Raw));
        data[4096 - 512..][..8].copy_from_slice(b"conectix");
        std::fs::write(&path, &data).unwrap();
        assert_eq!(kind(), Some(ImageKind::Virtual));
        std::fs::write(&path, b"short").unwrap();
        assert_eq!(kind(), None);
    }
}
