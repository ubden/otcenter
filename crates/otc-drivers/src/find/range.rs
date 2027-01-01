//! The addresses a person wants to have searched.

use std::net::Ipv4Addr;

/// Four networks of the usual size. More would take minutes and is mostly a typing mistake.
pub const MOST: u32 = 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    first: u32,
    last: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeError {
    /// Not an address, a network or two addresses with a dash.
    Unreadable,
    TooLarge,
    /// Addresses of the internet. Devices of a plant are never there, somebody else's may be.
    Public,
}

/// One of our own network connections.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Network {
    pub address: Ipv4Addr,
    pub prefix: u8,
}

impl Network {
    fn mask(&self) -> u32 {
        u32::MAX
            .checked_shl(32 - u32::from(self.prefix.min(32)))
            .unwrap_or(0)
    }

    pub fn contains(&self, ip: Ipv4Addr) -> bool {
        (u32::from(ip) ^ u32::from(self.address)) & self.mask() == 0
    }

    pub fn broadcast(&self) -> Ipv4Addr {
        Ipv4Addr::from(u32::from(self.address) | !self.mask())
    }

    /// The first address names the network, the last one means everybody in it.
    pub fn is_for_all(&self, ip: Ipv4Addr) -> bool {
        let first = Ipv4Addr::from(u32::from(self.address) & self.mask());
        self.prefix < 31 && !ip.is_loopback() && (ip == first || ip == self.broadcast())
    }

    /// The part of the network around our own address that a search can take at once.
    pub fn suggestion(&self) -> String {
        let prefix = self.prefix.clamp(24, 32);
        let part = Self { prefix, ..*self };
        let first = Ipv4Addr::from(u32::from(self.address) & part.mask());
        format!("{first}/{prefix}")
    }
}

impl Range {
    /// `192.168.0.0/24`, `192.168.0.10-50`, `192.168.0.10 - 192.168.1.20` or one address.
    pub fn parse(text: &str) -> Result<Self, RangeError> {
        let address = |t: &str| {
            t.trim()
                .parse::<Ipv4Addr>()
                .map(u32::from)
                .map_err(|_| RangeError::Unreadable)
        };
        let (first, last) = if let Some((start, prefix)) = text.split_once('/') {
            let prefix: u8 = prefix.trim().parse().map_err(|_| RangeError::Unreadable)?;
            if !(1..=32).contains(&prefix) {
                return Err(RangeError::Unreadable);
            }
            let size = 1u64 << (32 - prefix);
            if size > MOST.into() {
                return Err(RangeError::TooLarge);
            }
            let (own, size) = (address(start)?, size as u32);
            let first = own & !(size - 1);
            match size {
                1 | 2 => (first, first + size - 1),
                // The first address names the network, the last one means everybody.
                _ => (first + 1, first + size - 2),
            }
        } else if let Some((from, to)) = text.split_once(['-', '–']) {
            let first = address(from)?;
            let last = match to.trim().parse::<u8>() {
                Ok(end) => first & !0xFF | u32::from(end),
                Err(_) => address(to)?,
            };
            (first, last)
        } else {
            let one = address(text)?;
            (one, one)
        };
        if last < first {
            return Err(RangeError::Unreadable);
        }
        if last - first >= MOST {
            return Err(RangeError::TooLarge);
        }
        let range = Self { first, last };
        // Private blocks are larger than a range may be, so both ends tell about all between.
        let (a, b) = (Ipv4Addr::from(first), Ipv4Addr::from(last));
        if is_inside(a) && is_inside(b) {
            Ok(range)
        } else {
            Err(RangeError::Public)
        }
    }

    pub fn contains(&self, ip: Ipv4Addr) -> bool {
        (self.first..=self.last).contains(&u32::from(ip))
    }

    pub fn len(&self) -> u32 {
        self.last - self.first + 1
    }

    pub fn is_empty(&self) -> bool {
        false
    }

    pub fn iter(&self) -> impl Iterator<Item = Ipv4Addr> + use<> {
        (self.first..=self.last).map(Ipv4Addr::from)
    }

    /// Whether some of its addresses are in this network.
    pub fn touches(&self, n: &Network) -> bool {
        let start = u32::from(n.address) & n.mask();
        self.first <= u32::from(n.broadcast()) && start <= self.last
    }
}

/// Addresses that are never handed out on the internet: RFC 1918, 3927, 6598 and this computer.
fn is_inside(ip: Ipv4Addr) -> bool {
    let [a, b, ..] = ip.octets();
    ip.is_private() || ip.is_link_local() || ip.is_loopback() || (a == 100 && b & 0xC0 == 64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ends(text: &str) -> Result<(String, String, u32), RangeError> {
        let r = Range::parse(text)?;
        let list: Vec<_> = r.iter().collect();
        assert_eq!(list.len() as u32, r.len());
        assert!(list.iter().all(|ip| r.contains(*ip)));
        Ok((
            list[0].to_string(),
            list.last().unwrap().to_string(),
            r.len(),
        ))
    }

    fn is(from: &str, to: &str, n: u32) -> Result<(String, String, u32), RangeError> {
        Ok((from.into(), to.into(), n))
    }

    #[test]
    fn two_addresses_of_a_network_belong_to_nobody() {
        let at = |address: &str, prefix| Network {
            address: address.parse().unwrap(),
            prefix,
        };
        let all = |n: Network, ip: &str| n.is_for_all(ip.parse().unwrap());
        let usual = at("192.168.0.20", 24);
        assert!(all(usual, "192.168.0.0") && all(usual, "192.168.0.255"));
        assert!(!all(usual, "192.168.0.1") && !all(usual, "192.168.1.255"));
        // In a larger network such an address belongs to a device, and a link of two has no others.
        assert!(!all(at("10.1.2.3", 16), "10.1.0.255"));
        assert!(!all(at("10.0.0.4", 31), "10.0.0.5"));
    }

    #[test]
    fn a_range_is_read_in_every_usual_way() {
        assert_eq!(
            ends("192.168.0.0/24"),
            is("192.168.0.1", "192.168.0.254", 254)
        );
        assert_eq!(
            ends(" 192.168.0.77 / 24 "),
            is("192.168.0.1", "192.168.0.254", 254)
        );
        assert_eq!(ends("10.1.0.0/22"), is("10.1.0.1", "10.1.3.254", 1022));
        assert_eq!(ends("10.0.0.4/31"), is("10.0.0.4", "10.0.0.5", 2));
        assert_eq!(ends("10.0.0.4/32"), is("10.0.0.4", "10.0.0.4", 1));
        assert_eq!(
            ends("192.168.0.10-50"),
            is("192.168.0.10", "192.168.0.50", 41)
        );
        assert_eq!(
            ends("192.168.0.250 – 192.168.1.3"),
            is("192.168.0.250", "192.168.1.3", 10)
        );
        assert_eq!(ends("172.16.0.9"), is("172.16.0.9", "172.16.0.9", 1));
    }

    #[test]
    fn everything_else_is_refused() {
        use RangeError::*;
        for (text, why) in [
            ("", Unreadable),
            ("plc1", Unreadable),
            ("192.168.0.0/33", Unreadable),
            ("192.168.0.0/0", Unreadable),
            ("192.168.0.50-10", Unreadable),
            ("192.168.0.10-", Unreadable),
            ("192.168.0.0/21", TooLarge),
            ("10.0.0.0/8", TooLarge),
            ("10.0.0.0-10.0.4.0", TooLarge),
            ("8.8.8.0/24", Public),
            ("172.32.0.1", Public),
            ("9.255.255.250-10.0.0.5", Public),
            ("192.168.255.250-192.169.0.5", Public),
        ] {
            assert_eq!(ends(text), Err(why), "{text}");
        }
    }

    #[test]
    fn a_network_suggests_the_part_around_us() {
        let n = |a: &str, prefix| Network {
            address: a.parse().unwrap(),
            prefix,
        };
        assert_eq!(n("10.20.30.40", 16).suggestion(), "10.20.30.0/24");
        assert_eq!(n("192.168.5.130", 26).suggestion(), "192.168.5.128/26");
        assert_eq!(
            n("192.168.5.130", 24).broadcast().to_string(),
            "192.168.5.255"
        );
        let range = Range::parse("192.168.5.0/24").unwrap();
        assert!(range.touches(&n("192.168.5.130", 26)));
        assert!(range.touches(&n("192.168.1.1", 16)));
        assert!(!range.touches(&n("192.168.6.1", 24)));
    }
}
