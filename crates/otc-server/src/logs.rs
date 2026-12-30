//! The log of the service, which has no window: one file for each day.

use std::{
    fs::{self, File},
    io::{self, Write},
    path::PathBuf,
};

use jiff::{ZonedDateTime, civil::Date};

/// Days that are kept.
const KEPT: usize = 14;

/// Appends to the file of the day and removes the oldest ones.
pub struct DailyLog {
    folder: PathBuf,
    today: Option<(Date, File)>,
}

impl DailyLog {
    pub fn new(folder: PathBuf) -> Self {
        Self {
            folder,
            today: None,
        }
    }

    fn write_on(&mut self, day: Date, text: &[u8]) -> io::Result<()> {
        let is_new = !matches!(&self.today, Some((of, _)) if *of == day);
        if is_new {
            fs::create_dir_all(&self.folder)?;
            let path = self.folder.join(format!("otcenter-{day}.log"));
            let file = File::options().create(true).append(true).open(path)?;
            self.today = Some((day, file));
            self.remove_old()?;
        }
        match &mut self.today {
            Some((_, file)) => file.write_all(text),
            None => Ok(()),
        }
    }

    /// Only files with our own names; a person may have put something beside them.
    fn remove_old(&self) -> io::Result<()> {
        let mut days: Vec<Date> = fs::read_dir(&self.folder)?
            .filter_map(|entry| {
                let name = entry.ok()?.file_name();
                let day = name.to_str()?.strip_prefix("otcenter-")?;
                let day = day.strip_suffix(".log")?;
                day.parse().ok().filter(|d: &Date| d.to_string() == day)
            })
            .collect();
        days.sort_unstable();
        let old = days.len().saturating_sub(KEPT);
        for day in &days[..old] {
            fs::remove_file(self.folder.join(format!("otcenter-{day}.log")))?;
        }
        Ok(())
    }
}

impl Write for DailyLog {
    /// A full disk must not stop the server, so nobody hears of an error here.
    fn write(&mut self, text: &[u8]) -> io::Result<usize> {
        let _ = self.write_on(ZonedDateTime::now().date(), text);
        Ok(text.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_weeks_are_kept_and_other_files_stay() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("logs");
        fs::create_dir(&folder).unwrap();
        for other in ["notes.txt", "otcenter-old.log", "otcenter-2020-1-1.log"] {
            fs::write(folder.join(other), "x").unwrap();
        }
        let begin = jiff::civil::date(2026, 12, 25);
        let day = |n: i64| begin.checked_add(jiff::Span::new().days(n)).unwrap();
        let mut log = DailyLog::new(folder.clone());
        for n in 0..20 {
            log.write_on(day(n), b"one\n").unwrap();
            log.write_on(day(n), b"two\n").unwrap();
        }
        let is_there = |n| folder.join(format!("otcenter-{}.log", day(n))).exists();
        assert_eq!((0..20).filter(|n| is_there(*n)).count(), KEPT);
        assert!(!is_there(5) && is_there(6) && is_there(19));
        assert_eq!(fs::read_dir(&folder).unwrap().count(), KEPT + 3);

        // A server that starts again goes on in the same file.
        DailyLog::new(folder.clone())
            .write_on(day(19), b"three\n")
            .unwrap();
        let text = fs::read_to_string(folder.join("otcenter-2027-01-13.log")).unwrap();
        assert_eq!(text, "one\ntwo\nthree\n");
    }
}
