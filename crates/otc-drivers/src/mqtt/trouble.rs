//! What is wrong with the way to the broker, apart from what is wrong with a device.

use otc_core::{Diagnostic, DriverError, Endpoint, HealthReport, Severity, Text};
use rumqttc::{ConnectReturnCode, ConnectionError, StateError, TlsError, mqttbytes};

use super::settings::Settings;

/// Why the broker cannot be used. A closed list: the words of a library or of a stranger
/// never reach the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    Silent,
    PortClosed,
    NoSuchHost,
    Dropped,
    NotMqtt,
    Busy,
    /// With the size of the message in bytes.
    Oversized(usize),
    Certificate,
    Handshake,
    Authorities,
    /// Name or password, which is not tried again by itself.
    Refused,
}

impl Why {
    /// `None` means that the sign-in was refused.
    pub fn of(error: &ConnectionError) -> Option<Self> {
        Some(match error {
            ConnectionError::ConnectionRefused(
                ConnectReturnCode::BadUserNamePassword | ConnectReturnCode::NotAuthorized,
            ) => return None,
            ConnectionError::ConnectionRefused(ConnectReturnCode::ServiceUnavailable) => Self::Busy,
            ConnectionError::ConnectionRefused(_) | ConnectionError::NotConnAck(_) => Self::NotMqtt,
            ConnectionError::NetworkTimeout
            | ConnectionError::FlushTimeout
            | ConnectionError::MqttState(StateError::AwaitPingResp) => Self::Silent,
            ConnectionError::MqttState(StateError::Deserialization(e)) => match e {
                mqttbytes::Error::PayloadSizeLimitExceeded(size) => Self::Oversized(*size),
                // A connection that breaks while it is read comes as one that cannot be read.
                mqttbytes::Error::Io(e) => Self::of_io(e),
                _ => Self::NotMqtt,
            },
            ConnectionError::MqttState(StateError::Io(e)) | ConnectionError::Io(e) => {
                Self::of_io(e)
            }
            ConnectionError::Tls(e) => Self::of_tls(e),
            _ => Self::Dropped,
        })
    }

    fn of_io(error: &std::io::Error) -> Self {
        use std::io::ErrorKind;
        match error.kind() {
            ErrorKind::ConnectionRefused => Self::PortClosed,
            ErrorKind::TimedOut | ErrorKind::HostUnreachable | ErrorKind::NetworkUnreachable => {
                Self::Silent
            }
            _ => Self::Dropped,
        }
    }

    pub fn of_tls(error: &TlsError) -> Self {
        let inner = match error {
            TlsError::TLS(e) => Some(e),
            TlsError::Io(e) => e.get_ref().and_then(|e| e.downcast_ref()),
            TlsError::Pem(_) | TlsError::NoValidCertInChain | TlsError::NativeCerts(_) => {
                return Self::Authorities;
            }
            _ => None,
        };
        match inner {
            Some(rustls::Error::InvalidCertificate(_)) => Self::Certificate,
            _ => Self::Handshake,
        }
    }

    fn text(self) -> (&'static str, &'static str) {
        match self {
            Self::Silent => (
                "yanıt vermiyor. Çalıştığını, adresini ve güvenlik duvarını denetleyin",
                "does not answer. Check that it is running, its address and the firewall",
            ),
            Self::PortClosed => (
                "bağlantıyı kabul etmiyor. Çalıştığını ve port numarasını denetleyin",
                "accepts no connection. Check that it is running and the port number",
            ),
            Self::NoSuchHost => (
                "bulunamıyor. Yazılan adı ve DNS ayarını denetleyin",
                "cannot be found. Check the name and the DNS setting",
            ),
            Self::Dropped => (
                "bağlantıyı kapattı. Sunucunun kayıtlarına bakın; hiç bağlanılamadıysa adresi, portu ve TLS ayarını da denetleyin",
                "closed the connection. Look at the log of the broker; if it never worked, check the address, the port and the TLS option too",
            ),
            Self::NotMqtt => (
                "MQTT 3.1.1 konuşmuyor. Adresi, portu ve TLS ayarını denetleyin",
                "does not speak MQTT 3.1.1. Check address, port and the TLS option",
            ),
            Self::Busy => (
                "şu an kimseyi kabul etmiyor. Sunucunun kayıtlarına bakın",
                "takes no clients at the moment. Look at the log of the broker",
            ),
            // Connections differ in what they take, and this much is too large for most.
            Self::Oversized(size) if size > 16 << 20 => (
                "16 MB'tan büyük bir ileti gönderdi, bağlantı kesildi. İletiyi gönderen cihazı bulun",
                "sent a message above 16 MB, so the connection was closed. Find the device that wrote it",
            ),
            Self::Oversized(_) => (
                "1 MB'tan büyük bir ileti gönderdi, bağlantı kesildi. İletiyi gönderen cihazı bulun",
                "sent a message above 1 MB, so the connection was closed. Find the device that wrote it",
            ),
            Self::Certificate => (
                "beklenen sertifikayı göstermedi. Sertifika yenilendiyse yeni parmak izini veya makamı girin; yenilenmediyse ağda araya giren biri olabilir",
                "did not show the expected certificate. If it was renewed, enter the new fingerprint or authority; if not, somebody may sit in between",
            ),
            Self::Handshake => (
                "ile şifreli bağlantı kurulamadı. Bu portta TLS açık mı, denetleyin",
                "did not complete the encrypted connection. Check that TLS is on at this port",
            ),
            Self::Authorities => (
                "için sertifika makamı okunamadı. Girilen makamı veya bu bilgisayarın sertifika deposunu denetleyin",
                "cannot be checked: the certificate authority is unreadable. Check the given one or the certificate store of this computer",
            ),
            Self::Refused => (
                "kullanıcı adını veya parolayı kabul etmedi. Cihazın bağlantı ayarlarındaki hesabı düzeltin",
                "refused the user name or password. Correct the account in the connection settings of the device",
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trouble {
    pub broker: String,
    pub why: Why,
}

impl Trouble {
    pub fn text(&self) -> Text {
        let (tr, en) = self.why.text();
        Text::new(
            format!("MQTT sunucusu {} {tr}.", self.broker),
            format!("The MQTT broker {} {en}.", self.broker),
        )
    }

    /// The device may be well, only nobody can tell: its state is unknown, not offline.
    /// Every device behind the broker carries the same code and the same words, so they
    /// can be shown as one alarm.
    pub fn report(&self, ep: &Endpoint) -> HealthReport {
        let code = match self.why {
            Why::Certificate | Why::Handshake | Why::Authorities => "mqtt.tls",
            Why::Refused => "mqtt.login",
            _ => "mqtt.broker",
        };
        let finding = Diagnostic {
            severity: Severity::Info,
            code: code.into(),
            text: self.text(),
        };
        let report = HealthReport::way_lost(finding);
        // Where the broker did answer, only those with the same settings are cut off.
        match (self.why, Settings::of(ep)) {
            (Why::Certificate | Why::Handshake | Why::Authorities, Ok(s)) => {
                report.behind(&s.tls_step())
            }
            (Why::Refused | Why::Oversized(_), Ok(s)) => report.behind(&s.account_step()),
            _ => report,
        }
    }
}

/// Everything that can stop a question, with the broker kept apart from the device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    Broker(Trouble),
    Device(DriverError),
}

impl From<DriverError> for Fault {
    fn from(e: DriverError) -> Self {
        Self::Device(e)
    }
}

impl From<Fault> for DriverError {
    fn from(f: Fault) -> Self {
        match f {
            Fault::Broker(t) if t.why == Why::Refused => Self::Auth,
            Fault::Broker(t) => Self::Unreachable(t.text().en),
            Fault::Device(e) => e,
        }
    }
}

/// `Unreachable` with a text for people.
pub fn gone(text: String) -> Fault {
    Fault::Device(DriverError::Unreachable(text))
}

#[cfg(test)]
mod tests {
    use super::{super::settings::route, *};

    /// One wrong account or certificate must not look like a broker that failed for everybody,
    /// and what is reported has to be on the way that the driver names.
    #[test]
    fn a_trouble_names_the_part_of_the_way_that_it_is_about() {
        let ep = Endpoint::new("10.0.0.9");
        let steps = route(&ep).steps;
        for (why, step) in [
            (Why::Silent, None),
            (Why::PortClosed, None),
            (Why::NoSuchHost, None),
            (Why::Dropped, None),
            (Why::NotMqtt, None),
            (Why::Busy, None),
            (Why::Certificate, Some(0)),
            (Why::Handshake, Some(0)),
            (Why::Authorities, Some(0)),
            (Why::Refused, Some(1)),
            (Why::Oversized(2 << 20), Some(1)),
        ] {
            let broker = "10.0.0.9:1883".into();
            let report = Trouble { broker, why }.report(&ep);
            assert_eq!(
                report.lost,
                step.map(|i: usize| steps[i].clone()),
                "{why:?}"
            );
        }
    }

    /// Windows resets a connection that was closed with something still unread, and the library
    /// reports that as a message it cannot read.
    #[test]
    fn a_connection_that_breaks_is_no_foreign_language() {
        use std::io::{Error, ErrorKind};
        let of = |e| Why::of(&ConnectionError::MqttState(StateError::Deserialization(e)));
        let broken = |kind: ErrorKind| of(mqttbytes::Error::Io(Error::from(kind)));
        assert_eq!(broken(ErrorKind::ConnectionReset), Some(Why::Dropped));
        assert_eq!(broken(ErrorKind::TimedOut), Some(Why::Silent));
        assert_eq!(of(mqttbytes::Error::MalformedPacket), Some(Why::NotMqtt));
    }

    /// The broker itself is fine when somebody has only set the switch wrong.
    #[test]
    fn a_plain_and_an_encrypted_connection_are_two_ways() {
        let ep = |host: &str, tls: &str| {
            let mut ep = Endpoint::new(host);
            ep.port = Some(1883);
            ep.with_option("tls", tls)
        };
        let name = |tls| route(&ep("Broker", tls)).address;
        assert_eq!(name("off"), "broker:1883");
        assert_eq!(name("on"), "broker:1883 (TLS)");
        let broker = Settings::of(&ep("10.0.0.9", "on")).unwrap().name();
        let text = Trouble {
            broker,
            why: Why::Dropped,
        }
        .text();
        let begin = "The MQTT broker 10.0.0.9:1883 (TLS) closed the connection.";
        assert!(text.en.starts_with(begin), "{}", text.en);
    }
}
