//! The register maps that are proven well enough to be used, as a table.

use otc_core::{Direction, Endpoint, Function, Identity};

use super::{
    dvp, fbs,
    permit::{Block, COILS, INPUTS},
    place::Terminals,
    schneider,
    state::Words,
    weintek,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Map {
    M2x1,
    M221,
    Dvp,
    Weintek,
    Fbs,
}

pub struct Profile {
    pub map: Map,
    /// Id of the driver.
    pub id: &'static str,
    pub name: &'static str,
    pub vendor: &'static str,
    /// Tried in this order when the user gives no port.
    pub ports: &'static [u16],
    pub unit: u8,
    pub unit_help: Words,
    /// Beginnings of the product codes in function 43/14, where the vendor gives them.
    pub products: &'static [&'static str],
    /// Every request besides function 43/14 and the terminals.
    pub blocks: &'static [Block],
    pub terminals: &'static [Terminals],
    /// Whether the terminals are counted in octal.
    pub octal: bool,
    /// Why there are no terminals to read.
    pub not_read: Option<&'static str>,
    pub functions: &'static [(Function, Words)],
}

impl Profile {
    pub fn ports_for(&self, ep: &Endpoint) -> Vec<u16> {
        ep.port.map_or_else(|| self.ports.to_vec(), |p| vec![p])
    }

    /// The name a device gives itself when that shows that it is another one.
    pub fn stranger(&self, id: &Identity) -> Option<String> {
        let fits =
            |told: &Option<String>, known: &dyn Fn(&str) -> bool| told.as_deref().is_none_or(known);
        let product = |code: &str| self.products.iter().any(|p| code.starts_with(p));
        let brand = |name: &str| {
            let first = self.vendor.split(' ').next().unwrap_or_default();
            name.to_lowercase().contains(&first.to_lowercase())
        };
        if fits(&id.vendor, &brand) && (self.products.is_empty() || fits(&id.order_code, &product))
        {
            return None;
        }
        let names = [&id.vendor, &id.order_code].into_iter().flatten();
        Some(names.map(String::as_str).collect::<Vec<_>>().join(" "))
    }
}

const SCHNEIDER_UNIT: Words = (
    "255 kontrolörün kendisidir. Başka numaralar programda tanımlı ayrı alanları açabilir.",
    "255 is the controller itself. Other numbers may open separate areas defined in the program.",
);
const STATION: Words = (
    "Cihazdaki istasyon numarası, fabrika ayarı 1",
    "Station number set in the device, factory setting 1",
);

pub static M2X1: Profile = Profile {
    map: Map::M2x1,
    id: "schneider-m2x1",
    name: "Schneider M241, M251, M262 (Modbus TCP)",
    vendor: "Schneider Electric",
    ports: &[502],
    unit: 255,
    unit_help: SCHNEIDER_UNIT,
    products: &["TM241", "TM251", "TM262"],
    blocks: &schneider::M2X1_BLOCKS,
    terminals: &[],
    octal: false,
    not_read: Some("no manual gives the Modbus addresses of %I and %Q on M241, M251 and M262"),
    functions: &[
        (
            Function::Identify,
            (
                "Seri numarası ve cihaz adı yalnızca bayt sırası sürüm bilgisiyle doğrulanabiliyorsa gösterilir.",
                "Serial number and device name are only shown if the version proves the order of the bytes.",
            ),
        ),
        (
            Function::Health,
            (
                "Cihazın güvenlik ayarlarında Modbus sunucusu açık olmalıdır. Cihaz en çok 8 bağlantı kabul eder; doluysa yeni bağlantı bir SCADA bağlantısını düşürebilir.",
                "The Modbus server must be enabled in the security settings of the device. It accepts 8 connections; when all are taken, a new one may end that of a SCADA system.",
            ),
        ),
        (
            Function::Fingerprint,
            (
                "Uygulama imzası izlenir. Aynı programın yeniden derlenmesi de imzayı değiştirebilir.",
                "Watches the application signature. Compiling the same program again may change it too.",
            ),
        ),
    ],
};

pub static M221: Profile = Profile {
    map: Map::M221,
    id: "schneider-m221",
    name: "Schneider M221 (Modbus TCP)",
    vendor: "Schneider Electric",
    ports: &[502],
    unit: 255,
    unit_help: SCHNEIDER_UNIT,
    products: &["TM221"],
    blocks: &schneider::M221_BLOCKS,
    terminals: &[],
    octal: false,
    not_read: Some("an M221 only offers %M and %MW over Modbus, not its inputs and outputs"),
    functions: &[
        (
            Function::Identify,
            (
                "Cihaz 43/14 fonksiyonunu yanıtlarsa. Kılavuz bu fonksiyonu yalnızca seri hat için sayar.",
                "If the device answers function 43/14, which the manual lists for the serial line only.",
            ),
        ),
        (
            Function::Health,
            (
                "Projede Modbus sunucusu açılmalıdır, fabrika ayarında kapalıdır. Hatanın ayrıntısı okunamaz. Cihaz en çok 8 bağlantı kabul eder; dokuzuncusu en eskisini kapatır.",
                "The Modbus server must be enabled in the project; it is off by default. Details of an error cannot be read. The device accepts 8 connections; a ninth ends the oldest.",
            ),
        ),
        (
            Function::Fingerprint,
            (
                "Üreticinin sağlama değeri izlenir; program ya da ayar değişince değişir.",
                "Watches the checksum of the vendor, which changes with the program or its settings.",
            ),
        ),
    ],
};

pub static DVP: Profile = Profile {
    map: Map::Dvp,
    id: "delta-dvp",
    name: "Delta DVP (Modbus TCP)",
    vendor: "Delta Electronics",
    ports: &[502],
    unit: 1,
    unit_help: STATION,
    products: &[],
    blocks: &dvp::BLOCKS,
    terminals: &[
        Terminals {
            letter: "X",
            direction: Direction::Input,
            function: INPUTS,
            base: 0x0400,
            count: 256,
        },
        Terminals {
            letter: "Y",
            direction: Direction::Output,
            function: COILS,
            base: 0x0500,
            count: 256,
        },
    ],
    octal: true,
    not_read: None,
    functions: &[
        (
            Function::Identify,
            (
                "Cihaz modelini ve seri numarasını bildirmez. EH3 ve SV2 desteklenmez.",
                "The device does not tell its model or serial number. EH3 and SV2 are not supported.",
            ),
        ),
        (
            Function::Health,
            (
                "Ethernet'i olmayan modellerde EN01 modülü ya da RS-485 ağ geçidi gerekir.",
                "Models without Ethernet need an EN01 module or an RS-485 gateway.",
            ),
        ),
        (
            Function::Fingerprint,
            (
                "Program belleğinin toplamı izlenir; yalnızca komutların yeri değişmişse fark edilmeyebilir.",
                "Watches the sum of the program memory; it may miss instructions that only changed places.",
            ),
        ),
        (
            Function::Io,
            (
                "Girişler X, çıkışlar Y'dir; sayım sekizliktir (X7'den sonra X10).",
                "Inputs are X, outputs are Y, counted in octal (X10 follows X7).",
            ),
        ),
    ],
};

pub static WEINTEK: Profile = Profile {
    map: Map::Weintek,
    id: "weintek",
    name: "Weintek HMI (Modbus TCP)",
    vendor: "Weintek",
    ports: &[8000, 502],
    unit: 1,
    unit_help: (
        "Projedeki MODBUS Server istasyon numarası, 1-31",
        "Station number of the MODBUS Server in the project, 1 to 31",
    ),
    products: &[],
    blocks: &weintek::BLOCKS,
    terminals: &[],
    octal: false,
    not_read: Some("a panel has no inputs and outputs of its own"),
    functions: &[
        (
            Function::Identify,
            (
                "Projede Ethernet arayüzlü bir MODBUS Server olmalı, TCP/IP Gateway kapalı olmalıdır.",
                "The project needs a MODBUS Server on Ethernet, with the TCP/IP gateway turned off.",
            ),
        ),
        (
            Function::Health,
            (
                "İşlemci yükü ve boş bellek okunur. Port yazılmazsa önce 8000, bağlantı kurulamazsa 502 denenir.",
                "Reads processor load and free memory. Without a port, 8000 is tried, and 502 if that gives no connection.",
            ),
        ),
        (
            Function::Fingerprint,
            (
                "Proje boyutu ile derleme günü izlenir; aynı gün aynı boyutta derlenen proje fark edilmez.",
                "Watches size and compile date of the project; the same size on the same day goes unnoticed.",
            ),
        ),
    ],
};

pub static FBS: Profile = Profile {
    map: Map::Fbs,
    id: "fatek-fbs",
    name: "FATEK FBs (Modbus TCP)",
    vendor: "FATEK",
    ports: &[502],
    unit: 1,
    unit_help: STATION,
    products: &[],
    blocks: &fbs::BLOCKS,
    terminals: &[
        Terminals {
            letter: "Y",
            direction: Direction::Output,
            function: COILS,
            base: 0,
            count: 256,
        },
        Terminals {
            letter: "X",
            direction: Direction::Input,
            function: COILS,
            base: 1000,
            count: 256,
        },
    ],
    octal: false,
    not_read: None,
    functions: &[
        (
            Function::Identify,
            (
                "Ethernet kartının protokolü Modbus/TCP olmalıdır. Kart FATEK protokolündeyse öbür FATEK sürücüsünü seçin.",
                "The Ethernet board must be set to Modbus/TCP. If it uses the FATEK protocol, choose the other FATEK driver.",
            ),
        ),
        (
            Function::Health,
            (
                "Kullanıcı Modbus adres haritasını değiştirmişse yalnızca erişilebilirlik gösterilir.",
                "If the user has changed the Modbus address map, only reachability is shown.",
            ),
        ),
        (
            Function::Io,
            (
                "Girişler X, çıkışlar Y'dir; sayım onluktur (X9'dan sonra X10).",
                "Inputs are X, outputs are Y, counted in decimal (X10 follows X9).",
            ),
        ),
    ],
};

pub static ALL: [&Profile; 5] = [&M2X1, &M221, &DVP, &WEINTEK, &FBS];

#[cfg(test)]
mod tests {
    use super::*;

    fn named(vendor: &str, code: &str) -> Identity {
        let text = |t: &str| (!t.is_empty()).then(|| t.to_string());
        Identity {
            vendor: text(vendor),
            order_code: text(code),
            ..Identity::default()
        }
    }

    #[test]
    fn a_device_that_names_itself_must_fit_the_profile() {
        let m241 = named("Schneider Electric", "TM241CE24T");
        assert_eq!(M2X1.stranger(&m241), None);
        for profile in [&M221, &DVP, &WEINTEK, &FBS] {
            let name = profile.stranger(&m241);
            assert_eq!(name.as_deref(), Some("Schneider Electric TM241CE24T"));
        }
        let pac = named("Schneider Electric", "BMEP584020");
        assert!(M2X1.stranger(&pac).is_some() && M221.stranger(&pac).is_some());
        assert_eq!(DVP.stranger(&named("DELTA", "")), None);
        assert!(ALL.iter().all(|p| p.stranger(&named("", "")).is_none()));
    }

    #[test]
    fn the_usual_ports_are_only_tried_when_none_is_given() {
        let ep = Endpoint::new("h");
        assert_eq!(WEINTEK.ports_for(&ep), [8000, 502]);
        assert_eq!(M221.ports_for(&ep), [502]);
        assert_eq!(WEINTEK.ports_for(&ep.with_port(503)), [503]);
    }
}
