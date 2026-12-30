use std::fmt;

/// Why a command did not work: the text is for people, the number for the setup program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failed {
    pub code: u8,
    pub text: String,
}

impl Failed {
    pub const OTHER: u8 = 1;
    // 2 belongs to a command line that makes no sense.
    pub const RIGHTS: u8 = 3;
    pub const NOT_INSTALLED: u8 = 4;
    /// Another OTCenter works with the same data folder.
    pub const IN_USE: u8 = 5;
    pub const NOT_RUNNING: u8 = 6;
    /// The service did not start or stop in time, or ended at once.
    pub const NO_START: u8 = 7;
    /// Another program has the address of the server.
    pub const ADDRESS: u8 = 8;

    /// The same in Turkish and in English.
    pub fn new(code: u8, turkish: impl fmt::Display, english: impl fmt::Display) -> Self {
        Self {
            code,
            text: format!("{turkish}\n{english}"),
        }
    }

    /// Something that has only a technical text.
    pub fn other(e: impl fmt::Display) -> Self {
        Self::new(Self::OTHER, format!("Hata: {e}"), format!("Error: {e}"))
    }
}

impl fmt::Display for Failed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl<E: std::error::Error> From<E> for Failed {
    fn from(e: E) -> Self {
        Self::other(e)
    }
}
