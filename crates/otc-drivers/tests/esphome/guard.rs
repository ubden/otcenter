//! The driver only asks.

use otc_core::Driver;
use otc_core::{DriverError, Evidence, Function};
use otc_drivers::esphome::{ALLOWED, EsphomeDriver, Link};

use super::plant::*;

/// Name and version 1.10 of the API, and nothing else.
const GREETING: &[u8] = b"\x0a\x08OTCenter\x10\x01\x18\x0a";

#[tokio::test]
async fn every_other_message_is_blocked_before_it_leaves() {
    for (sim, ep) in [boiler().await, open_boiler().await] {
        let mut link = Link::open(&ep).await.unwrap();
        let before = sim.requests();
        for kind in (0..=u16::MAX).filter(|k| !ALLOWED.contains(k)) {
            let sent = link.send(kind, &[]).await;
            assert!(matches!(sent, Err(DriverError::Blocked(_))), "{kind}");
        }
        // Password, cover, fan, light, switch, service, number, select, lock, button, new
        // encryption key: the numbers of api.proto, with the content they would have.
        for kind in [3, 30, 31, 32, 33, 42, 51, 54, 60, 62, 124] {
            let sent = link.send(kind, &[0x0d, 1, 0, 0, 0, 0x10, 1]).await;
            assert!(matches!(sent, Err(DriverError::Blocked(_))), "{kind}");
        }
        // Allowed messages carry nothing, and the greeting nothing new.
        for kind in ALLOWED {
            let sent = link.send(kind, &[0x10, 1]).await;
            assert!(matches!(sent, Err(DriverError::Blocked(_))), "{kind}");
        }
        // Field 4 of the greeting makes the board call its visitor back from then on.
        for more in [&[0x20, 1][..], &[0x20, 0], &[0]] {
            let sent = link.send(1, &[GREETING, more].concat()).await;
            assert!(matches!(sent, Err(DriverError::Blocked(_))), "{more:?}");
        }
        link.close().await;
        let seen: Vec<u16> = sim.device.seen().iter().map(|(kind, _)| *kind).collect();
        assert_eq!(seen, [1, 5]);
        assert_eq!(sim.requests(), before + 1);
    }
}

#[tokio::test]
async fn a_full_run_sends_only_questions() {
    for (sim, ep) in [boiler().await, open_boiler().await] {
        let errors = run_all(&ep).await;
        assert!(errors[..4].iter().all(Option::is_none), "{errors:?}");
        // ESPHome gives no program away.
        assert!(matches!(errors[4], Some(DriverError::Unsupported(_))));
        let seen = sim.device.seen();
        assert!(seen.len() > 8);
        for (kind, data) in seen {
            assert!(ALLOWED.contains(&kind), "{kind}");
            let content = if kind == 1 { GREETING } else { &[] };
            assert_eq!(data, content, "{kind}");
        }
        assert!(sim.device.with(|b| b.obeyed.is_empty()));
    }
}

#[test]
fn nothing_is_claimed_beyond_the_simulator() {
    let info = EsphomeDriver.info();
    assert_eq!((info.id.as_str(), info.default_port), ("esphome", 6053));
    let functions: Vec<_> = info.capabilities.iter().map(|c| c.function).collect();
    use Function::*;
    assert_eq!(functions, [Identify, Health, Fingerprint, Io]);
    for c in info.capabilities {
        assert_eq!(c.evidence, Evidence::Simulated);
        assert!(!c.note.tr.is_empty() && !c.note.en.is_empty());
    }
}
