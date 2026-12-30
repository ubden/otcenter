//! The health of a board that is asked over HTTP.

use otc_core::{HealthReport, Severity};

use super::answers::{Crash, Parameters, Running, part};
use crate::{boards::text::finding, mqtt::tasmota::health};

/// `None` when the answer is not the one to `Status 0`.
pub fn judge(status: &[u8], is_open: bool) -> Option<HealthReport> {
    let running: Running = part(status, "StatusSTS")?;
    let parameters: Option<Parameters> = part(status, "StatusPRM");
    let crash = part::<Crash>(status, "StatusSTK").is_some();
    let open = is_open.then(|| {
        finding(
            Severity::Warning,
            "tasmota.no_password",
            "Web parolası yok: ağdaki herkes rölelerini açıp kapatabilir ve ayarlarını değiştirebilir. Kartın web sayfasında bir parola belirleyin.",
            "There is no web password: everybody on the network can switch its relays and change its settings. Set a password on the web page of the board.",
        )
    });
    Some(health::judge(
        open.into_iter().collect(),
        &running,
        parameters.as_ref(),
        crash,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_that_are_missing_or_impossible_are_left_out() {
        let of = |sts: &str| judge(format!(r#"{{"StatusSTS":{sts}}}"#).as_bytes(), false).unwrap();
        assert!(of("{}").metrics.is_empty());
        let odd = of(r#"{"Wifi":{"Signal":31}}"#);
        assert!(odd.metrics.is_empty() && odd.diagnostics.is_empty());
        assert_eq!(of(r#"{"UptimeSec":5,"Heap":25}"#).metrics.len(), 2);
        assert!(judge(br#"{"Command":"Unknown"}"#, false).is_none());

        let (reset, memory, wifi) = ("tasmota.reset", "tasmota.memory", "tasmota.wifi");
        assert_eq!(of("{}").unjudged, [reset, memory, wifi]);
        assert_eq!(odd.unjudged, [reset, memory, wifi]);
        // Its reason was left out, which only matters soon after a start.
        assert_eq!(of(r#"{"UptimeSec":5,"Heap":25}"#).unjudged, [reset, wifi]);
        assert_eq!(of(r#"{"UptimeSec":3600,"Heap":25}"#).unjudged, [wifi]);
        let told = br#"{"StatusSTS":{"UptimeSec":5,"Heap":25,"Wifi":{"Signal":-60}},
            "StatusPRM":{"RestartReason":"Power On"}}"#;
        assert_eq!(judge(told, false).unwrap().unjudged, [""; 0]);
    }
}
