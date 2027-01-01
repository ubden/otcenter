//! Who answers, and which of the ways to ask applies to it.

use otc_core::{DriverError, DriverResult, Identity};

use crate::net::{Bytes, text};

const ROCKWELL: u16 = 1;
const COMMUNICATION: u16 = 0x0C;
const CONTROLLER: u16 = 0x0E;
const IDENTITY_ITEM: u16 = 0x0C;

const VENDORS: [(u16, &str); 10] = [
    (ROCKWELL, "Rockwell Automation"),
    (5, "Reliance Electric"),
    (46, "ABB"),
    (47, "Omron"),
    (161, "Mitsubishi Electric"),
    (243, "Schneider Electric"),
    (259, "LS ELECTRIC"),
    (799, "Delta Electronics"),
    (1251, "Siemens"),
    (1596, "Weintek"),
];

/// Decides what may be asked. The same request means something else, or does harm, on
/// another family, so a device that is not recognised is only identified.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    /// ControlLogix, CompactLogix and GuardLogix: the controller sits in a slot.
    Logix,
    Micro800,
    /// SLC 5/05 and MicroLogix, also behind the interface 1761-NET-ENI.
    Slc,
    /// PLC-5 with Ethernet.
    Plc5,
    Other,
}

/// Attributes 1 to 7 of the Identity object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CipIdentity {
    vendor: u16,
    kind: u16,
    revision: (u8, u8),
    pub status: u16,
    serial: u32,
    pub name: Option<String>,
}

impl CipIdentity {
    /// Some devices add further fields behind the name; they are left alone.
    pub fn parse(d: &[u8]) -> DriverResult<Self> {
        Ok(Self {
            vendor: d.le16(0)?,
            kind: d.le16(2)?,
            revision: (d.u8_at(6)?, d.u8_at(7)?),
            status: d.le16(8)?,
            serial: d.le32(10)?,
            name: text(d.slice(15, d.u8_at(14)?.into())?),
        })
    }

    /// Finds the identity in the answer to ListIdentity: a list of items, each with its
    /// type and length, in which the identity follows a version and a socket address.
    pub fn listed(d: &[u8]) -> DriverResult<Self> {
        let mut found = None;
        let mut at = 2;
        for _ in 0..d.le16(0)? {
            let item = d.slice(at + 4, d.le16(at + 2)?.into())?;
            if d.le16(at)? == IDENTITY_ITEM && found.is_none() {
                let identity = item.get(18..).unwrap_or_default();
                // The state of the device follows the name.
                identity.u8_at(15 + usize::from(identity.u8_at(14)?))?;
                found = Some(Self::parse(identity)?);
            }
            at += 4 + item.len();
        }
        if at != d.len() {
            return Err(DriverError::protocol(
                "list of identities has a wrong length",
            ));
        }
        found.ok_or_else(|| DriverError::Unsupported("the device does not identify itself".into()))
    }

    pub fn family(&self) -> Family {
        let name = self.name.as_deref().unwrap_or_default();
        let any = |prefixes: &[&str]| prefixes.iter().any(|p| name.starts_with(p));
        match self.kind {
            _ if self.vendor != ROCKWELL => Family::Other,
            _ if any(&["2080"]) => Family::Micro800,
            _ if any(&["1747-L"]) => Family::Slc,
            _ if any(&["1761-", "1762-", "1763-", "1764-", "1765-", "1766-"]) => Family::Slc,
            _ if any(&["1785-L"]) => Family::Plc5,
            CONTROLLER if any(&["1756-L", "1769-L", "5069-L"]) => Family::Logix,
            // An adapter for remote inputs and outputs; there is no controller behind it.
            COMMUNICATION if name.contains("-AEN") => Family::Other,
            // An Ethernet module or port in front of the controller.
            COMMUNICATION if any(&["1756-", "1768-", "1769-", "5069-"]) => Family::Logix,
            _ => Family::Other,
        }
    }

    /// Whether the status word has the meaning that Rockwell gives it for Logix.
    pub fn is_logix_controller(&self) -> bool {
        self.vendor == ROCKWELL && self.kind == CONTROLLER && self.family() != Family::Micro800
    }

    pub fn identity(&self) -> Identity {
        let vendor = VENDORS.iter().find(|(code, _)| *code == self.vendor);
        let mut id = Identity {
            vendor: vendor.map(|(_, name)| (*name).into()),
            model: self.name.clone(),
            serial: Some(format!("{:08X}", self.serial)),
            firmware: Some(format!("{}.{}", self.revision.0, self.revision.1)),
            ..Identity::default()
        };
        if vendor.is_none() {
            id.extra
                .insert("cip_vendor".into(), self.vendor.to_string());
        }
        // The names of Rockwell controllers and modules begin with the catalogue number.
        if self.vendor == ROCKWELL {
            let first = self.name.as_deref().and_then(|n| n.split(' ').next());
            id.order_code = first
                .filter(|w| w.starts_with(|c: char| c.is_ascii_digit()))
                .map(Into::into);
        }
        id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(vendor: u16, kind: u16, name: &str) -> CipIdentity {
        CipIdentity {
            vendor,
            kind,
            revision: (1, 1),
            status: 0,
            serial: 1,
            name: Some(name.into()),
        }
    }

    #[test]
    fn only_recognised_devices_get_a_family() {
        for (vendor, kind, name, family) in [
            (1, 0x0E, "1769-L24ER-QB1B/A LOGIX5324ER", Family::Logix),
            (1, 0x0C, "1769-L32E Ethernet Port", Family::Logix),
            (1, 0x0C, "1756-EN2T/D", Family::Logix),
            (1, 0x0E, "2080-LC50-48QWB", Family::Micro800),
            (1, 0x0E, "1747-L551 A/F - DC 2.19", Family::Slc),
            (1, 0x0E, "1763-L16BWA B/14.00", Family::Slc),
            (1, 0x0C, "1761-NET-ENI/D", Family::Slc),
            (1, 0x0E, "1785-L40E", Family::Plc5),
            // An adapter, an input module, a drive, a panel, and the same name elsewhere.
            (1, 0x0C, "1734-AENT", Family::Other),
            (1, 0x0C, "1769-AENTR/A", Family::Other),
            (1, 0x0C, "5069-AENTR/A", Family::Other),
            (1, 0x0C, "1769-AEN", Family::Other),
            (1, 0x07, "1756-IB16", Family::Other),
            (1, 0x0C, "1747-AENTR", Family::Other),
            (1, 0x18, "PanelView Plus 7", Family::Other),
            (47, 0x0C, "1756-L83E", Family::Other),
            (243, 0x0E, "BMEP584040", Family::Other),
            (1, 0x0E, "", Family::Other),
        ] {
            assert_eq!(device(vendor, kind, name).family(), family, "{name}");
        }
        assert!(!device(1, 0x0E, "2080-LC50-48QWB").is_logix_controller());
    }

    #[test]
    fn only_catalogue_numbers_become_an_order_code() {
        let code = |vendor, name| device(vendor, 0x0E, name).identity().order_code;
        assert_eq!(code(1, "1747-L551 A/F").as_deref(), Some("1747-L551"));
        assert_eq!(code(1, "PanelView Plus 7"), None);
        assert_eq!(code(47, "1234 X"), None);
        let id = device(9999, 0x0E, "X").identity();
        assert_eq!((id.vendor, id.extra["cip_vendor"].as_str()), (None, "9999"));
    }
}
