//! What a command says to whoever has called it.

use std::{
    fmt::Display,
    io::{self, Write},
};

/// One line in Turkish and one in English. The setup that has called the command may have been
/// ended by force, and `println!` would then end the work in the middle as well.
pub fn tell(turkish: impl Display, english: impl Display) {
    write(io::stdout(), turkish, english);
}

/// The same for what is wrong, but does not stop the work.
pub fn warn(turkish: impl Display, english: impl Display) {
    write(io::stderr(), turkish, english);
}

fn write(mut to: impl Write, turkish: impl Display, english: impl Display) {
    let _ = writeln!(to, "{turkish}\n{english}");
}

#[cfg(test)]
mod tests {
    use std::{
        io::{BufRead, BufReader, Read},
        process::{Command, Stdio},
    };

    use super::*;

    const ALONE: &str = "OTCENTER_TEST_ALONE";
    /// The test program would end with another code after a panic.
    const WENT_ON: i32 = 42;

    #[test]
    fn work_goes_on_when_nobody_listens_any_more() {
        if std::env::var_os(ALONE).is_some() {
            println!("here");
            // Until the other one is gone
            let _ = io::stdin().read_to_end(&mut vec![]);
            for _ in 0..2 {
                tell("çalışıyor", "at work");
                warn("eksik", "missing");
            }
            std::process::exit(WENT_ON);
        }
        let mut work = Command::new(std::env::current_exe().unwrap())
            .args(["work_goes_on_when_nobody_listens_any_more", "--nocapture"])
            .env(ALONE, "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut said = BufReader::new(work.stdout.take().unwrap()).lines();
        assert!(said.any(|line| line.unwrap().contains("here")));
        drop((said, work.stderr.take(), work.stdin.take()));
        assert_eq!(work.wait().unwrap().code(), Some(WENT_ON));
    }
}
