//! The codes of the PLCSystem library in words.

use otc_core::Severity::Warning;

use super::{
    schneider::Family,
    state::{Bit, Words},
};

pub const NO_APPLICATION: Words = (
    "Kontrolörde uygulama yok",
    "There is no application in the controller",
);
pub const HALT: Words = (
    "Uygulama hata nedeniyle durdu (HALT)",
    "An error has halted the application (HALT)",
);
/// Mode 2 of a controller that has not told which one it is.
pub const RUN_OR_STOP: Words = (
    "Cihaz modelini bildirmedi. Bu değer M241, M251 ve M262'de RUN, M221'de STOP demektir; bu yüzden kip gösterilmiyor",
    "The device did not tell its model. This value means RUN on M241, M251 and M262 but STOP on M221, so the mode is not shown",
);
pub const BREAKPOINT: Words = (
    "Program kesme noktasında bekliyor",
    "The program is waiting at a breakpoint",
);

pub const BOOT_MISSING: Words = (
    "Boot uygulaması yok: elektrik kesilirse program kaybolur",
    "There is no boot application: the program is lost when the power fails",
);
pub const BOOT_WRITING: Words = (
    "Boot uygulaması yazılıyor",
    "The boot application is being written",
);
pub const BOOT_DIFFERS: Words = (
    "Boot uygulaması çalışan programdan farklı",
    "The boot application differs from the program in memory",
);

pub const SYSTEM_FAULT: Words = (
    "Sistem hatası; hangi hata olduğu bu değerden kesin anlaşılmıyor",
    "System error; this value does not tell for certain which one",
);
pub const SHORTED_GROUPS: Words = (
    "Kısa devre olan çıkış grupları: 0 olan bitler",
    "Output groups with a short circuit: the bits that are 0",
);
pub const BATTERY: Words = ("Saat pili", "Clock battery");
pub const BATTERY_EMPTY: Words = (
    "Saat pili bitmiş, değiştirin",
    "The clock battery is empty, replace it",
);

/// Registers 60024 and 60025 from value 1 on.
pub const EMBEDDED_IO: [Words; 4] = [
    (
        "Yerleşik G/Ç henüz hazır değil",
        "The embedded I/O is not initialized",
    ),
    (
        "Yerleşik G/Ç ayarı hatalı",
        "Configuration error in the embedded I/O",
    ),
    (
        "Yerleşik çıkışlarda kısa devre",
        "Short circuit at an embedded output",
    ),
    (
        "Yerleşik G/Ç beslemesi hatalı",
        "Supply error of the embedded I/O",
    ),
];
pub const TM3_IO: [Words; 4] = [
    (
        "TM3 modülleri henüz hazır değil",
        "The TM3 modules are not initialized",
    ),
    (
        "TM3 modüllerinin ayarı hatalı",
        "Configuration error in the TM3 modules",
    ),
    (
        "TM3 modüllerinde kısa devre",
        "Short circuit at a TM3 module",
    ),
    ("TM3 beslemesi hatalı", "Supply error of the TM3 modules"),
];

pub const LAST_STOP: Words = ("Son durma nedeni", "Last stop");
/// Register 60014. Value 0 says that the cause is not known.
pub const STOP_CAUSES: [(u16, Words); 13] = [
    (0x01, ("donanım bekçisi (watchdog)", "hardware watchdog")),
    (0x02, ("sıfırlama", "reset")),
    (0x03, ("program hatası", "exception")),
    (0x04, ("kullanıcı komutu", "command of a user")),
    (0x05, ("programın kendi komutu", "command of the program")),
    (0x06, ("uygulama silindi", "the application was removed")),
    (0x07, ("hata ayıklama kipi", "debug mode")),
    (0x0A, ("ağdan gelen istek", "request from the network")),
    (0x0B, ("durdurma girişi", "a controller input")),
    (0x0C, ("RUN/STOP anahtarı", "the RUN/STOP switch")),
    (
        0x0D,
        (
            "kalıcı değişkenler uygulamaya uymuyor",
            "the retained variables do not fit the application",
        ),
    ),
    (
        0x0E,
        (
            "boot uygulaması bellektekinden farklı",
            "the boot application differs from the one in memory",
        ),
    ),
    (0x0F, ("elektrik kesintisi", "power failure")),
];

pub const LAST_ERROR: Words = ("Son uygulama hatası", "Last application error");
pub const OTHER_ERROR: Words = (
    "belgelerde yer almayan kod",
    "a code that no document lists",
);
/// Register 60015.
pub const APPLICATION_ERRORS: [(u16, Words); 14] = [
    (0x0010, ("görev bekçisi (watchdog)", "task watchdog")),
    (0x0011, ("sistem bekçisi (watchdog)", "system watchdog")),
    (0x0012, ("G/Ç ayarı yanlış", "wrong I/O configuration")),
    (0x0018, ("tanımsız işlev", "undefined function")),
    (0x0025, ("görev ayarı yanlış", "wrong task configuration")),
    (
        0x0026,
        (
            "uygulama bu kontrolör için değil",
            "the application is not for this controller",
        ),
    ),
    (0x0050, ("tanımsız komut", "undefined instruction")),
    (
        0x0051,
        ("yasak bellek alanına erişim", "access to reserved memory"),
    ),
    (
        0x0102,
        ("tamsayı sıfıra bölündü", "integer division by zero"),
    ),
    (0x0105, ("işlemci aşırı yüklendi", "processor overload")),
    (
        0x0152,
        ("gerçel sayı sıfıra bölündü", "real division by zero"),
    ),
    (
        0x4E20,
        (
            "hızlı girişlerde çok fazla olay",
            "too many events on expert I/O",
        ),
    ),
    (
        0x4E21,
        ("uygulama sürümü uyuşmuyor", "application version mismatch"),
    ),
    (0xFFFF, ("nedeni bilinmiyor", "undefined")),
];

const EXPERT_IO: Bit = (0, Warning, ("Hızlı G/Ç hatası", "Expert I/O error"));
const TM3: Bit = (1, Warning, ("TM3 hatası", "TM3 error"));
const ETHERNET_1: Bit = (2, Warning, ("Ethernet 1 hatası", "Ethernet 1 error"));
const ETHERNET_2: Bit = (3, Warning, ("Ethernet 2 hatası", "Ethernet 2 error"));
const CAN: Bit = (6, Warning, ("CAN hatası", "CAN error"));
const TM4: Bit = (9, Warning, ("TM4 hatası", "TM4 error"));
const SD_CARD: Bit = (10, Warning, ("SD kart hatası", "SD card error"));
const FIREWALL: Bit = (11, Warning, ("Güvenlik duvarı hatası", "Firewall error"));
const DHCP: Bit = (12, Warning, ("DHCP sunucusu hatası", "DHCP server error"));
const OPC_UA: Bit = (
    13,
    Warning,
    ("OPC UA sunucusu hatası", "OPC UA server error"),
);

const M241: [Bit; 14] = [
    EXPERT_IO,
    TM3,
    ETHERNET_1,
    ETHERNET_2,
    (4, Warning, ("Seri hat 1 hatası", "Serial line 1 error")),
    (5, Warning, ("Seri hat 2 hatası", "Serial line 2 error")),
    CAN,
    (7, Warning, ("Kartuş 1 hatası", "Cartridge 1 error")),
    (8, Warning, ("Kartuş 2 hatası", "Cartridge 2 error")),
    TM4,
    SD_CARD,
    FIREWALL,
    DHCP,
    OPC_UA,
];
const M251: [Bit; 9] = [
    TM3, ETHERNET_1, ETHERNET_2, CAN, TM4, SD_CARD, FIREWALL, DHCP, OPC_UA,
];
const M262: [Bit; 25] = [
    EXPERT_IO,
    (1, Warning, ("G/Ç yolu hatası", "I/O bus error")),
    ETHERNET_1,
    ETHERNET_2,
    (
        4,
        Warning,
        ("Seri hat 1'de aşırı akım", "Overcurrent at serial line 1"),
    ),
    (
        5,
        Warning,
        ("Seri hat 2'de aşırı akım", "Overcurrent at serial line 2"),
    ),
    CAN,
    (
        9,
        Warning,
        ("Haberleşme yolu hatası", "Communication bus error"),
    ),
    SD_CARD,
    FIREWALL,
    DHCP,
    OPC_UA,
    (
        14,
        Warning,
        ("Haberleşme yolu hatası", "Communication bus error"),
    ),
    (
        15,
        Warning,
        (
            "Haberleşme yolunun durumu kötü",
            "Communication bus health error",
        ),
    ),
    (
        16,
        Warning,
        (
            "Ethernet 2 halka (ring) hatası",
            "Ethernet 2 ring root error",
        ),
    ),
    (
        17,
        Warning,
        ("Enkoder besleme hatası", "Encoder supply error"),
    ),
    (
        18,
        Warning,
        ("Enkoder haberleşme hatası", "Encoder communication error"),
    ),
    (
        19,
        Warning,
        (
            "TMSES4 Ethernet 1 ayarı hatalı",
            "TMSES4 interface 1 configuration error",
        ),
    ),
    (
        20,
        Warning,
        (
            "TMSES4 Ethernet 2 ayarı hatalı",
            "TMSES4 interface 2 configuration error",
        ),
    ),
    (
        21,
        Warning,
        (
            "TMSES4 Ethernet 3 ayarı hatalı",
            "TMSES4 interface 3 configuration error",
        ),
    ),
    (
        22,
        Warning,
        ("Sunucu adresi hatası", "Server address error"),
    ),
    (23, Warning, ("NTP hatası", "NTP error")),
    (24, Warning, ("Syslog hatası", "Syslog error")),
    (
        25,
        Warning,
        ("Birincil NTP sunucusu hatası", "Primary NTP server error"),
    ),
    (
        26,
        Warning,
        ("İkincil NTP sunucusu hatası", "Secondary NTP server error"),
    ),
];

/// `i_lwSystemFault_1`, whose bits mean different things on the three families.
pub fn system_bits(family: Family) -> &'static [Bit] {
    match family {
        Family::M241 => &M241,
        Family::M251 => &M251,
        Family::M262 => &M262,
    }
}
