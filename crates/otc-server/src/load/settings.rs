//! The settings file of a board: the header that the sketches of `boards/otcenter-node`
//! include, filled in for one device as far as OTCenter knows the values. Passwords are not
//! among them: their places stay empty, and the file says who fills them in.

use std::{fmt::Write, net::IpAddr};

use otc_core::Endpoint;
use otc_drivers::mqtt::{self, Encryption, Station};
use otc_store::{audit, device};
use serde_json::json;

use super::{key::LoadTrust, look::DRIVER, trust};
use crate::{
    App,
    error::{ApiError, ApiResult},
    network,
};

/// The name under which the sketches look for the file.
pub const SETTINGS_FILE: &str = "otcenter_config.h";

/// What a person fills in without OTCenter.
const EXAMPLE: &str =
    include_str!("../../../../boards/otcenter-node/src/otcenter_config.example.h");
/// Behind this line the example has only code, which is the same in every file.
const CODE: &str = "// Buradan aşağısını değiştirmeyin.\n";

/// Belongs to nobody in the plant and needs the internet.
const PUBLIC_CLOCK: &str = "pool.ntp.org";

/// Where a board finds the broker.
enum Broker {
    /// OTCenter uses the same address.
    At(String),
    /// On this computer, with its address in the network if there is only one.
    Here(Option<String>),
    /// What OTCenter uses is of no use to a board.
    Unusable(String),
}

struct Settings {
    /// The device as people call it; anything may stand in it.
    device: String,
    station: Station,
    broker: Broker,
    trust: LoadTrust,
    /// Empty: a public one.
    time_server: String,
}

pub async fn settings(
    app: &App,
    device_id: &str,
    time_server: &str,
    actor: &str,
) -> ApiResult<String> {
    let time_server = clock(time_server)?;
    let id = device_id.to_owned();
    let d = app.db.run(move |c| device(c, &id)).await?;
    if d.driver.as_deref() != Some(DRIVER) {
        return Err(ApiError::conflict("load_unsupported"));
    }
    if d.host.is_empty() {
        return Err(ApiError::conflict("not_monitored"));
    }
    // Without the account, so that no password is even at hand here.
    let mut ep = Endpoint::new(&d.host);
    (ep.port, ep.options) = (d.port, d.options);
    let station = mqtt::station(&ep)?;
    let settings = Settings {
        device: d.name,
        broker: broker(app, &station.broker).await,
        station,
        trust: trust(app).await?,
        time_server,
    };
    let detail = json!({
        "board": settings.station.board, "time_server": settings.time_server,
        "can_load": settings.trust.certificate.is_some(),
    });
    let (actor, name) = (actor.to_owned(), settings.device.clone());
    app.db
        .run(move |c| audit(c, &actor, "load.settings", &name, detail))
        .await?;
    Ok(settings.header())
}

fn clock(text: &str) -> ApiResult<String> {
    let text = text.trim();
    let known = |b: u8| b.is_ascii_alphanumeric() || b == b'.' || b == b'-';
    if text.len() > 253 || !text.bytes().all(known) || is_local_name(text) {
        return Err(ApiError::invalid("invalid_time_server"));
    }
    Ok(text.into())
}

/// The boards ask only the name server of the network, which does not know these names.
fn is_local_name(host: &str) -> bool {
    host.to_ascii_lowercase().ends_with(".local")
}

/// What to show of an address that a board cannot use. A name and password in front of an `@`
/// are left out: the file promises to hold none.
fn unusable(host: &str) -> Option<&str> {
    let known = |b: u8| b.is_ascii_alphanumeric() || b".-_".contains(&b);
    let is_usable = host.bytes().all(known) && !is_local_name(host);
    (!is_usable).then(|| host.rsplit('@').next().unwrap_or_default())
}

async fn broker(app: &App, host: &str) -> Broker {
    let ip = host.parse::<IpAddr>().ok();
    let is_here = host.eq_ignore_ascii_case("localhost")
        || ip.is_some_and(|ip| ip.is_loopback() || ip.is_unspecified());
    if app.demo.has(host) {
        Broker::Unusable(host.into())
    } else if is_here {
        let access = app.network.state.borrow().access.clone();
        let chosen = access
            .address
            .filter(|ip| access.enabled && !ip.is_loopback());
        let own = match chosen {
            Some(ip) => Some(ip),
            None => network::own_address_towards("127.0.0.1").await,
        };
        Broker::Here(own.map(|ip| ip.to_string()))
    } else if let Some(shown) = unusable(host) {
        Broker::Unusable(shown.into())
    } else {
        Broker::At(host.into())
    }
}

/// A string literal of C++ that holds exactly this text.
fn quoted(text: &str) -> String {
    let mut out = String::from('"');
    for b in text.bytes() {
        match b {
            // Two question marks in a row can begin a trigraph.
            b'"' | b'\\' | b'?' => out.extend(['\\', b as char]),
            b' '..=b'~' => out.push(b as char),
            // Three digits, so that a digit behind them does not belong to the number.
            _ => {
                let _ = write!(out, "\\{b:03o}");
            }
        }
    }
    out.push('"');
    out
}

/// Text for a comment. Whatever could end the comment, join it with the next line or hide
/// something from the reader becomes a `_`.
fn remark(text: &str) -> String {
    let plain = |c: char| c.is_alphanumeric() || " .,:;-_+()#/&".contains(c);
    let shown = text.chars().map(|c| if plain(c) { c } else { '_' });
    shown.collect()
}

impl Settings {
    fn header(&self) -> String {
        let device = remark(&self.device);
        let name = quoted(&self.station.board);
        let port = self.station.port;
        let (broker, broker_note) = self.broker_lines();
        let (certificate, certificate_note) = self.certificate_lines();
        let (key, load_certificate, load_note) = self.load_lines();
        let (time_server, time_note) = self.time_lines();
        let (_, code) = EXAMPLE
            .split_once(CODE)
            .expect("the example has the line above its code");
        format!(
            r#"// Kartın ayarları. OTCenter bu dosyayı bir cihaz için hazırladı: {device}
// Settings of a board, made by OTCenter for one device: {device}
//
// Dosyayı {SETTINGS_FILE} adıyla programınızın (.ino) klasörüne koyun ve DOLDURUN yazan
// yerleri doldurun. OTCenter bu dosyaya hiçbir parola yazmaz.
// Put this file into the folder of your sketch (.ino) as {SETTINGS_FILE} and fill in the
// places marked FILL IN. OTCenter writes no password into this file.
//
// Doldurunca parolalar burada açık yazıyla durur: dosyayı herkese açık bir depoya (git)
// koymayın, kimseye göndermeyin. Derlenen program dosyası da onları içerir.
// Once filled in, the passwords stand here in the open: do not put this file into a public
// repository and do not send it to anybody. The compiled program holds them too.
#pragma once

#include <OtcNode.h>

// --- 1. Kartın adı / Name of the board ---
// OTCenter'daki "Kartın adı" ile aynı kalmalı.
// Has to stay the same as the name of the board in OTCenter.
#define OTC_NAME {name}

// --- 2. Wi-Fi ---
// DOLDURUN: ağın adını ve parolasını ağın yöneticisi verir. Kartların çoğu yalnız 2,4 GHz
// ağları görür.
// FILL IN: whoever runs the network knows its name and password. Most boards see only
// networks at 2.4 GHz.
#define OTC_WIFI_NAME ""
#define OTC_WIFI_PASSWORD ""

// --- 3. MQTT sunucusu / MQTT broker ---
{broker_note}
#define OTC_BROKER {broker}
#define OTC_BROKER_PORT {port}

// DOLDURUN: kartın kendi MQTT parolası, en çok 64 karakter. Hesabı MQTT sunucusunun
// yöneticisi açar; kullanıcı adı yukarıdaki OTC_NAME değeridir. OTCenter'ın kendi MQTT
// parolasını buraya yazmayın.
// FILL IN: the board's own MQTT password, up to 64 characters. Whoever runs the broker makes
// the account; its user name is OTC_NAME above. Do not use the MQTT password of OTCenter.
#define OTC_PASSWORD ""

{certificate_note}
#define OTC_BROKER_CERTIFICATE {certificate}

// --- 4. Ağdan program yükleme / Loading programs over the network ---
{load_note}
#define OTC_LOAD_KEY {key}
#define OTC_LOAD_CERTIFICATE {load_certificate}

// Kartın saati buradan gelir. Saat bilinmeden kart ağdan hiçbir program almaz.
// The board gets the time from here. Without it the board takes no program over the network.
{time_note}
#define OTC_TIME_SERVER {time_server}

// -----------------------------------------------------------------------------------------------
{CODE}{code}"#
        )
    }

    fn broker_lines(&self) -> (String, String) {
        let fill_in = |tr: &str, en: &str| {
            let note = format!(
                "// DOLDURUN: {tr}\n// Kartın ulaşabileceği IPv4 adresini yazın.\n\
                 // FILL IN: {en}\n// Enter the IPv4 address at which the board can reach it."
            );
            (quoted(""), note)
        };
        match &self.broker {
            Broker::At(host) => (
                quoted(host),
                "// OTCenter bu cihaza bu MQTT sunucusu üzerinden ulaşıyor.\n\
                 // OTCenter reaches this device through this broker."
                    .into(),
            ),
            Broker::Here(Some(own)) => (
                quoted(own),
                "// MQTT sunucusu OTCenter ile aynı bilgisayarda; bu, o bilgisayarın ağdaki adresi.\n\
                 // Adres değişmemeli, MQTT sunucusu da ağdan gelen bağlantıları kabul etmeli.\n\
                 // The broker runs on the computer of OTCenter; this is its address in the network.\n\
                 // The address must not change, and the broker has to accept connections from outside."
                    .into(),
            ),
            Broker::Here(None) => fill_in(
                "MQTT sunucusu OTCenter ile aynı bilgisayarda.",
                "the broker runs on the computer of OTCenter.",
            ),
            Broker::Unusable(host) => {
                let host = remark(host);
                fill_in(
                    &format!("OTCenter'daki adres kartta işe yaramaz: {host}"),
                    &format!("the address in OTCenter is of no use to a board: {host}"),
                )
            }
        }
    }

    fn certificate_lines(&self) -> (String, &'static str) {
        match &self.station.encryption {
            Encryption::Off => (
                "nullptr".into(),
                "// Bu cihazın MQTT bağlantısı şifresiz: ağdaki herkes yukarıdaki parolayı okuyabilir.\n\
                 // The MQTT connection of this device is not encrypted: anybody in the network can read\n\
                 // the password above.",
            ),
            Encryption::Pinned(sha256) => (
                quoted(sha256),
                "// MQTT sunucusunun sertifikası (SHA-256), bu cihaz için OTCenter'da onaylandığı gibi.\n\
                 // Sertifika yenilenmeden önce karta yeni değeri içeren programı yükleyin.\n\
                 // Certificate of the broker (SHA-256), as accepted in OTCenter for this device. Before\n\
                 // it is renewed, load a program with the new value into the board.",
            ),
            Encryption::Authority => (
                quoted(""),
                "// DOLDURUN: MQTT sunucusunun sertifikasının SHA-256 değeri, 64 hane, iki nokta olmadan.\n\
                 // Sunucunun yöneticisi sertifika dosyasından alır; boşken kart bağlanmaz.\n\
                 // FILL IN: SHA-256 of the broker's certificate, 64 digits without colons. Whoever runs\n\
                 // the broker gets it from the certificate file; the board does not connect without it.\n\
                 //   openssl x509 -in server.crt -outform der | openssl dgst -sha256",
            ),
        }
    }

    /// Only one of the two values would keep the board from starting at all.
    fn load_lines(&self) -> (String, String, &'static str) {
        match &self.trust.certificate {
            Some(certificate) => (
                quoted(&self.trust.key),
                quoted(certificate),
                "// OTCenter'ın açık anahtarı ve sertifikası (SHA-256). Kart yalnız bu OTCenter'dan program\n\
                 // alır. İkisi de gizli değildir.\n\
                 // The public key and the certificate (SHA-256) of OTCenter. The board takes programs\n\
                 // only from this OTCenter. Neither is a secret.",
            ),
            None => (
                quoted(""),
                quoted(""),
                "// OTCenter'ın ağ erişimi kapalı olduğu için ikisi de boş: kart çalışır ve izlenir, ama\n\
                 // ağdan program almaz. Ayarlar bölümünden ağ erişimini açıp dosyayı yeniden indirin.\n\
                 // Both are empty because the network access of OTCenter is off: the board works and is\n\
                 // monitored, but takes no program over the network. Switch it on in the settings and\n\
                 // download this file again.",
            ),
        }
    }

    fn time_lines(&self) -> (String, &'static str) {
        if self.time_server.is_empty() {
            (
                quoted(PUBLIC_CLOCK),
                "// Bu sunucu internettedir. Kart internete çıkamıyorsa fabrikadaki bir saat sunucusunun\n\
                 // (NTP) adresini yazın.\n\
                 // This server is on the internet. If the board cannot get there, enter the address of a\n\
                 // time server (NTP) in the plant.",
            )
        } else {
            (
                quoted(&self.time_server),
                "// Dosya indirilirken yazılan saat sunucusu (NTP).\n\
                 // The time server (NTP) that was entered for this download.",
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn usual() -> Settings {
        Settings {
            device: "Dolum kartı".into(),
            station: Station {
                board: "dolum-1".into(),
                broker: "192.0.2.5".into(),
                port: 8883,
                encryption: Encryption::Pinned("5c".repeat(32)),
            },
            broker: Broker::At("192.0.2.5".into()),
            trust: LoadTrust {
                key: format!("04{}", "a1".repeat(64)),
                certificate: Some("b2".repeat(32)),
            },
            time_server: String::new(),
        }
    }

    fn every_kind() -> Vec<String> {
        let mut all = vec![usual().header()];
        let mut with = |change: fn(&mut Settings)| {
            let mut s = usual();
            change(&mut s);
            all.push(s.header());
        };
        with(|s| s.station.encryption = Encryption::Off);
        with(|s| s.station.encryption = Encryption::Authority);
        with(|s| s.broker = Broker::Here(Some("192.0.2.9".into())));
        with(|s| s.broker = Broker::Here(None));
        with(|s| s.broker = Broker::Unusable("plc.local".into()));
        with(|s| s.trust.certificate = None);
        with(|s| s.time_server = "192.0.2.1".into());
        all
    }

    /// Name and value of every setting, in their order.
    fn defined(header: &str) -> Vec<(&str, &str)> {
        let lines = header.lines().filter_map(|l| l.strip_prefix("#define "));
        lines.map(|l| l.split_once(' ').unwrap()).collect()
    }

    fn value<'a>(header: &'a str, name: &str) -> &'a str {
        let found = defined(header).into_iter().find(|(n, _)| *n == name);
        found.unwrap().1
    }

    #[test]
    fn the_example_and_every_file_have_the_same_settings() {
        fn names(header: &str) -> Vec<&str> {
            defined(header).into_iter().map(|(name, _)| name).collect()
        }
        assert_eq!(names(EXAMPLE).len(), 10);
        let (_, code) = EXAMPLE.split_once(CODE).unwrap();
        for file in every_kind() {
            assert_eq!(names(&file), names(EXAMPLE));
            assert!(file.ends_with(code));
            let mut notes = file.lines().filter(|l| !l.starts_with('#'));
            assert!(notes.all(|l| l.chars().count() <= 100), "{file}");
        }
    }

    #[test]
    fn what_is_missing_is_empty_and_said_in_both_languages() {
        for file in every_kind() {
            let mut note = String::new();
            for line in file.split_once(CODE).unwrap().0.lines() {
                let Some(rest) = line.strip_prefix("#define ") else {
                    match line.is_empty() {
                        true => note.clear(),
                        false => note += line,
                    }
                    continue;
                };
                let (name, value) = rest.split_once(' ').unwrap();
                let is_asked = note.contains("// DOLDURUN:") && note.contains("// FILL IN:");
                let is_off = note.contains("ağ erişimi kapalı")
                    && note.contains("access of OTCenter is off");
                match name {
                    "OTC_BROKER_PORT" => {}
                    _ => assert_eq!(
                        value == "\"\"",
                        is_asked || is_off,
                        "{name} {value}\n{note}"
                    ),
                }
            }
            for secret in ["OTC_WIFI_NAME", "OTC_WIFI_PASSWORD", "OTC_PASSWORD"] {
                assert_eq!(value(&file, secret), "\"\"");
            }
        }
    }

    #[test]
    fn an_unencrypted_connection_is_never_written_by_accident() {
        let mut s = usual();
        s.station.encryption = Encryption::Authority;
        assert_eq!(value(&s.header(), "OTC_BROKER_CERTIFICATE"), "\"\"");
        s.station.encryption = Encryption::Off;
        assert_eq!(value(&s.header(), "OTC_BROKER_CERTIFICATE"), "nullptr");
    }

    /// The C++ tests of the library compile this file and compare every value.
    #[test]
    fn nothing_in_a_device_breaks_out_of_the_file() {
        let evil = "a\"b\\ ??/ ??' */ /* 7\n#error x\r\u{2028}\u{202e}\u{1}7ş\\";
        let mut s = usual();
        s.device = evil.into();
        s.station.board = evil.into();
        s.station.encryption = Encryption::Pinned(evil.into());
        s.broker = Broker::At(evil.into());
        s.trust.key = evil.into();
        s.trust.certificate = Some(evil.into());
        s.time_server = evil.into();
        let file = s.header();
        assert_eq!(defined(&file).len(), 10);
        let is_known = |l: &str| {
            let heads = ["//", "#define OTC_", "#pragma once", "#include <OtcNode.h>"];
            l.is_empty() || heads.iter().any(|h| l.starts_with(h))
        };
        let lines = file.split_once(CODE).unwrap().0;
        assert!(lines.lines().all(is_known), "{lines}");
        assert!(!lines.contains("??") && !lines.contains(['\r', '\u{2028}', '\u{202e}']));
        assert!(!lines.lines().any(|l| l.ends_with('\\')));
        s.broker = Broker::Unusable(evil.into());
        assert_eq!(
            s.header().matches('\n').count(),
            file.matches('\n').count() + 2
        );

        let place = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../boards/otcenter-node/extras/test/from_server/hostile.h"
        );
        if std::env::var_os("OTC_WRITE_SAMPLES").is_some() {
            std::fs::write(place, &file).unwrap();
        }
        // Set OTC_WRITE_SAMPLES to write it anew, then run the C++ tests.
        assert_eq!(std::fs::read_to_string(place).unwrap(), file);
    }

    #[test]
    fn only_a_plain_address_of_the_broker_is_copied() {
        for good in ["192.0.2.5", "mqtt.fabrika.lan", "SRV_1"] {
            assert_eq!(unusable(good), None);
        }
        for (bad, shown) in [
            ("plc.local", "plc.local"),
            ("fe80::1", "fe80::1"),
            ("ada:gizli@192.0.2.5", "192.0.2.5"),
            ("mqtt://ada:g@zli@192.0.2.5", "192.0.2.5"),
        ] {
            assert_eq!(unusable(bad), Some(shown));
        }
    }

    #[test]
    fn a_time_server_is_a_name_or_an_address() {
        for good in ["", " 10.0.1.1 ", "ntp.fabrika.lan", "SAAT-1"] {
            assert_eq!(clock(good).unwrap(), good.trim());
        }
        for bad in [
            "a b",
            "ntp:123",
            "x\"",
            "saat.local",
            "fe80::1",
            &"a".repeat(254),
        ] {
            assert_eq!(clock(bad).unwrap_err().code, "invalid_time_server", "{bad}");
        }
    }
}
