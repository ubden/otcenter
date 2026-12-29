//! What a person entered for the connection.

use std::sync::Arc;

use otc_core::{DriverError, DriverResult, Endpoint, sha256_hex};
use russh::keys::{Algorithm, PrivateKey, decode_secret_key};

use super::text::clean;

const MAX_FOLDERS: usize = 16;
const MAX_FOLDER: usize = 200;

pub struct Settings {
    pub user: String,
    /// `None` without credentials; the host key is still looked at then.
    pub login: Option<Login>,
    /// `SHA256:...` as `ssh-keygen -l` prints it.
    pub host_key: Option<String>,
    pub folders: Vec<String>,
}

pub enum Login {
    Password(String),
    Key(Arc<PrivateKey>),
}

impl Settings {
    pub fn of(ep: &Endpoint) -> DriverResult<Self> {
        let option = |key: &str| ep.options.get(key).map_or("", |v| v.trim());
        let user = ep.credentials.as_ref().map_or("", |c| c.username.trim());
        let secret = ep.credentials.as_ref().map_or("", |c| c.password.as_str());
        Ok(Self {
            user: user.into(),
            login: match user.is_empty() || secret.is_empty() {
                true => None,
                false => Some(login(secret)?),
            },
            host_key: host_key(option("host_key"))?,
            folders: folders(option("folders"))?,
        })
    }

    /// The same for two calls that may share a connection. Holds no secret.
    pub fn key(&self, ep: &Endpoint) -> String {
        let secret = ep.credentials.as_ref().map_or("", |c| c.password.as_str());
        [
            &ep.host,
            &ep.port.unwrap_or(super::PORT).to_string(),
            &self.user,
            &sha256_hex(secret.as_bytes()),
            self.host_key.as_deref().unwrap_or(""),
        ]
        .join("\n")
    }
}

fn wrong(what: &str) -> DriverError {
    DriverError::Precondition(what.into())
}

fn login(secret: &str) -> DriverResult<Login> {
    if secret.contains("PuTTY-User-Key-File") {
        return Err(wrong(
            "keys in PuTTY format cannot be used; export the key in OpenSSH format with PuTTYgen",
        ));
    }
    let Some(start) = secret.find("-----BEGIN ") else {
        return Ok(Login::Password(secret.into()));
    };
    let unusable = || {
        wrong(
            "the key cannot be read; needed is the complete private key of type Ed25519 in OpenSSH format",
        )
    };
    let body = secret[start..]
        .strip_prefix("-----BEGIN OPENSSH PRIVATE KEY-----")
        .and_then(|rest| rest.split_once("-----END OPENSSH PRIVATE KEY-----"))
        .ok_or_else(unusable)?
        .0;
    // A password field takes the line breaks out of a pasted key, so they are made anew.
    let body: Vec<char> = body.chars().filter(|c| !c.is_whitespace()).collect();
    let mut pem = String::from("-----BEGIN OPENSSH PRIVATE KEY-----\n");
    for line in body.chunks(70) {
        pem.extend(line);
        pem.push('\n');
    }
    pem.push_str("-----END OPENSSH PRIVATE KEY-----\n");
    let locked =
        || wrong("the key has a passphrase; make a key of its own without one for this account");
    match decode_secret_key(&pem, None) {
        Ok(key) if key.is_encrypted() => Err(locked()),
        Ok(key) if key.algorithm() == Algorithm::Ed25519 => Ok(Login::Key(Arc::new(key))),
        Err(russh::keys::Error::KeyIsEncrypted) => Err(locked()),
        _ => Err(unusable()),
    }
}

/// Takes the bare fingerprint or the whole line that `ssh-keygen -lf` prints.
fn host_key(typed: &str) -> DriverResult<Option<String>> {
    if typed.is_empty() {
        return Ok(None);
    }
    let found = typed
        .split_whitespace()
        .filter_map(|word| word.strip_prefix("SHA256:"))
        .map(|print| print.trim_end_matches('='))
        .find(|print| {
            print.len() == 43
                && print
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/')
        });
    match found {
        Some(print) => Ok(Some(format!("SHA256:{print}"))),
        None => Err(wrong(
            "option host_key: a fingerprint starts with SHA256: and has 43 more characters",
        )),
    }
}

fn folders(typed: &str) -> DriverResult<Vec<String>> {
    let mut found: Vec<String> = Vec::new();
    let parts = typed.split([',', ';', '\n']).map(str::trim);
    for folder in parts.filter(|f| !f.is_empty()) {
        let folder = match folder.trim_end_matches('/') {
            "" => "/",
            rest => rest,
        };
        let refuse = |why: &str| {
            Err(wrong(&format!(
                "option folders: '{}' {why}",
                clean(folder, 80)
            )))
        };
        if !folder.starts_with('/')
            || folder.len() > MAX_FOLDER
            || folder.chars().any(char::is_control)
            || folder[1..]
                .split('/')
                .any(|part| matches!(part, "" | "." | ".."))
        {
            return refuse("is not a complete path such as /home/pi/program");
        }
        let top = folder[1..].split('/').next().unwrap_or("");
        if matches!(top, "proc" | "sys" | "dev" | "run") {
            return refuse("holds no files of a program");
        }
        if !found.iter().any(|f| f == folder) {
            found.push(folder.into());
        }
    }
    if found.len() > MAX_FOLDERS {
        return Err(wrong(&format!(
            "option folders: at most {MAX_FOLDERS} folders"
        )));
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use russh::keys::ssh_key::{LineEnding, private::Ed25519Keypair};

    use super::*;

    const PRINT: &str = "SHA256:47DEQpj8HBSa+/TImW+5JCeuQeRkm5NMpJWZG3hSuFU";

    fn made_key() -> String {
        let pair = Ed25519Keypair::from_seed(&[7; 32]);
        let key = PrivateKey::from(pair);
        key.to_openssh(LineEnding::LF).unwrap().to_string()
    }

    #[test]
    fn a_key_survives_a_password_field() {
        let key = made_key();
        for typed in [
            key.clone(),
            key.replace('\n', ""),
            key.replace('\n', " "),
            key.replace('\n', "\r\n"),
            format!("\n  {key}\n"),
        ] {
            assert!(matches!(login(&typed), Ok(Login::Key(_))));
        }
        assert!(matches!(login("plain words"), Ok(Login::Password(_))));
    }

    #[test]
    fn unusable_keys_are_told_without_showing_them() {
        let half = made_key()[..120].to_string();
        let rsa = "-----BEGIN RSA PRIVATE KEY-----\nMIIEsecret\n-----END RSA PRIVATE KEY-----";
        let ppk = "PuTTY-User-Key-File-3: ssh-ed25519\nsecret";
        let nonsense =
            "-----BEGIN OPENSSH PRIVATE KEY-----\nc2VjcmV0\n-----END OPENSSH PRIVATE KEY-----";
        for typed in [half.as_str(), rsa, ppk, nonsense] {
            let Err(DriverError::Precondition(why)) = login(typed) else {
                panic!("accepted")
            };
            assert!(!why.contains("secret") && !why.contains("c2Vj") && !why.contains("b3Bl"));
        }
    }

    #[test]
    fn fingerprints_are_taken_bare_or_as_a_line() {
        for typed in [
            PRINT.to_string(),
            format!("{PRINT}="),
            format!("256 {PRINT} root@press (ED25519)"),
        ] {
            assert_eq!(host_key(&typed), Ok(Some(PRINT.into())));
        }
        assert_eq!(host_key(""), Ok(None));
        for wrong in ["SHA256:short", "MD5:aa:bb", "yes", &PRINT[..49]] {
            assert!(host_key(wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn folders_are_complete_paths() {
        assert_eq!(
            folders("/home/pi/line; /opt/x/ ,/opt/x"),
            Ok(vec!["/home/pi/line".into(), "/opt/x".into()])
        );
        assert_eq!(folders(""), Ok(vec![]));
        for wrong in [
            "home/pi",
            "/",
            "//",
            "/a/../etc",
            "/a//b",
            "/proc/1",
            "/sys",
            "~/x",
            "/a\u{7}",
        ] {
            assert!(folders(wrong).is_err(), "{wrong}");
        }
        let many: Vec<String> = (0..17).map(|n| format!("/f{n}")).collect();
        assert!(folders(&many.join(",")).is_err());
    }
}
