//! A peer that keeps the framing and fills it with anything.

use std::sync::atomic::{AtomicU64, Ordering};

use super::*;

struct Noise(AtomicU64);

impl Noise {
    /// Xorshift, so that a failure can be repeated.
    fn next(&self) -> u64 {
        let mut x = self.0.load(Ordering::Relaxed);
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0.store(x, Ordering::Relaxed);
        x
    }

    fn bytes(&self, count: usize) -> Vec<u8> {
        (0..count).map(|_| (self.next() >> 24) as u8).collect()
    }
}

impl Wire for Noise {
    type Session = ();

    fn frame_len(buf: &[u8]) -> Option<usize> {
        MapDevice::frame_len(buf)
    }

    fn reply(&self, _: &mut (), frame: &[u8]) -> Vec<Vec<u8>> {
        let function = frame[7];
        let count =
            usize::from(frame[10 % frame.len()]) * 256 + usize::from(frame[frame.len() - 1]);
        let size = match function {
            3 => 2 * count,
            _ => count.div_ceil(8),
        };
        let mut pdu = vec![function];
        match (function, self.next() % 8) {
            (_, 0) => pdu = vec![function | 0x80, self.next() as u8],
            (_, 1) => pdu.extend(self.bytes((self.next() % 20) as usize)),
            (0x2B, n) => {
                // Two objects of any number and length, right or one byte off.
                pdu.extend([0x0E, 1, 1, [0, 0xFF][n as usize % 2], self.next() as u8, 2]);
                for _ in 0..2 {
                    let text = self.bytes((self.next() % 30) as usize);
                    pdu.extend([(self.next() % 8) as u8, text.len() as u8]);
                    pdu.extend(text);
                }
                pdu.truncate(pdu.len() - usize::from(n == 2));
            }
            (_, n) => {
                let size = size + usize::from(n == 2);
                pdu.push(size as u8);
                pdu.extend(self.bytes(size));
            }
        }
        let length = (pdu.len() as u16 + 1).to_be_bytes();
        vec![[&frame[..4], &length, &frame[6..7], &pdu].concat()]
    }
}

#[tokio::test]
async fn noise_is_never_taken_for_a_state_and_never_ends_in_a_panic() {
    let (_sim, ep) = tcp(Noise(AtomicU64::new(0x2026_1229))).await;
    for round in 0..150 {
        for profile in ALL {
            let d = MapDriver(profile);
            if let Ok(h) = d.health(&ep).await {
                assert_eq!(h.mode, RunMode::Unknown, "{} {round}", profile.id);
                assert!(h.metrics.is_empty(), "{} {round}", profile.id);
            }
            let _ = d.identify(&ep).await;
            let _ = d.fingerprint(&ep).await;
            let _ = d.read_io(&ep, &[IoRange::new("Y0", 256)]).await;
        }
    }
}
