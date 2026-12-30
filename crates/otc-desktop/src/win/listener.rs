//! Which program takes connections at an address of this computer.

use std::net::{IpAddr, SocketAddr};

use windows::Win32::{
    Foundation::{ERROR_INSUFFICIENT_BUFFER, NO_ERROR},
    NetworkManagement::IpHelper::{
        GetExtendedTcpTable, MIB_TCP6ROW_OWNER_PID, MIB_TCPROW_OWNER_PID,
        TCP_TABLE_OWNER_PID_LISTENER,
    },
    Networking::WinSock::{AF_INET, AF_INET6},
};

use crate::decide::Listener;

pub fn at(server: SocketAddr) -> Listener {
    let all = match server {
        SocketAddr::V4(_) => rows(AF_INET.0, |row: &MIB_TCPROW_OWNER_PID| {
            let address = IpAddr::from(row.dwLocalAddr.to_ne_bytes());
            (address, row.dwLocalPort, row.dwOwningPid)
        }),
        SocketAddr::V6(_) => rows(AF_INET6.0, |row: &MIB_TCP6ROW_OWNER_PID| {
            let address = IpAddr::from(row.ucLocalAddr);
            (address, row.dwLocalPort, row.dwOwningPid)
        }),
    };
    // The port stands in the first two bytes, the larger one first.
    let here: Vec<_> = all
        .into_iter()
        .filter(|(_, port, _)| (*port as u16).swap_bytes() == server.port())
        .collect();
    // A program that listens at this very address gets the connection, not one that takes all.
    let one = here.iter().find(|(address, ..)| *address == server.ip());
    let one = one.or_else(|| here.iter().find(|(address, ..)| address.is_unspecified()));
    let Some((.., process)) = one else {
        return Listener::Unknown;
    };
    let own = otc_service::own_sid().ok();
    Listener::Program {
        process: *process,
        own: own.is_some() && own == otc_service::sid_of(*process).ok(),
    }
}

fn rows<Row, T>(family: u16, read: impl Fn(&Row) -> T) -> Vec<T> {
    let mut table: Vec<u32> = Vec::new();
    // It can grow between two calls.
    for _ in 0..5 {
        let mut size = size_of_val(&table[..]) as u32;
        let to = (!table.is_empty()).then_some(table.as_mut_ptr().cast());
        let kind = TCP_TABLE_OWNER_PID_LISTENER;
        // SAFETY: the size belongs to the table.
        let code = unsafe { GetExtendedTcpTable(to, &mut size, false, family.into(), kind, 0) };
        if code == NO_ERROR.0 && !table.is_empty() {
            let count = table[0] as usize;
            // SAFETY: Windows has written so many rows behind their number. All fields are
            // numbers of at most 32 bits, so the table is aligned for them.
            let found = unsafe { std::slice::from_raw_parts(table.as_ptr().add(1).cast(), count) };
            return found.iter().map(&read).collect();
        }
        if code != ERROR_INSUFFICIENT_BUFFER.0 {
            break;
        }
        table = vec![0; size as usize / 4 + 64];
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;

    use super::*;

    #[test]
    fn a_listener_is_found_by_its_address() {
        let own = Listener::Program {
            process: std::process::id(),
            own: true,
        };
        for address in ["127.0.0.1:0", "[::1]:0"] {
            let server = TcpListener::bind(address).unwrap();
            let address = server.local_addr().unwrap();
            assert_eq!(at(address), own, "{address}");
            drop(server);
            assert_eq!(at(address), Listener::Unknown, "{address}");
        }
        // One that listens everywhere is there as well.
        let server = TcpListener::bind("0.0.0.0:0").unwrap();
        let port = server.local_addr().unwrap().port();
        assert_eq!(at(([127, 0, 0, 1], port).into()), own);
    }
}
