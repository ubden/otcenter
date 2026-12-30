use std::{collections::BTreeMap, fmt, sync::Arc, time::Duration};

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    Capability, Capture, DriverError, DriverResult, Fingerprint, Function, HealthReport, Identity,
    IoRange, IoReport, Text,
};

/// Where and how to reach one device.
#[derive(Debug, Clone)]
pub struct Endpoint {
    pub host: String,
    /// `None` uses the driver's standard port.
    pub port: Option<u16>,
    /// Applies to each request, not to a whole backup.
    pub timeout: Duration,
    /// Driver options such as `rack`, `slot`, `unit` or `node`.
    pub options: BTreeMap<String, String>,
    pub credentials: Option<Credentials>,
}

impl Endpoint {
    pub fn new(host: impl Into<String>) -> Self {
        Self {
            host: host.into(),
            port: None,
            timeout: Duration::from_secs(3),
            options: BTreeMap::new(),
            credentials: None,
        }
    }

    pub fn with_port(mut self, port: u16) -> Self {
        self.port = Some(port);
        self
    }

    pub fn with_option(mut self, key: &str, value: impl Into<String>) -> Self {
        self.options.insert(key.into(), value.into());
        self
    }

    /// A numeric option, or `default` when it is absent. A malformed value is an error
    /// instead of silently addressing the wrong rack or station.
    pub fn number<T: std::str::FromStr>(&self, key: &str, default: T) -> DriverResult<T> {
        match self
            .options
            .get(key)
            .map(|v| v.trim())
            .filter(|v| !v.is_empty())
        {
            None => Ok(default),
            Some(v) => v.parse().map_err(|_| {
                DriverError::Precondition(format!("option {key}: '{v}' is not valid"))
            }),
        }
    }
}

#[derive(Clone)]
pub struct Credentials {
    pub username: String,
    pub password: String,
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credentials")
            .field("username", &self.username)
            .field("password", &"***")
            .finish()
    }
}

/// A connection option the UI has to ask for.
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OptionSpec {
    pub key: String,
    pub label: Text,
    pub default: String,
    pub help: Text,
    pub ask: Ask,
    /// Key and value of the option that must be set before this one has a meaning.
    pub only_with: Option<(String, String)>,
    /// The driver refuses this function until a person has set the option to `on`.
    pub permits: Option<Function>,
}

impl OptionSpec {
    /// The value is `on` or `off`.
    pub fn switch(mut self) -> Self {
        self.ask = Ask::Switch;
        self
    }

    pub fn lines(mut self) -> Self {
        self.ask = Ask::Lines;
        self
    }

    pub fn only_with(mut self, key: &str, value: &str) -> Self {
        self.only_with = Some((key.into(), value.into()));
        self
    }

    pub fn permits(mut self, function: Function) -> Self {
        self.permits = Some(function);
        self
    }
}

/// How a person gives the value of an option.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Ask {
    #[default]
    Text,
    /// Several lines, as a certificate has them.
    Lines,
    /// `on` or `off`.
    Switch,
    OneOf(Vec<Choice>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Choice {
    pub value: String,
    pub label: Text,
}

impl Ask {
    /// Value, Turkish name, English name.
    pub fn one_of<const N: usize>(choices: [(&str, &str, &str); N]) -> Self {
        Self::OneOf(
            choices
                .map(|(value, tr, en)| Choice {
                    value: value.into(),
                    label: Text::new(tr, en),
                })
                .into(),
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DriverInfo {
    pub id: String,
    pub name: String,
    pub transport: Transport,
    pub default_port: u16,
    pub options: Vec<OptionSpec>,
    pub needs_credentials: bool,
    pub capabilities: Vec<Capability>,
}

impl DriverInfo {
    /// Whether nobody has allowed this function yet, although the driver waits for that.
    pub fn is_held_back(&self, function: Function, options: &BTreeMap<String, String>) -> bool {
        self.options.iter().any(|o| {
            let value = options.get(&o.key).unwrap_or(&o.default);
            o.permits == Some(function) && value.trim() != "on"
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Transport {
    Tcp,
    Udp,
    Icmp,
    /// The address is that of a broker; the device itself is never called.
    Mqtt,
}

/// Reports long-running work to whoever started it.
#[derive(Clone)]
pub struct Progress(Arc<ProgressFn>);

type ProgressFn = dyn Fn(u32, u32, &str) + Send + Sync;

impl Progress {
    pub fn new(f: impl Fn(u32, u32, &str) + Send + Sync + 'static) -> Self {
        Self(Arc::new(f))
    }

    pub fn silent() -> Self {
        Self::new(|_, _, _| {})
    }

    pub fn step(&self, done: u32, total: u32, what: &str) {
        (self.0)(done, total, what)
    }
}

/// What has to work before a device is heard, from the outside to the inside. Other devices may
/// depend on the same, so its failure is one alarm and not one for each of them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Route {
    pub address: String,
    /// What has to succeed at the address, such as signing in with a shared account.
    pub steps: Vec<String>,
    /// What passes the answers on behind the address.
    pub behind: Option<String>,
}

/// Read-only access to one device family. An implementation must refuse, with
/// [`DriverError::Blocked`], to put any command on the wire that is not on its allow-list.
#[async_trait]
pub trait Driver: Send + Sync {
    fn info(&self) -> DriverInfo;

    async fn identify(&self, ep: &Endpoint) -> DriverResult<Identity>;

    async fn health(&self, ep: &Endpoint) -> DriverResult<HealthReport>;

    /// Must name what `HealthReport::lost` names, and ask nobody.
    fn route(&self, ep: &Endpoint) -> Route {
        let port = ep.port.unwrap_or(self.info().default_port);
        Route {
            address: format!("{}:{port}", ep.host.trim().to_lowercase()),
            ..Route::default()
        }
    }

    /// A person wants another attempt. Drivers that stop after one refused sign-in, so
    /// that they do not lock the account, forget the refusal here.
    async fn try_again(&self, _ep: &Endpoint) {}

    /// The device is removed or gets another address or account. Drivers that stay signed
    /// in give their sign-in back here.
    async fn leave(&self, _ep: &Endpoint) -> DriverResult<()> {
        Ok(())
    }

    async fn fingerprint(&self, _ep: &Endpoint) -> DriverResult<Fingerprint> {
        Err(DriverError::Unsupported("online change detection".into()))
    }

    /// Present state of inputs and outputs. Without ranges a device reports every pin
    /// it knows by itself; a controller needs to be told which addresses to read.
    async fn read_io(&self, _ep: &Endpoint, _ranges: &[IoRange]) -> DriverResult<IoReport> {
        Err(DriverError::Unsupported("live inputs and outputs".into()))
    }

    async fn capture(&self, _ep: &Endpoint, _progress: &Progress) -> DriverResult<Capture> {
        Err(DriverError::Unsupported(
            "reading the program over the network".into(),
        ))
    }
}

/// Proof that the guided restore workflow ran to the end: target confirmed, safety
/// acknowledged, current state backed up. Only that workflow may create one.
#[derive(Debug)]
pub struct MaintenancePermit {
    job_id: String,
    device_id: String,
}

impl MaintenancePermit {
    /// Call this only from the restore workflow, after every gate has passed.
    pub fn issue(gates: PermitGates) -> DriverResult<Self> {
        let PermitGates {
            job_id,
            device_id,
            typed_name_matches,
            safety_acknowledged,
            current_state_saved,
            identity_matches,
            no_safety_program,
        } = gates;
        let missing = [
            (typed_name_matches, "device name not confirmed"),
            (safety_acknowledged, "machine safety not acknowledged"),
            (current_state_saved, "current state not backed up"),
            (
                identity_matches,
                "target identity does not match the backup",
            ),
            (no_safety_program, "the target runs a safety program"),
        ]
        .into_iter()
        .filter(|(ok, _)| !ok)
        .map(|(_, why)| why)
        .collect::<Vec<_>>();
        if missing.is_empty() {
            Ok(Self { job_id, device_id })
        } else {
            Err(DriverError::Precondition(missing.join("; ")))
        }
    }

    pub fn job_id(&self) -> &str {
        &self.job_id
    }

    pub fn device_id(&self) -> &str {
        &self.device_id
    }
}

#[derive(Debug, Clone)]
pub struct PermitGates {
    pub job_id: String,
    pub device_id: String,
    pub typed_name_matches: bool,
    pub safety_acknowledged: bool,
    pub current_state_saved: bool,
    pub identity_matches: bool,
    /// By the library, the target is no fail-safe controller.
    pub no_safety_program: bool,
}

/// Writes a verified backup to a device. Separate from [`Driver`] on purpose.
#[async_trait]
pub trait Writer: Send + Sync {
    fn driver_id(&self) -> &'static str;

    /// What the operator must know before agreeing, such as "the program is erased first".
    fn warnings(&self) -> Vec<Text>;

    async fn restore(
        &self,
        ep: &Endpoint,
        capture: &Capture,
        permit: &MaintenancePermit,
        progress: &Progress,
    ) -> DriverResult<()>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gates() -> PermitGates {
        PermitGates {
            job_id: "j".into(),
            device_id: "d".into(),
            typed_name_matches: true,
            safety_acknowledged: true,
            current_state_saved: true,
            identity_matches: true,
            no_safety_program: true,
        }
    }

    #[test]
    fn a_function_is_held_back_until_its_switch_is_on() {
        let switch = OptionSpec {
            key: "backup".into(),
            default: "off".into(),
            ..OptionSpec::default()
        };
        let info = DriverInfo {
            id: "x".into(),
            name: "X".into(),
            transport: Transport::Tcp,
            default_port: 0,
            options: vec![switch.switch().permits(Function::ProgramRead)],
            needs_credentials: false,
            capabilities: vec![],
        };
        let held = |value: &str| {
            let options = [("backup".to_owned(), value.to_owned())].into();
            info.is_held_back(Function::ProgramRead, &options)
        };
        assert!(info.is_held_back(Function::ProgramRead, &BTreeMap::new()));
        assert!(held("off") && held("") && held("yes") && !held("on"));
        assert!(!info.is_held_back(Function::Health, &BTreeMap::new()));
    }

    #[test]
    fn a_permit_needs_every_gate() {
        assert!(MaintenancePermit::issue(gates()).is_ok());
        for broken in [
            PermitGates {
                typed_name_matches: false,
                ..gates()
            },
            PermitGates {
                safety_acknowledged: false,
                ..gates()
            },
            PermitGates {
                current_state_saved: false,
                ..gates()
            },
            PermitGates {
                identity_matches: false,
                ..gates()
            },
            PermitGates {
                no_safety_program: false,
                ..gates()
            },
        ] {
            assert!(matches!(
                MaintenancePermit::issue(broken),
                Err(DriverError::Precondition(_))
            ));
        }
    }

    #[test]
    fn malformed_options_are_rejected() {
        let ep = Endpoint::new("h")
            .with_option("slot", "2")
            .with_option("rack", "x");
        assert_eq!(ep.number("slot", 0u8), Ok(2));
        assert_eq!(ep.number("missing", 7u8), Ok(7));
        assert!(ep.number("rack", 0u8).is_err());
    }

    #[test]
    fn passwords_never_reach_debug_output() {
        let c = Credentials {
            username: "u".into(),
            password: "secret".into(),
        };
        assert!(!format!("{c:?}").contains("secret"));
    }
}
