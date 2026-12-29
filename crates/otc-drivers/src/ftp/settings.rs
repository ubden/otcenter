//! What a person entered for the connection.

use otc_core::{Ask, DriverError, DriverResult, Endpoint, OptionSpec, Text, sha256_hex};

use super::{
    place::{Place, places},
    profile::{Brand, Profile},
};
use crate::boards::sign_in::Account;

pub const PORT: u16 = 21;

pub struct Settings {
    pub profile: &'static Profile,
    pub places: Vec<Place>,
    /// Encryption is wanted, with the SHA-256 of the certificate if somebody entered it.
    pub tls: Option<Option<String>>,
    /// The device may open the data connection to this computer.
    pub active: bool,
    pub user: String,
    pub password: String,
}

impl Settings {
    pub fn of(ep: &Endpoint, profiles: &'static [Profile]) -> DriverResult<Self> {
        let option = |key: &str| ep.options.get(key).map_or("", |v| v.trim());
        let profile = match profiles {
            [only] => only,
            several => several
                .iter()
                .find(|p| key_of(p.brand) == option("panel"))
                .ok_or_else(|| wrong("option panel: choose got2000, weintek or dop100"))?,
        };
        let switch = |key: &str, default: bool| match option(key) {
            "" => Ok(default),
            "on" => Ok(true),
            "off" => Ok(false),
            _ => Err(wrong(&format!("option {key}: only on and off are valid"))),
        };
        // The manuals of the others know no encryption.
        let is_encrypted = profile.brand == Brand::Schneider && switch("tls", true)?;
        let (user, password) = match &ep.credentials {
            Some(c) => (c.username.trim(), c.password.as_str()),
            None => ("", ""),
        };
        if [user, password]
            .iter()
            .any(|word| word.len() > 200 || word.chars().any(char::is_control))
        {
            return Err(wrong(
                "the name or the password holds characters that cannot be sent",
            ));
        }
        Ok(Self {
            profile,
            places: places(profile, option("folder"))?,
            tls: match is_encrypted {
                true => Some(fingerprint(option("tls_sha256"))?),
                false => None,
            },
            active: switch("active", false)?,
            user: user.into(),
            password: password.into(),
        })
    }
}

/// The account at this address, to remember that it was turned down.
pub fn account(ep: &Endpoint) -> Option<Account> {
    let account = ep.credentials.as_ref()?;
    let place = format!("ftp {}:{}", ep.host, ep.port.unwrap_or(PORT));
    Some(Account::of(
        &place,
        account.username.trim(),
        &account.password,
    ))
}

/// Equal for two calls that mean the same device in the same way. Holds no password.
pub fn key(ep: &Endpoint) -> String {
    let account = ep.credentials.as_ref();
    let account = account.map(|c| (&c.username, &c.password));
    sha256_hex(format!("{:?}", (&ep.host, ep.port, &ep.options, account)).as_bytes())
}

fn wrong(text: &str) -> DriverError {
    DriverError::Precondition(text.into())
}

fn key_of(brand: Brand) -> &'static str {
    match brand {
        Brand::Schneider => "schneider",
        Brand::Omron => "omron",
        Brand::Got2000 => "got2000",
        Brand::Weintek => "weintek",
        Brand::Dop100 => "dop100",
    }
}

fn fingerprint(text: &str) -> DriverResult<Option<String>> {
    let hex: String = text.chars().filter(|c| !matches!(c, ':' | ' ')).collect();
    match hex.len() {
        0 => Ok(None),
        64 if hex.bytes().all(|b| b.is_ascii_hexdigit()) => Ok(Some(hex.to_ascii_lowercase())),
        _ => Err(wrong(
            "option tls_sha256: a SHA-256 fingerprint has 64 hexadecimal digits",
        )),
    }
}

pub fn option_specs(profiles: &[Profile]) -> Vec<OptionSpec> {
    let spec = |key: &str, label: (&str, &str), default: &str, help: (&str, &str)| OptionSpec {
        key: key.into(),
        label: Text::new(label.0, label.1),
        default: default.into(),
        help: Text::new(help.0, help.1),
        ..Default::default()
    };
    let mut specs = match profiles[0].brand {
        Brand::Schneider => vec![
            spec(
                "tls",
                ("Şifreli bağlantı (FTPS)", "Encrypted connection (FTPS)"),
                "on",
                (
                    "Açık kalsın. Yalnızca düz FTP bilen eski bir M262 için kapatılabilir; o zaman parola ağda okunabilir.",
                    "Leave it on. It can be switched off for an older M262 that only knows plain FTP; the password can then be read on the network.",
                ),
            )
            .switch(),
            spec(
                "tls_sha256",
                ("Sertifika parmak izi", "Certificate fingerprint"),
                "",
                (
                    "Kontrolcü sertifikasının SHA-256 değeri. Boş bırakılırsa ilk denemede hata iletisinde gösterilir; Machine Expert'teki sertifikayla karşılaştırıp buraya yazın.",
                    "SHA-256 of the certificate of the controller. If empty, the message of the first attempt shows it; compare it with the certificate in Machine Expert and enter it here.",
                ),
            )
            .only_with("tls", "on"),
        ],
        Brand::Omron => vec![spec(
            "folder",
            ("Yedeğin klasörü", "Folder of the backup"),
            "/MEMCARD1",
            (
                "Yedek dosyasının SD karttaki klasörü.",
                "Folder on the SD card that holds the backup file.",
            ),
        )],
        _ => vec![
            OptionSpec {
                ask: Ask::one_of([
                    ("", "Seçin", "Choose"),
                    ("got2000", "Mitsubishi GOT2000", "Mitsubishi GOT2000"),
                    ("weintek", "Weintek", "Weintek"),
                    ("dop100", "Delta DOP-100", "Delta DOP-100"),
                ]),
                ..spec(
                    "panel",
                    ("Panel (zorunlu)", "Panel (required)"),
                    "",
                    (
                        "Okunacak klasörler panele göre değişir.",
                        "The folders to read depend on the panel.",
                    ),
                )
            },
            spec(
                "folder",
                ("Klasör", "Folder"),
                "A:/",
                (
                    "Sürücü harfi ve klasör, örneğin A:/snapshot. Altındaki üç düzey de okunur.",
                    "Drive letter and folder, such as A:/snapshot. Three levels below it are read as well.",
                ),
            )
            .only_with("panel", "got2000"),
        ],
    };
    specs.push(
        spec(
            "active",
            (
                "Cihaz bağlantı açabilsin",
                "Let the device open connections",
            ),
            "off",
            (
                "Yalnızca cihaz pasif kipi reddederse açın. Cihaz dosyaları bu bilgisayara kendi açtığı bağlantıyla gönderir; güvenlik duvarı buna izin vermelidir.",
                "Switch it on only if the device refuses passive mode. The device then sends files over a connection it opens to this computer, which the firewall has to allow.",
            ),
        )
        .switch(),
    );
    specs
}
