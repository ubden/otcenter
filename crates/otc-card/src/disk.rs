//! What is known about a disk, and whether it may be written at all.

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::{CardError, CardResult, Raw};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Bus {
    Usb,
    Sd,
    Mmc,
    /// A disk that is really a file. Only used for trying the program.
    Virtual,
    /// SATA, NVMe, SAS, RAID and everything unknown.
    Internal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Volume {
    /// Such as `E:\`; empty for a partition without a letter.
    pub path: String,
    pub label: String,
    pub file_system: String,
}

/// Why this computer needs a disk itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Holds {
    Windows,
    /// This program or its data.
    Program,
    PageFile,
    /// A volume that continues on another disk.
    SpannedVolume,
}

/// What the files on a card say about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Content {
    /// SIMATIC memory card. Its program can be bound to the serial number of the card.
    Simatic,
    /// Boot partition of a Raspberry Pi.
    Raspberry,
}

/// `has` says whether a file or folder of this name lies at the top of a volume.
pub(crate) fn recognise(has: &dyn Fn(&str) -> bool) -> Option<Content> {
    if has("SIMATIC.S7S") || has("crdinfo.bin") || has("S7_JOB.S7S") {
        Some(Content::Simatic)
    } else if has("cmdline.txt") && has("config.txt") {
        Some(Content::Raspberry)
    } else {
        None
    }
}

/// Whether the cards of this computer can be reached at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Access {
    Ready,
    /// Not started by an administrator.
    Rights,
    /// Not possible on this system yet.
    Platform,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Disk {
    pub number: u32,
    pub name: String,
    /// Card readers often give their own number here, not that of the card.
    pub serial: String,
    pub bus: Bus,
    /// The medium can be taken out of its reader.
    pub removable: bool,
    /// 0 for a reader without a card.
    pub size: u64,
    pub sector: u32,
    pub volumes: Vec<Volume>,
    pub holds: Vec<Holds>,
    pub content: Option<Content>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    /// The computer needs this disk.
    InService(Holds),
    /// Not connected by USB and not in a card slot.
    Internal,
    Virtual,
    /// A reader without a card, or a size that cannot be right.
    Empty,
}

/// Everything is refused that is not plainly a card or a disk on USB.
pub fn refusal(disk: &Disk, allow_virtual: bool) -> Option<Refusal> {
    if let Some(holds) = disk.holds.first() {
        return Some(Refusal::InService(*holds));
    }
    if disk.size == 0 || disk.sector == 0 || !disk.size.is_multiple_of(disk.sector.into()) {
        return Some(Refusal::Empty);
    }
    match disk.bus {
        Bus::Usb | Bus::Sd | Bus::Mmc => None,
        Bus::Virtual if allow_virtual => None,
        Bus::Virtual => Some(Refusal::Virtual),
        Bus::Internal => Some(Refusal::Internal),
    }
}

/// Recognises the card that a person has chosen: a number like "disk 3" can belong to
/// another card a minute later.
///
/// Covers partition and file tables at the start and samples of the rest, so that it takes
/// a second. It is no proof that the whole content is the same; what is on the card at the
/// moment of writing is therefore saved again.
pub fn token(disk: &Disk, raw: &mut dyn Raw) -> CardResult<String> {
    const MB: u64 = 1 << 20;
    const START: u64 = 16;
    const SAMPLES: u64 = 32;
    let mut hash = Sha256::new();
    for text in [&disk.name, &disk.serial] {
        hash.update((text.len() as u64).to_le_bytes());
        hash.update(text);
    }
    let size = raw.size();
    hash.update(size.to_le_bytes());
    let last = size.saturating_sub(MB);
    let spread = (1..=SAMPLES).map(|n| last / SAMPLES * n / MB * MB);
    let mut places: Vec<u64> = (0..START)
        .map(|n| n * MB)
        .chain(spread)
        .chain([last])
        .collect();
    places.sort_unstable();
    places.dedup();
    let mut data = vec![0; MB as usize];
    for at in places.into_iter().filter(|at| *at < size) {
        let data = &mut data[..MB.min(size - at) as usize];
        raw.read_at(at, data)
            .map_err(CardError::io("reading the card"))?;
        hash.update(&*data);
    }
    Ok(crate::image::hex(&hash.finalize()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card() -> Disk {
        Disk {
            number: 3,
            name: "Generic SD Reader".into(),
            serial: "1".into(),
            bus: Bus::Usb,
            removable: true,
            size: 32 << 30,
            sector: 512,
            volumes: vec![],
            holds: vec![],
            content: None,
        }
    }

    #[test]
    fn cards_and_usb_disks_are_allowed() {
        for bus in [Bus::Usb, Bus::Sd, Bus::Mmc] {
            for removable in [true, false] {
                let disk = Disk {
                    bus,
                    removable,
                    ..card()
                };
                assert_eq!(refusal(&disk, false), None);
            }
        }
    }

    #[test]
    fn a_disk_the_computer_needs_is_refused_on_every_bus() {
        for bus in [Bus::Usb, Bus::Sd, Bus::Mmc, Bus::Virtual, Bus::Internal] {
            for holds in [
                Holds::Windows,
                Holds::Program,
                Holds::PageFile,
                Holds::SpannedVolume,
            ] {
                let disk = Disk {
                    bus,
                    holds: vec![holds],
                    ..card()
                };
                assert_eq!(refusal(&disk, true), Some(Refusal::InService(holds)));
            }
        }
    }

    #[test]
    fn everything_unclear_is_refused() {
        let internal = Disk {
            bus: Bus::Internal,
            ..card()
        };
        assert_eq!(refusal(&internal, true), Some(Refusal::Internal));
        let virtual_disk = Disk {
            bus: Bus::Virtual,
            ..card()
        };
        assert_eq!(refusal(&virtual_disk, false), Some(Refusal::Virtual));
        for (size, sector) in [(0, 512), (1000, 512), (512, 0)] {
            let disk = Disk {
                size,
                sector,
                ..card()
            };
            assert_eq!(refusal(&disk, true), Some(Refusal::Empty));
        }
    }
}
