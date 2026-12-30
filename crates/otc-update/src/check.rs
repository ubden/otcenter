use ring::digest::{Context, SHA256};

use crate::{Refused, manifest::Setup};

/// Compares a setup with its manifest while it is being copied, piece by piece.
pub struct Check {
    wanted: [u8; 32],
    left: u64,
    sha256: Context,
}

impl Check {
    pub fn new(setup: &Setup) -> Self {
        Self {
            wanted: setup.sha256,
            left: setup.size,
            sha256: Context::new(&SHA256),
        }
    }

    /// To be asked before the piece is written: a file that is longer than promised must not
    /// fill the disk.
    pub fn take(&mut self, piece: &[u8]) -> Result<(), Refused> {
        let left = self.left.checked_sub(piece.len() as u64);
        self.left = left.ok_or(Refused::File("it is longer"))?;
        self.sha256.update(piece);
        Ok(())
    }

    pub fn finish(self) -> Result<(), Refused> {
        if self.left > 0 {
            return Err(Refused::File("it is shorter"));
        }
        match self.sha256.finish().as_ref() == self.wanted {
            true => Ok(()),
            false => Err(Refused::File("it has another content")),
        }
    }
}

#[cfg(test)]
mod tests {
    use ring::digest::digest;

    use super::*;

    fn setup(content: &[u8]) -> Setup {
        Setup {
            name: "OTCenter-1.0.0-setup.exe".into(),
            size: content.len() as u64,
            sha256: digest(&SHA256, content).as_ref().try_into().unwrap(),
        }
    }

    fn copy(promised: &[u8], pieces: &[&[u8]]) -> Result<(), Refused> {
        let mut check = Check::new(&setup(promised));
        pieces.iter().try_for_each(|piece| check.take(piece))?;
        check.finish()
    }

    #[test]
    fn only_the_promised_file_passes() {
        assert_eq!(copy(b"program", &[b"pro", b"", b"gram"]), Ok(()));
        let refused = |why| Err(Refused::File(why));
        assert_eq!(
            copy(b"program", &[b"program", b"s"]),
            refused("it is longer")
        );
        assert_eq!(copy(b"program", &[b"pro"]), refused("it is shorter"));
        assert_eq!(
            copy(b"program", &[b"problem"]),
            refused("it has another content")
        );
    }
}
