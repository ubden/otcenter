//! Which network card has an address, from what the system knows already. Nothing is sent.

use std::net::Ipv4Addr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Neighbour {
    pub mac: [u8; 6],
    /// It has answered a moment ago and is not only remembered.
    pub is_there: bool,
}

/// Only for addresses in a network of our own; behind a router nobody knows the card.
#[cfg(windows)]
pub fn neighbour(ip: Ipv4Addr) -> Option<Neighbour> {
    use windows::Win32::{
        NetworkManagement::IpHelper::{FreeMibTable, GetIpNetTable2, MIB_IPNET_TABLE2},
        Networking::WinSock::{AF_INET, NlnsReachable},
    };

    let mut table: *mut MIB_IPNET_TABLE2 = std::ptr::null_mut();
    // SAFETY: the API fills the pointer with a table of its own, which is freed below.
    if unsafe { GetIpNetTable2(AF_INET, &mut table) }.is_err() || table.is_null() {
        return None;
    }
    // SAFETY: the table holds `NumEntries` rows from its first one on, and it lives until it is
    // freed after the last look at a row. With AF_INET every address in it is an IPv4 address.
    let found = unsafe {
        let rows = std::slice::from_raw_parts(
            (&raw const (*table).Table)
                .cast::<windows::Win32::NetworkManagement::IpHelper::MIB_IPNET_ROW2>(),
            (*table).NumEntries as usize,
        );
        rows.iter().find_map(|row| {
            let same = row.Address.Ipv4.sin_addr.S_un.S_addr.to_ne_bytes() == ip.octets();
            let mac: [u8; 6] = row.PhysicalAddress[..6].try_into().ok()?;
            (same && row.PhysicalAddressLength == 6 && mac != [0; 6]).then_some(Neighbour {
                mac,
                is_there: row.State == NlnsReachable,
            })
        })
    };
    // SAFETY: allocated by the call above and not used any more.
    unsafe { FreeMibTable(table.cast()) };
    found
}

#[cfg(not(windows))]
pub fn neighbour(ip: Ipv4Addr) -> Option<Neighbour> {
    in_table(&std::fs::read_to_string("/proc/net/arp").ok()?, ip)
}

/// A line of `/proc/net/arp`: address, kind of card, flags, number of the card, mask, interface.
#[cfg_attr(
    all(windows, not(test)),
    expect(dead_code, reason = "Linux keeps its list in a file")
)]
fn in_table(text: &str, ip: Ipv4Addr) -> Option<Neighbour> {
    const COMPLETE: u32 = 2;
    text.lines().find_map(|line| {
        let mut parts = line.split_whitespace();
        let same = parts.next()?.parse::<Ipv4Addr>().ok()? == ip;
        let flags = u32::from_str_radix(parts.nth(1)?.strip_prefix("0x")?, 16).ok()?;
        let mut mac = [0; 6];
        let mut digits = parts.next()?.split(':');
        for byte in &mut mac {
            *byte = u8::from_str_radix(digits.next()?, 16).ok()?;
        }
        (same && flags & COMPLETE != 0 && mac != [0; 6]).then_some(Neighbour {
            mac,
            is_there: true,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_of_linux_is_read() {
        let text = "IP address       HW type     Flags       HW address            Mask     Device\n\
                    192.168.0.1      0x1         0x2         00:18:23:0a:0b:0c     *        eth0\n\
                    192.168.0.9      0x1         0x0         00:00:00:00:00:00     *        eth0\n";
        let at = |ip: &str| in_table(text, ip.parse().unwrap()).map(|n| n.mac);
        assert_eq!(at("192.168.0.1"), Some([0, 0x18, 0x23, 0x0A, 0x0B, 0x0C]));
        assert_eq!(at("192.168.0.9"), None);
        assert_eq!(at("192.168.0.2"), None);
    }

    /// Nobody has the address of a documentation network, whatever computer runs this.
    #[test]
    fn a_stranger_has_no_card() {
        assert_eq!(neighbour(Ipv4Addr::new(192, 0, 2, 1)), None);
    }
}
