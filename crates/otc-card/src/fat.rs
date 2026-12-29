//! What lies at the top of a card, read from its image. Windows shows a real card as a drive
//! and answers this itself; for a file there is nobody to ask.
//!
//! FAT12, FAT16 and FAT32 after Microsoft's "FAT File System Specification"; only short names,
//! because every name that matters here is one.

use std::io::{self, Read, Seek, SeekFrom};

use crate::{Content, Volume, disk::recognise};

/// Largest folder that FAT allows.
const MAX_FOLDER: usize = 65_536 * ENTRY;
const ENTRY: usize = 32;

/// Volumes of an image and what they say about the card. Empty for anything unknown.
pub fn look(file: &mut (impl Read + Seek)) -> (Vec<Volume>, Option<Content>) {
    let mut volumes = Vec::new();
    let mut content = None;
    for start in starts(file).unwrap_or_default() {
        let Ok(Some((volume, names))) = top(file, start) else {
            continue;
        };
        content = content
            .or_else(|| recognise(&|name| names.iter().any(|n| n.eq_ignore_ascii_case(name))));
        volumes.push(volume);
    }
    (volumes, content)
}

/// Where volumes begin, in bytes.
fn starts(file: &mut (impl Read + Seek)) -> io::Result<Vec<u64>> {
    let first = bytes(file, 0, 512)?;
    if Fat::parse(&first).is_some() {
        // A card without a table of partitions.
        return Ok(vec![0]);
    }
    if first[510..] != [0x55, 0xAA] {
        return Ok(vec![]);
    }
    let entries = first[446..510].chunks(16);
    Ok(entries
        .filter(|e| e[4] != 0)
        .map(|e| u64::from(u32_at(e, 8)) * 512)
        .collect())
}

/// Label, kind and the names in the first folder of a volume.
fn top(file: &mut (impl Read + Seek), start: u64) -> io::Result<Option<(Volume, Vec<String>)>> {
    let Some(fat) = Fat::parse(&bytes(file, start, 512)?) else {
        return Ok(None);
    };
    let mut label = String::new();
    let mut names = Vec::new();
    for entry in fat.folder(file, start)?.as_chunks::<ENTRY>().0 {
        let text = |part: &[u8]| String::from_utf8_lossy(part).trim_end().to_owned();
        match (entry[0], entry[11]) {
            (0, _) => break,
            // Deleted, or a piece of a long name.
            (0xE5, _) | (_, 0x0F) => {}
            (_, kind) if kind & 0x08 != 0 => label = text(&entry[..11]),
            _ => names.push(match (text(&entry[..8]), text(&entry[8..11])) {
                (name, end) if end.is_empty() => name,
                (name, end) => format!("{name}.{end}"),
            }),
        }
    }
    let volume = Volume {
        path: String::new(),
        label,
        file_system: if fat.root == 0 { "FAT" } else { "FAT32" }.into(),
    };
    Ok(Some((volume, names)))
}

/// Places inside a volume, in bytes from its start.
struct Fat {
    table: u64,
    /// The first folder of FAT12 and FAT16 lies between the tables and the data.
    folder: u64,
    folder_length: usize,
    data: u64,
    cluster: u64,
    /// First cluster of the first folder of FAT32; 0 for the others.
    root: u32,
}

impl Fat {
    fn parse(boot: &[u8]) -> Option<Self> {
        let sector = u64::from(u16_at(boot, 11));
        let (per_cluster, tables) = (u64::from(boot[13]), u64::from(boot[16]));
        let plausible = matches!(boot[0], 0xEB | 0xE9)
            && boot[510..512] == [0x55, 0xAA]
            && [512, 1024, 2048, 4096].contains(&sector)
            && per_cluster.is_power_of_two()
            && (1..=2).contains(&tables);
        if !plausible {
            return None;
        }
        let entries = usize::from(u16_at(boot, 17));
        let (table_length, root) = match u16_at(boot, 22) {
            0 => (u64::from(u32_at(boot, 36)), u32_at(boot, 44)),
            length => (u64::from(length), 0),
        };
        let table = u64::from(u16_at(boot, 14)) * sector;
        let folder = table + tables * table_length * sector;
        let folder_length = entries * ENTRY;
        Some(Self {
            table,
            folder,
            folder_length,
            data: folder + (folder_length as u64).next_multiple_of(sector),
            cluster: per_cluster * sector,
            root,
        })
    }

    fn folder(&self, file: &mut (impl Read + Seek), start: u64) -> io::Result<Vec<u8>> {
        if self.root == 0 {
            return bytes(file, start + self.folder, self.folder_length);
        }
        let mut all = Vec::new();
        let mut cluster = self.root;
        while (2..0x0FFF_FFF7).contains(&cluster) && all.len() < MAX_FOLDER {
            let at = start + self.data + u64::from(cluster - 2) * self.cluster;
            all.extend(bytes(file, at, self.cluster as usize)?);
            let next = bytes(file, start + self.table + u64::from(cluster) * 4, 4)?;
            cluster = u32_at(&next, 0) & 0x0FFF_FFFF;
        }
        Ok(all)
    }
}

fn bytes(file: &mut (impl Read + Seek), at: u64, length: usize) -> io::Result<Vec<u8>> {
    let mut data = vec![0; length];
    file.seek(SeekFrom::Start(at))?;
    file.read_exact(&mut data)?;
    Ok(data)
}

fn u16_at(data: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([data[at], data[at + 1]])
}

fn u32_at(data: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]])
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    /// A volume of FAT32 whose first folder goes on in a cluster further back.
    fn fat32(names: [&[u8; 11]; 2]) -> Vec<u8> {
        let mut v = vec![0; 40 * 512];
        v[0] = 0xEB;
        v[11..13].copy_from_slice(&512u16.to_le_bytes());
        v[13] = 1;
        v[14..16].copy_from_slice(&4u16.to_le_bytes());
        v[16] = 2;
        v[36..40].copy_from_slice(&2u32.to_le_bytes());
        v[44..48].copy_from_slice(&3u32.to_le_bytes());
        v[510..512].copy_from_slice(&[0x55, 0xAA]);
        let table = 4 * 512;
        v[table + 12..table + 16].copy_from_slice(&9u32.to_le_bytes());
        v[table + 36..table + 40].copy_from_slice(&0x0FFF_FFFFu32.to_le_bytes());
        let cluster = |n: usize| (4 + 2 * 2 + n - 2) * 512;
        for entry in 0..16 {
            // Filled with deleted files, so that the folder does not end in the first cluster.
            v[cluster(3) + entry * ENTRY] = 0xE5;
        }
        for (n, name) in [(3, names[0]), (9, names[1])] {
            v[cluster(n)..cluster(n) + 11].copy_from_slice(name);
        }
        v
    }

    #[test]
    fn a_large_volume_is_followed_through_its_table() {
        let boot = fat32([b"CONFIG  TXT", b"CMDLINE TXT"]);
        let (volumes, content) = look(&mut Cursor::new(&boot));
        assert_eq!(content, Some(Content::Raspberry));
        assert_eq!(volumes[0].file_system, "FAT32");

        // The same volume behind a table of partitions.
        let mut card = vec![0; 512 * 8];
        card[510..512].copy_from_slice(&[0x55, 0xAA]);
        card[446 + 4] = 0x0C;
        card[446 + 8] = 8;
        card.extend(fat32([b"SIMATIC S7S", b"OTHER      "]));
        let (_, content) = look(&mut Cursor::new(&card));
        assert_eq!(content, Some(Content::Simatic));
    }

    #[test]
    fn damaged_and_foreign_data_says_nothing() {
        let good = fat32([b"CONFIG  TXT", b"CMDLINE TXT"]);
        for length in [0, 100, 512, 4096] {
            assert_eq!(look(&mut Cursor::new(&good[..length])).1, None);
        }
        // A folder that leads back to itself comes to an end.
        let mut circle = good.clone();
        circle[4 * 512 + 36] = 3;
        circle[4 * 512 + 37..4 * 512 + 40].fill(0);
        look(&mut Cursor::new(&circle));
        let mut x = 7u32;
        for _ in 0..2000 {
            let mut data = good.clone();
            for _ in 0..4 {
                x = x.wrapping_mul(1_103_515_245).wrapping_add(12345);
                data[(x >> 8) as usize % 512] = (x >> 16) as u8;
            }
            look(&mut Cursor::new(&data));
        }
    }
}
