use std::{
    fs,
    io::{self, Write},
    path::Path,
    sync::{Arc, RwLock},
};

use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit, Payload},
};
use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};

use crate::{StoreError, StoreResult, new_id, set_setting, setting, users::random_bytes};

const KEY_FILE: &str = "master.key";
pub const RECOVERY_FILE: &str = "recovery.key";
/// Setting with the hash of the recovery file as it was made.
const RECOVERY_HASH: &str = "recovery_sha256";
/// Crockford base32: no I, L, O or U, so a printed code can be typed back.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// Encrypts device passwords and derives the backup repository password.
///
/// The master key lies in the data folder, sealed to this computer on Windows. A second
/// copy is sealed with the recovery code the administrator prints during setup; without
/// that code nobody can read the backups on another computer.
#[derive(Clone)]
pub struct Vault {
    /// Shared by all clones, because a restore replaces it while the server runs.
    key: Arc<RwLock<[u8; 32]>>,
}

/// Whether this can be a recovery file at all: nonce, key and check value.
pub fn looks_like_recovery(file: &[u8]) -> bool {
    file.len() == 24 + 32 + 16
}

fn recovery_hash(file: &[u8]) -> String {
    let hash = Sha256::digest(file);
    hash.iter().map(|b| format!("{b:02x}")).collect()
}

/// Stores what the recovery file of this installation is from now on.
pub fn note_recovery(c: &Connection, file: &[u8]) -> StoreResult<()> {
    set_setting(c, RECOVERY_HASH, &recovery_hash(file))
}

/// Whether this is the recovery file as it was made. `None` for an installation from before its
/// hash was kept.
pub fn is_recovery_sound(c: &Connection, file: &[u8]) -> StoreResult<Option<bool>> {
    let known: Option<String> = setting(c, RECOVERY_HASH)?;
    Ok(known.map(|known| known == recovery_hash(file)))
}

/// Writes a key file. It is on the disk before it takes the place of the old one, so a power cut
/// leaves one of the two and never a half.
fn write_whole(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let temp = path.with_extension("new");
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(&temp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    fs::rename(temp, path)
}

fn seal(key: &[u8; 32], context: &[u8], plain: &[u8]) -> StoreResult<Vec<u8>> {
    let nonce = random_bytes::<24>()?;
    let cipher = XChaCha20Poly1305::new(key.into());
    let sealed = cipher
        .encrypt(
            &XNonce::from(nonce),
            Payload {
                msg: plain,
                aad: context,
            },
        )
        .map_err(|_| StoreError::Crypto("encrypt"))?;
    Ok([&nonce[..], &sealed].concat())
}

fn unseal(key: &[u8; 32], context: &[u8], data: &[u8]) -> StoreResult<Vec<u8>> {
    let (nonce, sealed) = data
        .split_first_chunk::<24>()
        .ok_or(StoreError::Crypto("sealed data is too short"))?;
    XChaCha20Poly1305::new(key.into())
        .decrypt(
            &XNonce::from(*nonce),
            Payload {
                msg: sealed,
                aad: context,
            },
        )
        .map_err(|_| StoreError::Crypto("wrong key or damaged data"))
}

fn code_key(code: &str) -> StoreResult<[u8; 32]> {
    let clean: String = code
        .to_uppercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| match c {
            'O' => '0',
            'I' | 'L' => '1',
            c => c,
        })
        .collect();
    if clean.len() != 40 || !clean.bytes().all(|b| ALPHABET.contains(&b)) {
        return Err(StoreError::Invalid("recovery_code"));
    }
    // The code carries 200 random bits, so a plain hash is enough to turn it into a key.
    Ok(Sha256::digest(format!("otcenter-recovery-v1:{clean}")).into())
}

impl Vault {
    fn with(key: Vec<u8>, damaged: &'static str) -> StoreResult<Self> {
        let key: [u8; 32] = key.try_into().map_err(|_| StoreError::Crypto(damaged))?;
        Ok(Self {
            key: Arc::new(key.into()),
        })
    }

    fn key(&self) -> [u8; 32] {
        *self.key.read().unwrap_or_else(|p| p.into_inner())
    }

    /// Creates the key on first start, otherwise opens it.
    pub fn open(dir: &Path) -> StoreResult<Self> {
        let path = dir.join(KEY_FILE);
        if path.exists() {
            let key = machine::open(&fs::read(&path)?)?;
            return Self::with(key, "key file is damaged");
        }
        let vault = Self {
            key: Arc::new(random_bytes()?.into()),
        };
        vault.write_key(dir)?;
        Ok(vault)
    }

    fn write_key(&self, dir: &Path) -> StoreResult<()> {
        fs::create_dir_all(dir)?;
        let sealed = machine::seal(&self.key())?;
        Ok(write_whole(&dir.join(KEY_FILE), &sealed)?)
    }

    /// Makes a new recovery code and stores what its file is. When the work ends between the
    /// two, the file does not fit the hash and goes to no second copy. Nobody has seen its code
    /// then, and the next new code puts it right.
    pub fn new_recovery_code(&self, c: &Connection, dir: &Path) -> StoreResult<String> {
        let code = self.create_recovery_code(dir)?;
        note_recovery(c, &fs::read(dir.join(RECOVERY_FILE))?)?;
        Ok(code)
    }

    /// Makes a new recovery code; the file here no longer opens with an older one.
    pub fn create_recovery_code(&self, dir: &Path) -> StoreResult<String> {
        let raw = random_bytes::<40>()?;
        let code: String = raw
            .iter()
            .map(|b| ALPHABET[(b & 31) as usize] as char)
            .collect();
        let sealed = seal(&code_key(&code)?, b"recovery", &self.key())?;
        write_whole(&dir.join(RECOVERY_FILE), &sealed)?;
        Ok(code
            .as_bytes()
            .chunks(5)
            .map(|c| String::from_utf8_lossy(c).into_owned())
            .collect::<Vec<_>>()
            .join("-"))
    }

    /// Rebuilds the key on a new computer from the data folder and the printed code.
    pub fn recover(dir: &Path, code: &str) -> StoreResult<Self> {
        let vault = Self::from_recovery(&fs::read(dir.join(RECOVERY_FILE))?, code)?;
        vault.write_key(dir)?;
        Ok(vault)
    }

    /// Opens the content of a recovery file. Writes nothing.
    pub fn from_recovery(file: &[u8], code: &str) -> StoreResult<Self> {
        let key = unseal(&code_key(code)?, b"recovery", file)?;
        Self::with(key, "recovery file is damaged")
    }

    /// Goes on with the key of another installation, whose recovery file this is.
    pub fn become_other(&self, dir: &Path, other: &Self, recovery: &[u8]) -> StoreResult<()> {
        fs::create_dir_all(dir)?;
        write_whole(&dir.join(RECOVERY_FILE), recovery)?;
        other.write_key(dir)?;
        *self.key.write().unwrap_or_else(|p| p.into_inner()) = other.key();
        Ok(())
    }

    /// A password for one purpose, stable for the life of the master key.
    pub fn derive(&self, purpose: &str) -> String {
        let mut h = Sha256::new();
        h.update(b"otcenter-derive-v1:");
        h.update(self.key());
        h.update(purpose.as_bytes());
        h.finalize().iter().map(|b| format!("{b:02x}")).collect()
    }

    pub fn put(&self, c: &Connection, plain: &str) -> StoreResult<String> {
        let id = new_id();
        // Binding the id stops a stored secret from being moved to another record.
        c.execute(
            "INSERT INTO secret (id, ciphertext) VALUES (?1, ?2)",
            params![id, seal(&self.key(), id.as_bytes(), plain.as_bytes())?],
        )?;
        Ok(id)
    }

    /// A secret of this installation, such as a private key: made at its first use and then
    /// always the same one.
    pub fn own(
        &self,
        c: &mut Connection,
        name: &str,
        make: impl FnOnce() -> StoreResult<String>,
    ) -> StoreResult<String> {
        if let Some(id) = setting::<String>(c, name)? {
            return self.get(c, &id);
        }
        let secret = make()?;
        let tx = c.transaction()?;
        set_setting(&tx, name, &self.put(&tx, &secret)?)?;
        tx.commit()?;
        Ok(secret)
    }

    pub fn get(&self, c: &Connection, id: &str) -> StoreResult<String> {
        let data: Vec<u8> = c
            .query_row("SELECT ciphertext FROM secret WHERE id = ?1", [id], |r| {
                r.get(0)
            })
            .optional()?
            .ok_or(StoreError::NotFound("secret"))?;
        String::from_utf8(unseal(&self.key(), id.as_bytes(), &data)?)
            .map_err(|_| StoreError::Crypto("not text"))
    }
}

#[cfg(windows)]
mod machine {
    //! Seals the key to this computer with the Windows data protection API.
    use windows::Win32::{
        Foundation::{HLOCAL, LocalFree},
        Security::Cryptography::{
            CRYPT_INTEGER_BLOB, CRYPTPROTECT_LOCAL_MACHINE, CRYPTPROTECT_UI_FORBIDDEN,
            CryptProtectData, CryptUnprotectData,
        },
    };

    use crate::{StoreError, StoreResult};

    fn blob(data: &[u8]) -> CRYPT_INTEGER_BLOB {
        CRYPT_INTEGER_BLOB {
            cbData: data.len() as u32,
            pbData: data.as_ptr().cast_mut(),
        }
    }

    fn take(out: CRYPT_INTEGER_BLOB) -> Vec<u8> {
        // SAFETY: on success the API returns a buffer of `cbData` bytes that we must free with LocalFree.
        unsafe {
            let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
            LocalFree(Some(HLOCAL(out.pbData.cast())));
            v
        }
    }

    pub fn seal(plain: &[u8]) -> StoreResult<Vec<u8>> {
        let mut out = CRYPT_INTEGER_BLOB::default();
        // Machine scope, because the service and an administrator's console run as different users.
        let flags = CRYPTPROTECT_LOCAL_MACHINE | CRYPTPROTECT_UI_FORBIDDEN;
        // SAFETY: the input blob outlives the call and is only read; `out` is a valid destination.
        unsafe { CryptProtectData(&blob(plain), None, None, None, None, flags, &mut out) }
            .map_err(|_| StoreError::Crypto("Windows refused to protect the key"))?;
        Ok(take(out))
    }

    pub fn open(sealed: &[u8]) -> StoreResult<Vec<u8>> {
        let mut out = CRYPT_INTEGER_BLOB::default();
        // SAFETY: as in `seal`.
        unsafe {
            CryptUnprotectData(
                &blob(sealed),
                None,
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        }
        .map_err(|_| {
            StoreError::Crypto("key belongs to another computer; use the recovery code")
        })?;
        Ok(take(out))
    }
}

#[cfg(not(windows))]
mod machine {
    use crate::StoreResult;

    pub fn seal(plain: &[u8]) -> StoreResult<Vec<u8>> {
        Ok(plain.to_vec())
    }
    pub fn open(sealed: &[u8]) -> StoreResult<Vec<u8>> {
        Ok(sealed.to_vec())
    }
}
