//! What is wrong with a board. The rules are the same over MQTT and HTTP, so a board does
//! not look different because of the way to it.

use otc_core::{Diagnostic, HealthReport, Severity};

use super::{
    super::text::{finding, is_signal, metric},
    wire::{Parameters, Running, bad_reset},
};

const HOUR: u64 = 3600;
/// Kilobytes.
const LITTLE_MEMORY: f64 = 6.0;
const WEAK_SIGNAL: i32 = -80;

/// `found` is what the way to the board has already shown.
pub fn judge(
    mut found: Vec<Diagnostic>,
    running: &Running,
    parameters: Option<&Parameters>,
    crash: bool,
) -> HealthReport {
    use Severity::{Info, Warning};
    let reason = parameters
        .and_then(|p| p.restart_reason.as_deref())
        .and_then(bad_reset)
        .or(crash.then_some(("program hatası", "a program error")));
    let told = crash || parameters.is_some_and(|p| p.restart_reason.is_some());
    let recent = running.uptime_sec.is_some_and(|s| s < HOUR);
    // Whoever has run for an hour is past it, whatever the reason was.
    let knows_reset = running.uptime_sec.is_some_and(|s| s >= HOUR || told);
    if let Some((tr, en)) = reason.filter(|_| recent) {
        found.push(finding(
            Warning,
            "tasmota.reset",
            format!("Kart son bir saat içinde kendiliğinden yeniden başladı: {tr}."),
            format!("The board restarted by itself within the last hour: {en}."),
        ));
    }
    if crash {
        found.push(finding(
            Info,
            "tasmota.crash",
            "Kartta bir çökme kaydı duruyor. Tasmota sürümünü güncellemeyi düşünün.",
            "The board keeps a crash record. Consider an update of Tasmota.",
        ));
    }
    if let Some(kb) = running.heap.filter(|kb| *kb < LITTLE_MEMORY) {
        found.push(finding(
            Warning,
            "tasmota.memory",
            format!("Boş bellek yalnızca {kb} KB. Kart yakında durabilir; kullanılmayan işlevleri kapatın."),
            format!("Only {kb} KB of memory are free. The board may stop soon; turn off functions nobody uses."),
        ));
    }
    let signal = running.wifi.as_ref().and_then(|w| w.signal);
    let signal = signal.filter(|s| is_signal(*s));
    if let Some(dbm) = signal.filter(|s| *s < WEAK_SIGNAL) {
        found.push(finding(
            Warning,
            "tasmota.wifi",
            format!("Wi-Fi sinyali zayıf ({dbm} dBm). Erişim noktasını yaklaştırın veya anteni denetleyin."),
            format!("The Wi-Fi signal is weak ({dbm} dBm). Move the access point closer or check the antenna."),
        ));
    }
    let metrics = [
        running
            .uptime_sec
            .map(|s| metric("uptime", ("Çalışma süresi", "Uptime"), s as f64, "s")),
        running
            .heap
            .map(|kb| metric("heap_free", ("Boş bellek", "Free memory"), kb, "KB")),
        signal.map(|s| {
            let label = ("Wi-Fi sinyali", "Wi-Fi signal");
            metric("wifi_signal", label, f64::from(s), "dBm")
        }),
    ];
    let unread = [
        ("tasmota.reset", !knows_reset),
        ("tasmota.memory", running.heap.is_none()),
        ("tasmota.wifi", signal.is_none()),
    ];
    let unread = unread.into_iter().filter(|(_, is_unread)| *is_unread);
    HealthReport::of_computer(found, metrics.into_iter().flatten().collect())
        .unjudged(unread.map(|(code, _)| code.into()))
}
