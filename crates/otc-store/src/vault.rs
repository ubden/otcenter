use std::{fs, path::Path};

use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit, Payload},
};
use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};

use crate::{StoreError, StoreResult, new_id, set_setting, setting, users::random_bytes};

const KEY_FILE: &str = "master.key";
const RECOVERY_FILE: &str = "recovery.key";
/// Crockford base32: no I, L, O or U, so a printed code can be typed back.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// Encrypts device passwords and derives the backup repository password.
///
/// The master key lies in the data folder, sealed to this computer on Windows. A second
/// copy is sealed with the recovery code the administrator prints during setup; without
/// that code nobody can read the backups on another computer.
#[derive(Clone)]
pub struct Vault {
    key: [u8; 32],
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
    /// Creates the key on first start, otherwise opens it.
    pub fn open(dir: &Path) -> StoreResult<Self> {
        let path = dir.join(KEY_FILE);
        if path.exists() {
            let key = machine::open(&fs::read(&path)?)?;
            return Ok(Self {
                key: key
                    .try_into()
                    .map_err(|_| StoreError::Crypto("key file is damaged"))?,
            });
        }
        let vault = Self {
            key: random_bytes()?,
        };
        vault.write_key(dir)?;
        Ok(vault)
    }

    fn write_key(&self, dir: &Path) -> StoreResult<()> {
        fs::create_dir_all(dir)?;
        let path = dir.join(KEY_FILE);
        fs::write(&path, machine::seal(&self.key)?)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
        }
        Ok(())
    }

    /// Makes a new recovery code; an older one stops working.
    pub fn create_recovery_code(&self, dir: &Path) -> StoreResult<String> {
        let raw = random_bytes::<40>()?;
        let code: String = raw
            .iter()
            .map(|b| ALPHABET[(b & 31) as usize] as char)
            .collect();
        fs::write(
            dir.join(RECOVERY_FILE),
            seal(&code_key(&code)?, b"recovery", &self.key)?,
        )?;
        Ok(code
            .as_bytes()
            .chunks(5)
            .map(|c| String::from_utf8_lossy(c).into_owned())
            .collect::<Vec<_>>()
            .join("-"))
    }

    /// Rebuilds the key on a new computer from the data folder and the printed code.
    pub fn recover(dir: &Path, code: &str) -> StoreResult<Self> {
        let key = unseal(
            &code_key(code)?,
            b"recovery",
            &fs::read(dir.join(RECOVERY_FILE))?,
        )?;
        let vault = Self {
            key: key
                .try_into()
                .map_err(|_| StoreError::Crypto("recovery file is damaged"))?,
        };
        vault.write_key(dir)?;
        Ok(vault)
    }

    /// A password for one purpose, stable for the life of the master key.
    pub fn derive(&self, purpose: &str) -> String {
        let mut h = Sha256::new();
        h.update(b"otcenter-derive-v1:");
        h.update(self.key);
        h.update(purpose.as_bytes());
        h.finalize().iter().map(|b| format!("{b:02x}")).collect()
    }

    pub fn put(&self, c: &Connection, plain: &str) -> StoreResult<String> {
        let id = new_id();
        // Binding the id stops a stored secret from being moved to another record.
        c.execute(
            "INSERT INTO secret (id, ciphertext) VALUES (?1, ?2)",
            params![id, seal(&self.key, id.as_bytes(), plain.as_bytes())?],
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
        String::from_utf8(unseal(&self.key, id.as_bytes(), &data)?)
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
