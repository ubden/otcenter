//! Which broker, which account and how the connection is secured.

use std::{
    collections::hash_map::RandomState,
    hash::{BuildHasher, Hasher},
    sync::Arc,
};

use otc_core::{DriverError, DriverResult, Endpoint, OptionSpec, Route, Text, sha256_hex};
use rumqttc::{AsyncClient, EventLoop, MqttOptions, TlsConfiguration, TlsError, Transport};
use rustls::{
    CertificateError, ClientConfig, DigitallySignedStruct, SignatureScheme,
    client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    crypto::{CryptoProvider, verify_tls12_signature, verify_tls13_signature},
    pki_types::{CertificateDer, ServerName, UnixTime},
};

pub const PORT: u16 = 1883;
pub const TLS_PORT: u16 = 8883;
const KEEP_ALIVE_S: u16 = 30;
/// Room for one packet with the subscriptions of many devices.
const MAX_REQUEST: usize = 64 * 1024;
const BEGIN: &str = "-----BEGIN CERTIFICATE-----";
const END: &str = "-----END CERTIFICATE-----";

/// What a connection is for. Each purpose has a connection of its own: a message above the
/// limit ends it, and the long lists of Zigbee2MQTT must not cut off the boards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Purpose {
    Boards,
    /// Zigbee2MQTT and the devices behind it.
    Zigbee,
    /// One backup of Zigbee2MQTT, which comes as a single message.
    ZigbeeBackup,
    Search,
}

impl Purpose {
    /// In bytes, far above what is expected.
    fn max_packet(self) -> usize {
        match self {
            Self::Boards => 1 << 20,
            Self::Zigbee | Self::Search => 16 << 20,
            Self::ZigbeeBackup => 32 << 20,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Hash)]
enum Tls {
    Off,
    System,
    /// Certificates in PEM form.
    Authority(String),
    /// SHA-256 of the server certificate, lower case.
    Pinned(String),
}

/// How the connection to a broker is secured, as far as somebody else has to know it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Encryption {
    Off,
    /// SHA-256 of the one certificate that a person has accepted, lower case.
    Pinned(String),
    /// Some authority vouches for the broker; its certificate itself is not known here.
    Authority,
}

/// Two devices share a connection when all of this is equal. The password is part of it:
/// a device with a wrong one must not ride on the connection of another. No `Debug`, for
/// the same reason.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Settings {
    host: String,
    port: u16,
    account: Option<(String, String)>,
    tls: Tls,
    purpose: Purpose,
}

impl Settings {
    pub fn of(ep: &Endpoint) -> DriverResult<Self> {
        let option = |key: &str| ep.options.get(key).map_or("", |v| v.trim());
        let wrong = |text: &str| Err(DriverError::Precondition(text.into()));
        let host = ep.host.trim();
        if host.is_empty() {
            return wrong("the address of the MQTT broker is missing");
        }
        let (authority, pin) = (option("tls_ca"), option("tls_sha256"));
        let tls = match option("tls") {
            "" | "off" if authority.is_empty() && pin.is_empty() => Tls::Off,
            "" | "off" => return wrong("option tls: a certificate is given but TLS is off"),
            "on" => match (authority, pin) {
                ("", "") => Tls::System,
                (pem, "") => Tls::Authority(whole_pem(pem)?),
                ("", pin) => Tls::Pinned(fingerprint(pin)?),
                _ => return wrong("options tls_ca and tls_sha256: give only one of them"),
            },
            _ => return wrong("option tls: only on and off are valid"),
        };
        let account = ep
            .credentials
            .as_ref()
            .filter(|c| !c.username.trim().is_empty())
            .map(|c| (c.username.trim().to_owned(), c.password.clone()));
        Ok(Self {
            host: host.into(),
            port: ep
                .port
                .unwrap_or(if tls == Tls::Off { PORT } else { TLS_PORT }),
            account,
            tls,
            purpose: Purpose::Boards,
        })
    }

    pub fn used_for(mut self, purpose: Purpose) -> Self {
        self.purpose = purpose;
        self
    }

    pub fn purpose(&self) -> Purpose {
        self.purpose
    }

    /// Whether both sign in at the same broker with the same name and password.
    pub fn same_account(&self, other: &Self) -> bool {
        self.clone().used_for(other.purpose) == *other
    }

    pub fn is_encrypted(&self) -> bool {
        self.tls != Tls::Off
    }

    pub fn encryption(&self) -> Encryption {
        match &self.tls {
            Tls::Off => Encryption::Off,
            Tls::System | Tls::Authority(_) => Encryption::Authority,
            Tls::Pinned(sha256) => Encryption::Pinned(sha256.clone()),
        }
    }

    /// The step of the encryption, named by what decides whether it succeeds: a wrong
    /// fingerprint at one device says nothing about the others.
    pub fn tls_step(&self) -> String {
        match &self.tls {
            Tls::Off | Tls::System => "TLS".into(),
            Tls::Authority(pem) => format!("TLS {}", &sha256_hex(pem.as_bytes())[..8]),
            Tls::Pinned(sha256) => format!("TLS {}", &sha256[..8]),
        }
    }

    pub fn account_step(&self) -> String {
        match &self.account {
            Some((user, _)) => format!("MQTT {user}"),
            None => "MQTT".into(),
        }
    }

    pub fn place(&self) -> (&str, u16) {
        (&self.host, self.port)
    }

    pub fn address(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }

    /// The way to the broker as people read it. A plain and an encrypted connection to one
    /// address are two ways: a wrong switch at one device says nothing about the others.
    pub fn name(&self) -> String {
        match self.tls {
            Tls::Off => self.address(),
            _ => format!("{} (TLS)", self.address()),
        }
    }

    /// The client library reports an unknown name like any other failure.
    pub async fn is_known_host(&self) -> bool {
        let found = tokio::net::lookup_host((&*self.host, self.port)).await;
        found.is_ok_and(|mut all| all.next().is_some())
    }

    /// A fresh client that has not connected yet. It is used for one connection only, so
    /// that a request left over from a lost connection is never sent again.
    pub fn client(&self) -> Result<(AsyncClient, EventLoop), TlsError> {
        let id = format!("otc{:016x}", random());
        let mut options = MqttOptions::new(id, (self.host.clone(), self.port));
        options
            .set_keep_alive(KEEP_ALIVE_S)
            .set_max_packet_size(self.purpose.max_packet(), MAX_REQUEST)
            .set_request_channel_capacity(64);
        if let Some((user, password)) = &self.account {
            options.set_credentials(user.clone(), password.clone().into_bytes());
        }
        let tls = match &self.tls {
            Tls::Off => None,
            Tls::System => Some(TlsConfiguration::try_default_rustls()?),
            Tls::Authority(pem) => Some(TlsConfiguration::Simple {
                ca: pem.clone().into_bytes(),
                alpn: None,
                client_auth: None,
            }),
            Tls::Pinned(sha256) => Some(pinned(sha256)?),
        };
        if let Some(tls) = tls {
            options.set_transport(Transport::tls_with_config(tls));
        }
        Ok(AsyncClient::builder(options).build())
    }
}

/// The way to a device at a broker. Settings that cannot be read lead nowhere.
pub fn route(ep: &Endpoint) -> Route {
    let Ok(mut settings) = Settings::of(ep) else {
        return Route::default();
    };
    settings.host = settings.host.to_lowercase();
    Route {
        address: settings.name(),
        steps: vec![settings.tls_step(), settings.account_step()],
        behind: None,
    }
}

/// Not a secret, only different every time.
pub fn random() -> u64 {
    RandomState::new().build_hasher().finish()
}

/// Input fields of a browser drop line breaks, so they are put back around the markers.
fn whole_pem(text: &str) -> DriverResult<String> {
    let mut pem = String::new();
    for part in text.split(BEGIN).skip(1) {
        if let Some((body, _)) = part.split_once(END) {
            let body: String = body.split_whitespace().collect();
            pem += &format!("{BEGIN}\n{body}\n{END}\n");
        }
    }
    if pem.is_empty() || text.len() > 64 * 1024 {
        return Err(DriverError::Precondition(
            "option tls_ca: this is not a certificate in PEM form".into(),
        ));
    }
    Ok(pem)
}

fn fingerprint(text: &str) -> DriverResult<String> {
    let hex: String = text
        .chars()
        .filter(|c| !matches!(c, ':' | ' '))
        .collect::<String>()
        .to_ascii_lowercase();
    if hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(hex)
    } else {
        Err(DriverError::Precondition(
            "option tls_sha256: a SHA-256 fingerprint has 64 hexadecimal digits".into(),
        ))
    }
}

// rustls marks ring as deprecated because it lacks post-quantum algorithms. The whole
// program uses it: the alternative needs a C tool chain to build.
#[allow(deprecated)]
fn pinned(sha256: &str) -> Result<TlsConfiguration, TlsError> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let verifier = Pinned {
        sha256: sha256.into(),
        provider: provider.clone(),
    };
    let config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(verifier))
        .with_no_client_auth();
    Ok(TlsConfiguration::Rustls(Arc::new(config)))
}

/// Accepts exactly one certificate, whoever signed it.
#[derive(Debug)]
struct Pinned {
    sha256: String,
    provider: Arc<CryptoProvider>,
}

impl ServerCertVerifier for Pinned {
    fn verify_server_cert(
        &self,
        cert: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        if sha256_hex(cert) == self.sha256 {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(CertificateError::ApplicationVerificationFailure.into())
        }
    }

    // The signature proves that the server also holds the private key of the certificate.
    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let known = &self.provider.signature_verification_algorithms;
        verify_tls12_signature(message, cert, dss, known)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let known = &self.provider.signature_verification_algorithms;
        verify_tls13_signature(message, cert, dss, known)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}

/// Address and port of the broker, with the port that applies if none was given.
pub fn broker_of(ep: &Endpoint) -> DriverResult<String> {
    Ok(Settings::of(ep)?.address())
}

/// The options every MQTT driver asks for, behind its own.
pub fn option_specs(own: impl IntoIterator<Item = OptionSpec>) -> Vec<OptionSpec> {
    let spec = |key: &str, label: (&str, &str), default: &str, help: (&str, &str)| OptionSpec {
        key: key.into(),
        label: Text::new(label.0, label.1),
        default: default.into(),
        help: Text::new(help.0, help.1),
        ..Default::default()
    };
    let mut all: Vec<OptionSpec> = own.into_iter().collect();
    all.extend([
        spec(
            "tls",
            ("Şifreli bağlantı (TLS)", "Encrypted connection (TLS)"),
            "off",
            (
                "Kapalıyken parola ağda okunabilir. Port boş bırakılırsa açıkken 8883, kapalıyken 1883 kullanılır.",
                "While it is off, the password can be read on the network. An empty port means 8883 with encryption and 1883 without.",
            ),
        )
        .switch(),
        spec(
            "tls_sha256",
            ("Sertifika parmak izi", "Certificate fingerprint"),
            "",
            (
                "MQTT sunucusunun sertifikasının SHA-256 değeri. Doluysa yalnızca bu sertifika kabul edilir.",
                "SHA-256 of the certificate of the MQTT broker. If given, only this certificate is accepted.",
            ),
        )
        .only_with("tls", "on"),
        spec(
            "tls_ca",
            ("Sertifika makamı", "Certificate authority"),
            "",
            (
                "Fabrikanın kendi sertifika makamı, PEM metni olarak. Boşsa bilgisayarın güvendiği makamlar geçerlidir.",
                "The plant's own authority as PEM text. If empty, the authorities this computer trusts apply.",
            ),
        )
        .lines()
        .only_with("tls", "on"),
    ]);
    all
}

#[cfg(test)]
mod tests {
    use otc_core::Credentials;

    use super::*;

    fn with(options: &[(&str, &str)]) -> DriverResult<Settings> {
        let ep = Endpoint::new("broker");
        Settings::of(
            &options
                .iter()
                .fold(ep, |ep, (key, value)| ep.with_option(key, *value)),
        )
    }

    #[test]
    fn the_port_follows_the_encryption() {
        assert_eq!(with(&[]).unwrap().port, 1883);
        assert_eq!(with(&[("tls", "on")]).unwrap().port, 8883);
    }

    #[test]
    fn a_certificate_without_encryption_is_a_mistake() {
        let pin = "AB:".repeat(31) + "AB";
        let Tls::Pinned(hex) = with(&[("tls", "on"), ("tls_sha256", &pin)]).unwrap().tls else {
            panic!("not pinned");
        };
        assert_eq!(hex, "ab".repeat(32));
        let known = with(&[("tls", "on"), ("tls_sha256", &pin)]).unwrap();
        assert_eq!(known.encryption(), Encryption::Pinned(hex));
        let vouched = with(&[("tls", "on")]).unwrap().encryption();
        assert_eq!(vouched, Encryption::Authority);
        assert_eq!(with(&[]).unwrap().encryption(), Encryption::Off);
        for wrong in [
            vec![("tls_sha256", pin.as_str())],
            vec![("tls", "on"), ("tls_sha256", "abcd")],
            vec![("tls", "on"), ("tls_ca", "/etc/passwd")],
            vec![("tls", "maybe")],
        ] {
            assert!(
                matches!(with(&wrong), Err(DriverError::Precondition(_))),
                "{wrong:?}"
            );
        }
    }

    #[test]
    fn a_pasted_certificate_gets_its_lines_back() {
        let flat = format!("{BEGIN} QUJD REVG {END} {BEGIN}R0hJ{END}");
        assert_eq!(
            whole_pem(&flat).unwrap(),
            format!("{BEGIN}\nQUJDREVG\n{END}\n{BEGIN}\nR0hJ\n{END}\n")
        );
    }

    #[test]
    fn another_password_is_another_connection() {
        let with = |password: &str| {
            let mut ep = Endpoint::new("broker");
            ep.credentials = Some(Credentials {
                username: "u".into(),
                password: password.into(),
            });
            Settings::of(&ep).unwrap()
        };
        assert!(with("a") == with("a"));
        assert!(with("a") != with("b"));
        let zigbee = with("a").used_for(Purpose::Zigbee);
        assert!(zigbee != with("a") && zigbee.same_account(&with("a")));
        assert!(!zigbee.same_account(&with("b")));
    }
}
