//! What is wrong with the way to the broker, apart from what is wrong with a device.

use otc_core::{Diagnostic, DriverError, HealthReport, Severity, Text};
use rumqttc::{ConnectReturnCode, ConnectionError, StateError, TlsError, mqttbytes};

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
    Oversized,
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
                mqttbytes::Error::PayloadSizeLimitExceeded(_) => Self::Oversized,
                _ => Self::NotMqtt,
            },
            ConnectionError::MqttState(StateError::Io(e)) | ConnectionError::Io(e) => {
                match e.kind() {
                    std::io::ErrorKind::ConnectionRefused => Self::PortClosed,
                    std::io::ErrorKind::TimedOut
                    | std::io::ErrorKind::HostUnreachable
                    | std::io::ErrorKind::NetworkUnreachable => Self::Silent,
                    _ => Self::Dropped,
                }
            }
            ConnectionError::Tls(e) => Self::of_tls(e),
            _ => Self::Dropped,
        })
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
                "bağlantıyı kapattı. Sunucunun kayıtlarına bakın",
                "closed the connection. Look at the log of the broker",
            ),
            Self::NotMqtt => (
                "MQTT 3.1.1 konuşmuyor. Adresi, portu ve TLS ayarını denetleyin",
                "does not speak MQTT 3.1.1. Check address, port and the TLS option",
            ),
            Self::Busy => (
                "şu an kimseyi kabul etmiyor. Sunucunun kayıtlarına bakın",
                "takes no clients at the moment. Look at the log of the broker",
            ),
            Self::Oversized => (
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
    pub fn report(&self) -> HealthReport {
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
        HealthReport::way_lost(finding)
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
