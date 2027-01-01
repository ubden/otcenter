//! The search for devices against virtual ones that share a port and differ in the address,
//! as in a real network.

#[path = "find/announced.rs"]
mod announced;
#[path = "find/greetings.rs"]
mod greetings;
#[path = "find/range.rs"]
mod range;

use std::{
    net::Ipv4Addr,
    sync::atomic::{AtomicU8, Ordering},
    time::Duration,
};

use otc_drivers::find::{Call, FoundDevice, FoundWay, Network, Pace, Range, Search, Step, Way};
use otc_sim::{Sim, Wire};
use tokio::sync::mpsc;

/// Addresses of this computer that nobody else uses, a net of its own for each test.
fn net() -> impl Fn(u8) -> Ipv4Addr {
    static NEXT: AtomicU8 = AtomicU8::new(1);
    let c = NEXT.fetch_add(1, Ordering::Relaxed);
    move |d| Ipv4Addr::new(127, 88, c, d)
}

async fn at<W: Wire>(ip: Ipv4Addr, port: u16, device: W) -> Sim<W> {
    Sim::tcp((ip, port), device).await.unwrap()
}

fn search(range: &str, way: Option<Way>) -> Search {
    Search {
        range: Range::parse(range).unwrap(),
        way,
        own: vec![Network {
            address: Ipv4Addr::LOCALHOST,
            prefix: 8,
        }],
        pace: Pace {
            hosts: 16,
            ping: Duration::from_millis(200),
            knock: Duration::from_millis(150),
            answer: Duration::from_millis(400),
        },
    }
}

fn way(driver: &str, port: u16) -> Option<Way> {
    Some(Way {
        driver: driver.into(),
        port: Some(port),
        ..Way::default()
    })
}

/// The last word about each address, in the order of the addresses.
async fn run(search: Search, calls: Vec<Call>) -> Vec<FoundDevice> {
    let total = search.range.len();
    let (out, mut steps) = mpsc::channel(4);
    let task = tokio::spawn(search.run_at(calls, out));
    let mut found: Vec<FoundDevice> = Vec::new();
    let mut last = 0;
    while let Some(step) = steps.recv().await {
        match step {
            Step::Device(d) => {
                found.retain(|f| f.address != d.address);
                found.push(d);
            }
            Step::Progress { done, total: of } => {
                assert_eq!((done, of), (last + 1, total));
                last = done;
            }
        }
    }
    task.await.unwrap();
    assert_eq!(last, total, "every address was looked at");
    found.sort_by_key(|d| d.address.parse::<Ipv4Addr>().unwrap());
    found
}

fn only(d: &FoundDevice) -> &FoundWay {
    assert_eq!(d.ways.len(), 1, "{d:?}");
    &d.ways[0]
}
