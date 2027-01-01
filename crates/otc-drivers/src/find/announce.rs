//! Questions to a whole network at once. Whoever speaks the protocol answers by itself, so
//! this finds devices within seconds and without knocking at every address.

use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    time::Duration,
};

use otc_core::{DriverResult, Identity};
use tokio::{
    net::UdpSocket,
    time::{Instant, sleep, timeout_at},
};

use super::mdns::{self, Announcement};
use crate::enip;

/// The devices take up to two seconds, and a computer lets their answers in for three.
const LISTEN: Duration = Duration::from_millis(2600);
/// Datagrams get lost, so everything is asked twice.
const AGAIN: Duration = Duration::from_millis(900);
const MOST_ANSWERS: usize = 1000;

/// Where a question goes to. Tests use a simulator instead.
#[derive(Debug, Clone, Copy)]
pub struct Target {
    /// Our own address in that network.
    pub from: Ipv4Addr,
    pub to: SocketAddr,
}

/// Everybody who speaks EtherNet/IP: ListIdentity as a broadcast.
pub async fn cip(at: Target) -> DriverResult<Vec<(Ipv4Addr, Identity)>> {
    let question = enip::who_is_there()?.to_vec();
    let read = |d: &[u8]| Some(vec![enip::introduced(d).ok()?.identity()]);
    ask(at, vec![question], read).await
}

/// Everybody who announces itself.
pub async fn names(at: Target) -> DriverResult<Vec<(Ipv4Addr, Announcement)>> {
    let questions = mdns::SERVICES.iter().map(|s| mdns::question(s));
    let questions = questions.collect::<DriverResult<Vec<_>>>()?;
    ask(at, questions, |d| mdns::announcements(d).ok()).await
}

async fn ask<T: PartialEq>(
    at: Target,
    questions: Vec<Vec<u8>>,
    read: impl Fn(&[u8]) -> Option<Vec<T>>,
) -> DriverResult<Vec<(Ipv4Addr, T)>> {
    let socket = UdpSocket::bind((at.from, 0)).await?;
    socket.set_broadcast(true)?;
    socket2::SockRef::from(&socket).set_multicast_if_v4(&at.from)?;
    let start = Instant::now();
    let send = async {
        for round in 0..2 {
            if round > 0 {
                sleep(AGAIN).await;
            }
            for q in &questions {
                // A network without a way for this question is no reason to stop the search.
                let _ = socket.send_to(q, at.to).await;
                sleep(Duration::from_millis(20)).await;
            }
        }
    };
    let mut found = Vec::new();
    let receive = async {
        let mut buf = vec![0; 9000];
        while found.len() < MOST_ANSWERS {
            let Ok(answer) = timeout_at(start + LISTEN, socket.recv_from(&mut buf)).await else {
                break;
            };
            // Windows reports a closed port as an error of the next receive.
            let Ok((n, peer)) = answer else { continue };
            let IpAddr::V4(ip) = peer.ip() else { continue };
            for one in read(&buf[..n]).unwrap_or_default() {
                if !found.iter().any(|(a, known)| *a == ip && *known == one) {
                    found.push((ip, one));
                }
            }
        }
    };
    tokio::join!(send, receive);
    Ok(found)
}
