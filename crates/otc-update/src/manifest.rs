use base64::{Engine, prelude::BASE64_STANDARD};
use ring::signature::{ED25519, UnparsedPublicKey};
use serde::Deserialize;

use crate::{Key, Refused, Version};

/// Longest manifest in bytes.
pub const LONGEST: usize = 64 * 1024;
/// Largest setup in bytes.
pub const LARGEST: u64 = 500 << 20;

/// What a release says about itself. Only [`Manifest::open`] makes one, so it is always
/// signed.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Manifest {
    pub version: Version,
    /// Day of the release as it was written, such as `2027-01-15`.
    pub released: String,
    pub setup: Setup,
    pub notes: Notes,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Setup {
    /// Always the one that belongs to the version, so it is safe as the name of a file.
    pub name: String,
    pub size: u64,
    pub sha256: [u8; 32],
}

/// What is new, one sentence each.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Notes {
    pub tr: Vec<String>,
    pub en: Vec<String>,
}

#[derive(Deserialize)]
struct Raw {
    product: String,
    version: String,
    released: String,
    windows: RawSetup,
    #[serde(default)]
    notes: Notes,
}

#[derive(Deserialize)]
struct RawSetup {
    name: String,
    size: u64,
    sha256: String,
}

impl Manifest {
    /// Looks at the signature first. Nothing of an unsigned file is read.
    pub fn open(bytes: &[u8], signature: &str, keys: &[Key]) -> Result<Self, Refused> {
        if bytes.len() > LONGEST {
            return Err(Refused::TooLong);
        }
        if keys.is_empty() {
            return Err(Refused::NoKey);
        }
        let signature = BASE64_STANDARD.decode(signature.trim());
        let signature = signature.map_err(|_| Refused::Signature)?;
        let fits = |key: &Key| {
            let key = UnparsedPublicKey::new(&ED25519, key.0);
            key.verify(bytes, &signature).is_ok()
        };
        if !keys.iter().any(fits) {
            return Err(Refused::Signature);
        }
        let raw = serde_json::from_slice(bytes).map_err(|e| Refused::Content(e.to_string()))?;
        Self::of(raw)
    }

    fn of(raw: Raw) -> Result<Self, Refused> {
        let wrong = |text: &str| Err(Refused::Content(text.into()));
        if raw.product != "OTCenter" {
            return wrong("it is for another product");
        }
        let version: Version = raw.version.parse()?;
        if raw.windows.name != version.setup() {
            return wrong("the name of the setup does not fit the version");
        }
        if !(1..=LARGEST).contains(&raw.windows.size) {
            return wrong("the size of the setup is not possible");
        }
        let Some(sha256) = digest(&raw.windows.sha256) else {
            return wrong("the SHA-256 is not 64 small hexadecimal digits");
        };
        Ok(Self {
            version,
            released: raw.released,
            setup: Setup {
                name: raw.windows.name,
                size: raw.windows.size,
                sha256,
            },
            notes: raw.notes,
        })
    }

    /// `false` also when `own` is no version of a release.
    pub fn is_newer_than(&self, own: &str) -> bool {
        own.parse().is_ok_and(|own: Version| self.version > own)
    }
}

fn digest(hex: &str) -> Option<[u8; 32]> {
    let is_plain = |b: u8| matches!(b, b'0'..=b'9' | b'a'..=b'f');
    if hex.len() != 64 || !hex.bytes().all(is_plain) {
        return None;
    }
    let mut out = [0; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use ring::{
        rand::SystemRandom,
        signature::{Ed25519KeyPair, KeyPair},
    };
    use serde_json::{Value, json};

    use super::*;

    fn pair() -> Ed25519KeyPair {
        let document = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new()).unwrap();
        Ed25519KeyPair::from_pkcs8(document.as_ref()).unwrap()
    }

    fn public(pair: &Ed25519KeyPair) -> Key {
        Key(pair.public_key().as_ref().try_into().unwrap())
    }

    fn sign(pair: &Ed25519KeyPair, bytes: &[u8]) -> String {
        BASE64_STANDARD.encode(pair.sign(bytes))
    }

    fn good() -> Value {
        json!({
            "product": "OTCenter",
            "version": "0.2.0",
            "released": "2027-01-15",
            "windows": {
                "name": "OTCenter-0.2.0-setup.exe",
                "size": 16_521_690,
                "sha256": "0a".repeat(32),
            },
            "notes": { "tr": ["Yeni"], "en": ["New"] },
        })
    }

    #[test]
    fn a_signed_manifest_is_read() {
        let pair = pair();
        let bytes = good().to_string().into_bytes();
        let signature = format!("{}\r\n", sign(&pair, &bytes));
        let m = Manifest::open(&bytes, &signature, &[public(&pair)]).unwrap();
        assert_eq!(m.version.to_string(), "0.2.0");
        assert_eq!(m.setup.sha256, [10; 32]);
        assert_eq!(m.notes.tr, ["Yeni"]);
        assert!(m.is_newer_than("0.1.9"));
        for own in ["0.2.0", "0.10.0", "1.0.0", "unknown", ""] {
            assert!(!m.is_newer_than(own), "{own}");
        }
    }

    #[test]
    fn only_a_known_key_counts() {
        let (old, new, foreign) = (pair(), pair(), pair());
        let bytes = good().to_string().into_bytes();
        let open = |signature: &str, keys: &[Key]| Manifest::open(&bytes, signature, keys);
        let both = [public(&old), public(&new)];
        // While a key is being changed there are two of them.
        assert!(open(&sign(&old, &bytes), &both).is_ok());
        assert!(open(&sign(&new, &bytes), &both).is_ok());
        let refused = Err(Refused::Signature);
        assert_eq!(open(&sign(&foreign, &bytes), &both), refused);
        assert_eq!(open(&sign(&old, b"something else"), &both), refused);
        assert_eq!(open("", &both), refused);
        assert_eq!(open("not base64", &both), refused);
        assert_eq!(open(&BASE64_STANDARD.encode([0; 64]), &both), refused);
        assert_eq!(open(&sign(&old, &bytes), &[]), Err(Refused::NoKey));
    }

    #[test]
    fn a_changed_byte_is_noticed_before_the_content_is_read() {
        let pair = pair();
        let mut bytes = good().to_string().into_bytes();
        let signature = sign(&pair, &bytes);
        bytes[0] = b'x';
        let opened = Manifest::open(&bytes, &signature, &[public(&pair)]);
        assert_eq!(opened, Err(Refused::Signature));
    }

    #[test]
    fn a_long_manifest_is_not_even_checked() {
        let pair = pair();
        let mut bytes = good().to_string().into_bytes();
        bytes.resize(LONGEST + 1, b' ');
        let signature = sign(&pair, &bytes);
        let keys = [public(&pair)];
        assert_eq!(
            Manifest::open(&bytes, &signature, &keys),
            Err(Refused::TooLong)
        );
        bytes.pop();
        let signature = sign(&pair, &bytes);
        assert!(Manifest::open(&bytes, &signature, &keys).is_ok());
    }

    #[test]
    fn a_signature_does_not_excuse_nonsense() {
        let pair = pair();
        let keys = [public(&pair)];
        let open = |bytes: &[u8]| Manifest::open(bytes, &sign(&pair, bytes), &keys);
        let with = |change: &dyn Fn(&mut Value)| {
            let mut value = good();
            change(&mut value);
            open(value.to_string().as_bytes())
        };
        assert!(with(&|m| m["linux"] = json!({ "name": "later" })).is_ok());
        assert!(with(&|m| drop(m.as_object_mut().unwrap().remove("notes"))).is_ok());
        let changes: [&dyn Fn(&mut Value); 13] = [
            &|m| m["product"] = json!("OTCenter Bridge"),
            &|m| m["version"] = json!("0.2"),
            &|m| m["version"] = json!("0.3.0"),
            &|m| m["version"] = json!("0.2.0/../x"),
            &|m| m["windows"]["name"] = json!("..\\OTCenter-0.2.0-setup.exe"),
            &|m| m["windows"]["name"] = json!("otcenter-0.2.0-setup.exe"),
            &|m| m["windows"]["size"] = json!(0),
            &|m| m["windows"]["size"] = json!(-1),
            &|m| m["windows"]["size"] = json!(LARGEST + 1),
            &|m| m["windows"]["sha256"] = json!("0A".repeat(32)),
            &|m| m["windows"]["sha256"] = json!("0a".repeat(31)),
            &|m| m["windows"]["sha256"] = json!("é".repeat(32)),
            &|m| m["windows"] = json!([]),
        ];
        for (i, change) in changes.iter().enumerate() {
            let opened = with(change);
            assert!(matches!(opened, Err(Refused::Content(_))), "{i}");
        }
        for bytes in [&b""[..], b"[]", b"null", b"{} {}", b"\xff"] {
            assert!(matches!(open(bytes), Err(Refused::Content(_))));
        }
    }
}
