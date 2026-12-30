//! Answers to `LIST`. No standard gives their form and no manual shows one, so the two
//! usual forms are read and every other line is kept as it came.

use super::place::join;
use crate::boards::text::clean;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    File,
    Folder,
    /// A link or something else that is neither read nor followed.
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub kind: Kind,
    /// `None` when the device did not tell it.
    pub size: Option<u64>,
    /// Date and time in the words of the device.
    pub date: String,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Listing {
    pub entries: Vec<Entry>,
    pub unread: Vec<String>,
}

impl Listing {
    pub fn parse(bytes: &[u8]) -> Self {
        let mut listing = Self::default();
        for raw in lines(bytes) {
            let entry = str::from_utf8(raw)
                .ok()
                .map(|line| unix(line).or_else(|| dos(line)));
            match entry {
                Some(Some(entry)) if matches!(entry.name.as_str(), "." | "..") => {}
                Some(Some(entry)) => listing.entries.push(entry),
                _ if raw.starts_with(b"total ") => {}
                _ => listing
                    .unread
                    .push(clean(&String::from_utf8_lossy(raw), 120)),
            }
        }
        listing
    }

    /// Answer to `NLST`: names, on some devices with the folder in front. It does not tell
    /// files from folders.
    pub fn of_names(bytes: &[u8], folder: &str) -> Self {
        let mut listing = Self::default();
        let folder = join(folder, "");
        for raw in lines(bytes) {
            let line = String::from_utf8_lossy(raw);
            let name = line.strip_prefix(&folder).unwrap_or(&line);
            if matches!(name, "." | "..") {
                continue;
            }
            listing.entries.push(Entry {
                name: name.into(),
                kind: Kind::File,
                size: None,
                date: String::new(),
            });
        }
        listing
    }
}

fn lines(bytes: &[u8]) -> impl Iterator<Item = &[u8]> {
    bytes
        .split(|b| *b == b'\n')
        .map(|line| line.strip_suffix(b"\r").unwrap_or(line))
        .filter(|line| !line.trim_ascii().is_empty())
}

/// The words of a line, each with what follows it.
fn words(line: &str) -> Vec<(&str, &str)> {
    let mut found = Vec::new();
    let mut rest = line.trim_start();
    while !rest.is_empty() {
        let end = rest.find(' ').unwrap_or(rest.len());
        let (word, after) = rest.split_at(end);
        found.push((word, after));
        rest = after.trim_start();
    }
    found
}

/// `-rw-r--r--  1 user group  1234 Jan 12 10:30 name`. Some servers leave out columns in
/// front of the size, so the date is looked for.
fn unix(line: &str) -> Option<Entry> {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let kind = match line.as_bytes().first()? {
        b'-' => Kind::File,
        b'd' => Kind::Folder,
        b'l' | b'b' | b'c' | b'p' | b's' => Kind::Other,
        _ => return None,
    };
    let words = words(line);
    let rights = words.first()?.0.get(1..10)?;
    if !rights.bytes().all(|b| b"rwxsStT-".contains(&b)) {
        return None;
    }
    let is_date = |at: usize| {
        let word = |n: usize| words.get(at + n).map_or("", |(word, _)| *word);
        MONTHS.contains(&word(0))
            && word(1)
                .parse::<u8>()
                .is_ok_and(|day| (1..=31).contains(&day))
            && (is_clock(word(2)) || word(2).len() == 4 && word(2).parse::<u16>().is_ok())
    };
    let at = (2..words.len()).find(|at| is_date(*at) && words[at - 1].0.parse::<u64>().is_ok())?;
    let (time, after) = words[at + 2];
    Some(Entry {
        name: name(after)?,
        kind,
        size: words[at - 1].0.parse().ok(),
        date: format!("{} {} {time}", words[at].0, words[at + 1].0),
    })
}

/// `01-12-26  10:30AM  <DIR>  name` or with a size instead of `<DIR>`.
fn dos(line: &str) -> Option<Entry> {
    let words = words(line);
    let &[(day, _), (time, _), (what, after), ..] = words.as_slice() else {
        return None;
    };
    let is_day = day.split(['-', '/']).count() == 3
        && day
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'-' | b'/'));
    if !is_day || !is_clock(time.trim_end_matches(['A', 'P', 'M', 'a', 'p', 'm'])) {
        return None;
    }
    let (kind, size) = match what {
        "<DIR>" => (Kind::Folder, None),
        size => (Kind::File, Some(size.parse().ok()?)),
    };
    // This form fills the column with spaces, so none of them belongs to the name.
    Some(Entry {
        name: name(after)?.trim_start().into(),
        kind,
        size,
        date: format!("{day} {time}"),
    })
}

/// One space separates the name; more would belong to it.
fn name(after: &str) -> Option<String> {
    let name = after.strip_prefix(' ')?;
    (!name.is_empty()).then(|| name.to_owned())
}

fn is_clock(word: &str) -> bool {
    let parts: Vec<_> = word.split(':').collect();
    let is_number = |part: &&str| part.len() <= 2 && part.parse::<u8>().is_ok_and(|n| n < 60);
    matches!(parts.len(), 2 | 3) && parts.iter().all(is_number)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, kind: Kind, size: Option<u64>, date: &str) -> Entry {
        Entry {
            name: name.into(),
            kind,
            size,
            date: date.into(),
        }
    }

    #[test]
    fn reads_the_two_usual_forms() {
        let listing = Listing::parse(
            b"total 12\r\n\
              drwxr-xr-x   2 root  root      512 Jan 12 10:30 .\r\n\
              drwxr-xr-x   2 root  root      512 Jan 12  2025 line 1\r\n\
              -rw-r--r--   1 root  root  1048576 Dec  1 09:05 Application.app\r\n\
              -rw-rw-rw-   1 7 Feb 28 2026 no group.txt\r\n\
              lrwxrwxrwx   1 root  root        9 Jan  1  1970 link -> /etc/keys\r\n\
              01-12-26  10:30AM       <DIR>          alarm\r\n\
              01/12/2026  22:30            20 my log.csv\r\n",
        );
        assert_eq!(listing.unread, [""; 0]);
        assert_eq!(
            listing.entries,
            [
                entry("line 1", Kind::Folder, Some(512), "Jan 12 2025"),
                entry("Application.app", Kind::File, Some(1 << 20), "Dec 1 09:05"),
                entry("no group.txt", Kind::File, Some(7), "Feb 28 2026"),
                entry("link -> /etc/keys", Kind::Other, Some(9), "Jan 1 1970"),
                entry("alarm", Kind::Folder, None, "01-12-26 10:30AM"),
                entry("my log.csv", Kind::File, Some(20), "01/12/2026 22:30"),
            ]
        );
    }

    #[test]
    fn other_lines_are_kept_and_nothing_is_made_up() {
        let odd = [
            "      1024    Jan-01-1980  00:00:00   Application.app",
            "Application.app",
            "-rw-r--r-- 1 root root big Jan 12 10:30 a.txt",
            "-rw-r--r-- 1 root root 12 Jan 12 10:30",
            "-rw-r--r-- 1 root root 12 Jan 32 10:30 a.txt",
            "01-12-26  10:30AM  twelve a.txt",
            "01-12-26  10:75AM  12 a.txt",
        ];
        let listing = Listing::parse(odd.join("\r\n").as_bytes());
        assert_eq!(listing.entries, []);
        assert_eq!(listing.unread, odd.map(str::trim));
        // A name in an unknown code page could not be sent back as it was.
        let listing = Listing::parse(b"-rw-r--r-- 1 a b 12 Jan 12 10:30 \xE7.txt\r\n");
        assert_eq!((listing.entries.len(), listing.unread.len()), (0, 1));
    }

    #[test]
    fn names_may_come_with_their_folder() {
        let names =
            b".\r\n..\r\n/usr/App/Application.app\r\nApplication.crc\r\n/usr/Apple\r\n/x\r\n";
        let listing = Listing::of_names(names, "/usr/App");
        let names: Vec<_> = listing.entries.iter().map(|e| e.name.as_str()).collect();
        // The last two lie somewhere else, and a name with a slash is never asked for.
        let wanted = ["Application.app", "Application.crc", "/usr/Apple", "/x"];
        assert_eq!(names, wanted);
    }
}
