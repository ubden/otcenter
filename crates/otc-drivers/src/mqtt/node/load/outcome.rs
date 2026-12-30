//! How a load can end, in words that say what to do.
//!
//! Two types, because they mean different things to a machine: after [`Stopped`] the board
//! runs the program it ran before, after [`Failed`] it has been told to restart.

use otc_core::{DriverError, Text};

use super::super::{
    super::trouble::{Fault, Trouble},
    wire::Reply,
};

/// Why the board says no: `why` of the contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    Signature,
    Device,
    Chip,
    Version,
    Expired,
    Replayed,
    Size,
    Space,
    Hash,
    Download,
    Busy,
    Load,
    Storage,
    /// No reason, or one that this version of the contract does not know.
    Unknown,
}

impl Refusal {
    /// `None` when the board does not say no.
    pub(super) fn in_reply(reply: &Reply) -> Option<Self> {
        let no = matches!(reply.state.as_str(), "refused" | "failed");
        no.then(|| Self::of(reply.why.as_deref()))
    }

    /// The order that was refused for this reason will be refused every time. A busy board
    /// may follow it later, and of an unknown reason nobody can say.
    pub(super) fn is_final(self) -> bool {
        !matches!(self, Self::Busy | Self::Unknown)
    }

    fn of(why: Option<&str>) -> Self {
        match why {
            Some("signature") => Self::Signature,
            Some("device") => Self::Device,
            Some("chip") => Self::Chip,
            Some("version") => Self::Version,
            Some("expired") => Self::Expired,
            Some("replayed") => Self::Replayed,
            Some("size") => Self::Size,
            Some("space") => Self::Space,
            Some("hash") => Self::Hash,
            Some("download") => Self::Download,
            Some("busy") => Self::Busy,
            Some("load") => Self::Load,
            Some("storage") => Self::Storage,
            _ => Self::Unknown,
        }
    }

    fn text(self) -> (&'static str, &'static str) {
        match self {
            Self::Signature => (
                "Kart işin imzasını kabul etmedi. Kart başka bir OTCenter'ın anahtarını tanıyor olabilir; onu bu sunucunun anahtarıyla yeniden hazırlayın.",
                "The board did not accept the signature of the job. It may know the key of another OTCenter; prepare it again with the key of this server.",
            ),
            Self::Device => (
                "İş başka bir kart için hazırlanmış. Cihazın ayarlarındaki kart adını ve iki karta aynı adın verilip verilmediğini denetleyin.",
                "The job was made for another board. Check the name of the board in the settings of the device and whether two boards have the same name.",
            ),
            Self::Chip => (
                "Program başka bir yonga için derlenmiş. Bu kartın yongası için derlenmiş bir sürüm seçin.",
                "The program was built for another chip. Choose a version that was built for the chip of this board.",
            ),
            Self::Version => (
                "Program bu yonganın sürümüne uymuyor. Programı kartın yonga sürümü için yeniden derleyin.",
                "The program does not suit the revision of this chip. Build it again for the chip revision of the board.",
            ),
            Self::Expired => (
                "Karta göre işin süresi doldu. Kartın ve sunucunun saatini denetleyin, sonra yeniden yükleyin.",
                "For the board the time of the job is over. Check the clocks of the board and the server, then load again.",
            ),
            Self::Replayed => (
                "Kart bu iş numarasını daha önce gördü. Yüklemeyi yeniden başlatın; yinelenirse sunucu eski bir yedekten dönmüş olabilir.",
                "The board has seen this job number before. Start the load again; if it repeats, the server may have been restored from an old backup.",
            ),
            Self::Size => (
                "Dosyanın uzunluğu işte yazandan farklı. Yüklemeyi yeniden başlatın; yinelenirse geçmişteki dosyayı denetleyin.",
                "The length of the file differs from the job. Start the load again; if it repeats, check the file in the history.",
            ),
            Self::Space => (
                "Program kartın boş bölümüne sığmıyor. Programı küçültün veya bölümleri kabloyla yeniden düzenleyin.",
                "The program does not fit into the free partition of the board. Make it smaller or change the partitions by cable.",
            ),
            Self::Hash => (
                "Dosya karta bozuk ulaştı. Ağı denetleyin, sonra yeniden yükleyin.",
                "The file reached the board damaged. Check the network, then load again.",
            ),
            Self::Download => (
                "Kart dosyayı sunucudan alamadı. Kartın sunucuya ulaşabildiğini, güvenlik duvarını ve kartta kayıtlı sertifikayı denetleyin.",
                "The board could not fetch the file from the server. Check that it can reach the server, the firewall and the certificate stored in the board.",
            ),
            Self::Busy => (
                "Kart başka bir yüklemeyle meşgul, çalışan programı henüz onaylanmadı veya karta az önce geçersiz bir komut geldi. Birkaç dakika bekleyip yeniden deneyin.",
                "The board is busy with another load, its running program is not confirmed yet, or it has just got a command that was not valid. Wait a few minutes and try again.",
            ),
            Self::Load => (
                "Kartta bekleyen yükleme bu değil. Başka biri yükleme başlatmış veya kart yeniden başlamış olabilir; yüklemeye baştan başlayın.",
                "This is not the load that waits in the board. Somebody else may have started one, or the board has restarted; begin the load again.",
            ),
            Self::Storage => (
                "Kart kalıcı belleğini (flaş) okuyamıyor veya yazamıyor. Kartı yeniden başlatıp bir kez daha deneyin; yinelenirse kartı değiştirin.",
                "The board cannot read or write its permanent memory (flash). Restart it and try once more; if it repeats, replace the board.",
            ),
            Self::Unknown => (
                "Kart, OTCenter'ın tanımadığı bir nedenle reddetti. Karttaki OTCenter kitaplığının sürümünü denetleyin.",
                "The board refused for a reason OTCenter does not know. Check the version of the OTCenter library in the board.",
            ),
        }
    }
}

/// The load ended before the restart. The board goes on with the program it had.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stopped {
    /// Settings, missing rights or a permit that belongs to another load.
    Driver(DriverError),
    /// The broker cannot be used, or was lost during the download.
    Broker(Trouble),
    /// The job is for another chip than that of the board.
    OtherChip,
    /// The program already runs, so nobody could tell whether the load worked.
    SameProgram,
    /// The board cannot return to its old program and nobody has agreed to that.
    NoReturn,
    /// The time of the job is over.
    TooLate,
    Offline,
    /// The status of the board does not follow the contract or leaves something out.
    Unreadable,
    /// The running program is itself still waiting to be confirmed.
    OnTrial,
    /// A board with another MAC address or chip answers under this name.
    OtherBoard,
    /// Since the check another program was loaded.
    ProgramChanged,
    Refused(Refusal),
    NoAnswer,
    /// The download does not go on.
    Stalled,
    /// The board says `ready`, but nobody has fetched the file from the server.
    NotFetched,
}

/// The restart was ordered, but the new program was not confirmed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failed {
    /// Settings, missing rights or a permit that belongs to another load.
    Driver(DriverError),
    /// The broker did not come back in time: nobody knows what the board runs.
    Broker(Trouble),
    /// The board runs its old program: the new one did not hold or never began.
    OldProgram,
    /// The board has not accepted the order and seems to run its old program. Until the end of
    /// the job it may still start the new one, when the order reaches it late or is repeated.
    NotTaken { minutes: u64 },
    /// Neither the old nor the new one.
    OtherProgram,
    /// A board with another MAC address answers under this name.
    OtherBoard,
    /// The new program runs but has not confirmed itself.
    Unconfirmed,
    /// The new program refused to be confirmed.
    NotConfirmed(Refusal),
    /// Nothing was heard: nobody knows what the board runs.
    Silent,
}

impl From<Fault> for Stopped {
    fn from(f: Fault) -> Self {
        match f {
            Fault::Broker(t) => Self::Broker(t),
            Fault::Device(e) => Self::Driver(e),
        }
    }
}

impl From<Trouble> for Stopped {
    fn from(t: Trouble) -> Self {
        Self::Broker(t)
    }
}

impl From<DriverError> for Stopped {
    fn from(e: DriverError) -> Self {
        Self::Driver(e)
    }
}

fn driver(e: &DriverError) -> Text {
    match e {
        DriverError::Protected(_) => Text::new(
            "Bu MQTT hesabı kartın iletilerini okuyamıyor. Hesaba kartın status ve reply konularını okuma hakkı verin.",
            "This MQTT account may not read the messages of the board. Give it the right to read the topics status and reply of the board.",
        ),
        e => Text::new(
            format!("Yükleme işi geçerli değil: {e}."),
            format!("The load is not valid: {e}."),
        ),
    }
}

impl Stopped {
    /// What happened and what to do. Always ends with what the board runs.
    pub fn text(&self) -> Text {
        let (tr, en) = match self {
            Self::Driver(e) => return unchanged(driver(e)),
            Self::Broker(t) => return unchanged(t.text()),
            Self::Refused(why) => why.text(),
            Self::OtherChip => Refusal::Chip.text(),
            Self::SameProgram => (
                "Kart bu programı zaten çalıştırıyor. Başka bir sürüm seçin.",
                "The board already runs this program. Choose another version.",
            ),
            Self::NoReturn => (
                "Bu kart eski programına kendiliğinden dönemez. Yüklemek için bunu ayrıca onaylayın.",
                "This board cannot return to its old program by itself. Agree to that separately before you load.",
            ),
            Self::TooLate => (
                "İşin süresi doldu. Yüklemeye baştan başlayın.",
                "The time of the job is over. Begin the load again.",
            ),
            Self::Offline => (
                "Kart MQTT sunucusuna bağlı değil. Beslemesini ve ağını denetleyin.",
                "The board is not connected to the MQTT broker. Check its supply and its network.",
            ),
            Self::Unreadable => (
                "Kart yongasını, MAC adresini veya programını anlaşılır biçimde bildirmiyor. Karttaki OTCenter kitaplığının sürümünü denetleyin.",
                "The board does not tell its chip, MAC address or program in a way that can be read. Check the version of the OTCenter library in the board.",
            ),
            Self::OnTrial => (
                "Kartta çalışan program henüz onaylanmadı. Birkaç dakika bekleyin, sonra hangi programın çalıştığına bakın.",
                "The program that runs in the board is not confirmed yet. Wait a few minutes, then see which program runs.",
            ),
            Self::OtherBoard => (
                "Bu adla başka bir kart yanıt veriyor. Kartın değişip değişmediğine ve iki karta aynı adın verilip verilmediğine bakın.",
                "Another board answers under this name. See whether the board was replaced or two boards have the same name.",
            ),
            Self::ProgramChanged => (
                "Denetimden sonra karta başka bir program yüklenmiş. Yüklemeye baştan başlayın.",
                "Another program was loaded into the board after the check. Begin the load again.",
            ),
            Self::NoAnswer => (
                "Kart yükleme isteğine yanıt vermedi. Programının yüklemeyi desteklediğini ve MQTT hesabının kartın cmd/load konusuna yazabildiğini denetleyin.",
                "The board did not answer the request to load. Check that its program supports loading and that the MQTT account may write to the topic cmd/load of the board.",
            ),
            Self::Stalled => (
                "İndirme ilerlemiyor. Kartın Wi-Fi sinyalini ve ağını denetleyin, sonra yeniden yükleyin.",
                "The download does not go on. Check the Wi-Fi signal and the network of the board, then load again.",
            ),
            Self::NotFetched => (
                "Kart hazır olduğunu söylüyor ama dosyayı sunucudan almadı. Kartı yeniden başlatmayın; karttaki kitaplığı denetleyin.",
                "The board says that it is ready but has not fetched the file from the server. Do not restart it; check the library in the board.",
            ),
        };
        unchanged(Text::new(tr, en))
    }
}

fn unchanged(text: Text) -> Text {
    Text::new(
        format!("{} Kartta çalışan program değişmedi.", text.tr),
        format!("{} The program in the board has not changed.", text.en),
    )
}

impl Failed {
    /// What happened and what to do.
    pub fn text(&self) -> Text {
        let unknown = |text: Text| {
            Text::new(
                format!(
                    "{} Kartta hangi programın çalıştığı bilinmiyor; makineyi güvenli durumda tutun ve karta yerinde bakın.",
                    text.tr
                ),
                format!(
                    "{} Nobody knows which program the board runs; keep the machine in a safe state and look at the board on site.",
                    text.en
                ),
            )
        };
        let (tr, en) = match self {
            Self::Driver(e) => return unknown(driver(e)),
            Self::Broker(t) => return unknown(t.text()),
            Self::Silent => {
                return unknown(Text::new(
                    "Kart yeniden başlatma komutundan sonra zamanında haber vermedi.",
                    "The board was not heard in time after the order to restart.",
                ));
            }
            Self::OldProgram => (
                "Yükleme başarısız: kart eski programıyla çalışıyor. Yeni program tutunamadı veya hiç başlamadı; Wi-Fi ve MQTT ayarlarını ve programın kendisini denetleyin.",
                "The load has failed: the board runs its old program. The new one did not hold or never began; check its Wi-Fi and MQTT settings and the program itself.",
            ),
            Self::NotTaken { minutes } => {
                return Text::new(
                    format!(
                        "Kart yeniden başlatma komutunu kabul ettiğini bildirmedi; bilindiği kadarıyla eski programıyla çalışıyor. Yeni program kartta hazır duruyor ve en çok {minutes} dakika daha kendiliğinden başlayabilir. Bu süre bitene kadar makineyi güvenli durumda tutun veya kartın beslemesini kesip yeniden verin; böylece bekleyen program silinir."
                    ),
                    format!(
                        "The board has not said that it accepts the order to restart; as far as is known it runs its old program. The new program lies ready in the board and may still start by itself for up to {minutes} minutes. Keep the machine in a safe state until then, or switch the board off and on; that drops the waiting program."
                    ),
                );
            }
            Self::OtherProgram => (
                "Kart ne eski ne yeni programı çalıştırıyor. Makineyi güvenli durumda tutun; karta başka kimin program yüklediğini bulun.",
                "The board runs neither the old nor the new program. Keep the machine in a safe state and find out who else loads programs into it.",
            ),
            Self::OtherBoard => (
                "Yeniden başlatmadan sonra bu adla başka bir kart yanıt veriyor. Makineyi güvenli durumda tutun ve iki karta aynı adın verilip verilmediğine bakın.",
                "After the restart another board answers under this name. Keep the machine in a safe state and see whether two boards have the same name.",
            ),
            Self::Unconfirmed => (
                "Yeni program çalışıyor ama kendini onaylamadı; kart eski programa dönebilir. Makineyi güvenli durumda tutun ve birkaç dakika sonra hangi programın çalıştığına bakın.",
                "The new program runs but has not confirmed itself; the board may return to the old one. Keep the machine in a safe state and see in a few minutes which program runs.",
            ),
            Self::NotConfirmed(_) => (
                "Yeni program onayı reddetti; kart eski programa dönebilir. Makineyi güvenli durumda tutun ve karttaki OTCenter kitaplığının sürümünü denetleyin.",
                "The new program refused to be confirmed; the board may return to the old one. Keep the machine in a safe state and check the version of the OTCenter library in the board.",
            ),
        };
        Text::new(tr, en)
    }
}
