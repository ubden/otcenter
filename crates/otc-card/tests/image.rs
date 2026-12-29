//! Copying with a card made of memory that can be told to misbehave.

use std::{fs, io, ops::Range, path::PathBuf};

use otc_card::{Bus, CardError, Disk, Raw, Record, Stage, Step, copy_to_file, token, write_back};
use tempfile::TempDir;

const MB: usize = 1 << 20;

#[derive(Default)]
struct Card {
    data: Vec<u8>,
    /// Start and end.
    unreadable: Vec<(u64, u64)>,
    /// Takes writes here without storing them, as a worn-out or fake card does.
    deaf: Option<Range<u64>>,
    /// Taken out of the reader after so many reads.
    reads_left: Option<usize>,
    /// The slider at the side of the card.
    protected: bool,
    writes: Vec<u64>,
}

impl Card {
    fn new(size: usize, seed: u32) -> Self {
        let mut x = seed;
        let data = (0..size).map(|_| {
            x = x.wrapping_mul(1_103_515_245).wrapping_add(12345);
            (x >> 16) as u8
        });
        Self {
            data: data.collect(),
            ..Self::default()
        }
    }
}

impl Raw for Card {
    fn size(&self) -> u64 {
        self.data.len() as u64
    }

    fn read_at(&mut self, at: u64, data: &mut [u8]) -> io::Result<()> {
        assert!(at.is_multiple_of(512) && data.len().is_multiple_of(512));
        if let Some(left) = &mut self.reads_left {
            *left = left
                .checked_sub(1)
                .ok_or_else(|| io::Error::other("no card"))?;
        }
        let end = at + data.len() as u64;
        if self.unreadable.iter().any(|r| r.0 < end && at < r.1) {
            return Err(io::Error::other("bad sector"));
        }
        data.copy_from_slice(&self.data[at as usize..end as usize]);
        Ok(())
    }

    fn write_at(&mut self, at: u64, data: &[u8]) -> io::Result<()> {
        assert!(at.is_multiple_of(512) && data.len().is_multiple_of(512));
        if self.protected {
            return Err(io::ErrorKind::ReadOnlyFilesystem.into());
        }
        self.writes.push(at);
        for (n, byte) in data.iter().enumerate() {
            let at = at + n as u64;
            if !self.deaf.as_ref().is_some_and(|d| d.contains(&at)) {
                self.data[at as usize] = *byte;
            }
        }
        Ok(())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn on(_: Step) -> bool {
    true
}

struct Image {
    dir: TempDir,
    record: Record,
    data: Vec<u8>,
}

impl Image {
    fn of(size: usize, seed: u32) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let mut card = Card::new(size, seed);
        let record = copy_to_file(&mut card, &dir.path().join("card.img"), &mut on).unwrap();
        Self {
            dir,
            record,
            data: card.data,
        }
    }

    fn path(&self) -> PathBuf {
        self.dir.path().join("card.img")
    }

    fn other(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }
}

#[test]
fn a_card_comes_back_as_it_was() {
    let image = Image::of(9 * MB + 512, 1);
    assert_eq!(fs::read(image.path()).unwrap(), image.data);
    assert!(image.record.unreadable.is_empty());

    let mut target = Card::new(12 * MB, 2);
    let before = target.data.clone();
    let saved = image.other("before.img");
    let mut stages = vec![];
    let old = write_back(
        &mut target,
        &image.path(),
        &image.record,
        Some(&saved),
        &mut |s| {
            if stages.last() != Some(&s.stage) {
                stages.push(s.stage);
            }
            true
        },
    );
    assert_eq!(old.unwrap().unwrap().size, before.len() as u64);
    assert_eq!(target.data[..image.data.len()], image.data);
    assert_eq!(
        target.data[image.data.len()..],
        before[image.data.len()..],
        "the rest is left alone"
    );
    assert_eq!(fs::read(&saved).unwrap(), before);
    assert_eq!(Record::load(&saved).unwrap().size, before.len() as u64);
    let order = [
        Stage::CheckImage,
        Stage::SaveCurrent,
        Stage::Write,
        Stage::Verify,
    ];
    assert_eq!(stages, order);
    assert_eq!(
        target.writes,
        [0, 4 << 20, 8 << 20, 0],
        "the start is written last"
    );
}

#[test]
fn an_empty_card_takes_its_size_only() {
    let dir = tempfile::tempdir().unwrap();
    let mut card = Card {
        data: vec![0; 5 * MB],
        ..Card::default()
    };
    let path = dir.path().join("empty.img");
    let record = copy_to_file(&mut card, &path, &mut on).unwrap();
    assert_eq!(record.size, 5 * MB as u64);
    assert_eq!(fs::read(path).unwrap(), card.data);
}

#[test]
fn unreadable_areas_are_named_and_such_an_image_is_never_written() {
    let dir = tempfile::tempdir().unwrap();
    let mut card = Card::new(6 * MB, 3);
    card.unreadable = vec![(8192, 8704), (5_000_192, 5_000_704)];
    let path = dir.path().join("card.img");
    let record = copy_to_file(&mut card, &path, &mut on).unwrap();
    assert_eq!(record.unreadable, [(8192, 4096), (4_997_120, 4096)]);
    let copy = fs::read(&path).unwrap();
    assert_eq!(copy[12_288..4_997_120], card.data[12_288..4_997_120]);

    let mut target = Card::new(6 * MB, 4);
    let result = write_back(&mut target, &path, &record, None, &mut on);
    assert!(matches!(result, Err(CardError::ImageIncomplete)));
    assert!(target.writes.is_empty());
}

#[test]
fn a_card_that_was_taken_out_gives_no_image() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("card.img");
    let mut card = Card::new(12 * MB, 3);
    // A region as large as this can be dead on a card that is still there.
    card.unreadable = vec![(4 << 20, 8 << 20)];
    let record = copy_to_file(&mut card, &path, &mut on).unwrap();
    assert_eq!(record.unreadable, [(4 << 20, 4 << 20)]);
    fs::remove_file(&path).unwrap();

    card.unreadable.clear();
    card.reads_left = Some(2);
    let result = copy_to_file(&mut card, &path, &mut on);
    assert!(matches!(result, Err(CardError::Io { .. })), "{result:?}");
    assert!(!path.exists());
}

#[test]
fn a_defective_card_does_not_keep_a_person_waiting() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("card.img");
    let mut card = Card::new(4 * MB, 3);
    card.unreadable = vec![(0, 4 << 20)];
    let mut asked = 0;
    let result = copy_to_file(&mut card, &path, &mut |s| {
        asked += 1;
        assert!(s.done < s.size);
        asked < 5
    });
    assert!(matches!(result, Err(CardError::Stopped)));
    assert!(!path.exists());
}

#[test]
fn a_protected_card_is_not_touched() {
    let image = Image::of(5 * MB, 5);
    let mut target = Card::new(5 * MB, 6);
    target.protected = true;
    let result = write_back(&mut target, &image.path(), &image.record, None, &mut on);
    assert!(matches!(result, Err(CardError::WriteProtected)));
}

#[test]
fn an_image_that_changes_during_the_work_is_noticed() {
    let image = Image::of(5 * MB, 5);
    let mut target = Card::new(5 * MB, 6);
    let mut data = image.data.clone();
    data[77] ^= 1;
    let result = write_back(&mut target, &image.path(), &image.record, None, &mut |s| {
        if s.stage == Stage::Write && s.done == 0 {
            fs::write(image.path(), &data).unwrap();
        }
        true
    });
    assert!(matches!(result, Err(CardError::ImageDamaged)));
}

#[test]
fn stopping_works_until_the_first_byte_is_written() {
    let image = Image::of(5 * MB, 5);
    let mut target = Card::new(5 * MB, 6);
    let saved = image.other("before.img");
    let mut whole = 0;
    let result = write_back(
        &mut target,
        &image.path(),
        &image.record,
        Some(&saved),
        &mut |s| {
            // The copy is complete the first time; the second time it has been stored.
            whole += usize::from(s.stage == Stage::SaveCurrent && s.done == s.size);
            whole < 2
        },
    );
    assert!(matches!(result, Err(CardError::Stopped)));
    assert!(target.writes.is_empty());
    assert_eq!(fs::read_dir(image.dir.path()).unwrap().count(), 1);
}

#[test]
fn nothing_is_written_when_something_is_wrong_before() {
    let image = Image::of(5 * MB, 5);
    let small = &mut Card::new(4 * MB, 6);
    let result = write_back(small, &image.path(), &image.record, None, &mut on);
    assert!(matches!(result, Err(CardError::TooSmall { .. })));

    let mut data = image.data.clone();
    data[4 * MB + 7] ^= 1;
    for damaged in [&data[..], &data[..5 * MB - 512]] {
        let path = image.other(&format!("damaged-{}.img", damaged.len()));
        fs::write(&path, damaged).unwrap();
        let target = &mut Card::new(5 * MB, 7);
        let result = write_back(target, &path, &image.record, None, &mut on);
        assert!(matches!(result, Err(CardError::ImageDamaged)));
        assert!(target.writes.is_empty());
    }

    // The present content cannot be saved completely.
    let target = &mut Card::new(5 * MB, 8);
    target.unreadable = vec![(0, 512)];
    let result = write_back(
        target,
        &image.path(),
        &image.record,
        Some(&image.other("a.img")),
        &mut on,
    );
    assert!(matches!(result, Err(CardError::Defective)));
    assert!(target.writes.is_empty() && small.writes.is_empty());
    assert!(!image.other("a.img").exists());

    // A file that is there already is never replaced.
    let taken = image.other("taken.img");
    fs::write(&taken, "mine").unwrap();
    let result = write_back(target, &image.path(), &image.record, Some(&taken), &mut on);
    assert!(matches!(result, Err(CardError::Exists(_))));
    assert_eq!(fs::read(taken).unwrap(), b"mine");
}

#[test]
fn a_card_that_does_not_store_is_found_out() {
    let image = Image::of(6 * MB, 9);
    let mut target = Card::new(6 * MB, 10);
    let at = 5 * MB as u64;
    target.deaf = Some(at..at + 4096);
    let result = write_back(&mut target, &image.path(), &image.record, None, &mut on);
    match result {
        Err(CardError::Differs { at: found }) => assert!((at..at + 8).contains(&found)),
        other => panic!("{other:?}"),
    }
}

#[test]
fn stopping_leaves_no_half_image_and_no_card_that_looks_complete() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("card.img");
    let result = copy_to_file(&mut Card::new(9 * MB, 11), &path, &mut |_| false);
    assert!(matches!(result, Err(CardError::Stopped)));
    assert!(!path.exists());

    let image = Image::of(9 * MB, 12);
    let mut target = Card::new(9 * MB, 13);
    let result = write_back(&mut target, &image.path(), &image.record, None, &mut |s| {
        s.stage != Stage::Write
    });
    assert!(matches!(result, Err(CardError::Stopped)));
    assert!(target.data[..4 * MB].iter().all(|b| *b == 0));
}

#[test]
fn the_token_notices_another_card_and_changed_file_tables() {
    let disk = |size: usize| Disk {
        number: 3,
        name: "Reader".into(),
        serial: "1".into(),
        bus: Bus::Usb,
        removable: true,
        size: size as u64,
        sector: 512,
        volumes: vec![],
        holds: vec![],
        content: None,
    };
    for size in [512, 3 * MB + 512, 18 * MB] {
        let mut card = Card::new(size, 14);
        let before = token(&disk(size), &mut card).unwrap();
        assert_eq!(token(&disk(size), &mut card).unwrap(), before);
        for at in [0, size / 3, size - 1] {
            card.data[at] ^= 1;
            assert_ne!(
                token(&disk(size), &mut card).unwrap(),
                before,
                "{at} of {size}"
            );
            card.data[at] ^= 1;
        }
        let other = Disk {
            serial: "2".into(),
            ..disk(size)
        };
        assert_ne!(token(&other, &mut card).unwrap(), before);
    }
}
