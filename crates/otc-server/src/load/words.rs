//! How a load ended: what the board runs now, a short code for it, and the sentence that says
//! what happened and what to do.

use otc_core::Text;
use otc_drivers::mqtt::load::{Failed, Refusal, Stopped};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// What a board runs after a load.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum LoadEnd {
    /// The new program, which has confirmed itself.
    Done,
    /// The old one: the board was never told to restart.
    Unchanged,
    /// The old one again: the new program did not hold.
    Returned,
    /// Nobody knows. The machine has to be looked at on site.
    Unknown,
}

pub struct Ended {
    pub end: LoadEnd,
    /// Not for a load that is done.
    pub why: Option<(&'static str, Text)>,
    /// Who stopped it.
    pub stopped_by: Option<String>,
}

impl Ended {
    pub fn done() -> Self {
        Self {
            end: LoadEnd::Done,
            why: None,
            stopped_by: None,
        }
    }

    fn because(end: LoadEnd, code: &'static str, text: Text) -> Self {
        Self {
            end,
            why: Some((code, text)),
            stopped_by: None,
        }
    }

    pub fn stopped(by: String) -> Self {
        let text = Text::new(
            "Yükleme durduruldu. Kartta çalışan program değişmedi.",
            "The load was stopped. The program in the board has not changed.",
        );
        Self {
            stopped_by: Some(by),
            ..Self::because(LoadEnd::Unchanged, "load_stopped", text)
        }
    }

    /// The database did not take the note that has to be there before a restart.
    pub fn not_noted() -> Self {
        let text = Text::new(
            "Sunucu yeniden başlatmayı kaydedemedi, bu yüzden karta komut göndermedi. Sunucunun diskini denetleyin. Kartta çalışan program değişmedi.",
            "The server could not record the restart and therefore did not order it. Check the disk of the server. The program in the board has not changed.",
        );
        Self::because(LoadEnd::Unchanged, "load_not_noted", text)
    }

    /// The server ended in the middle of a load.
    pub fn interrupted(restarted: bool) -> Self {
        if restarted {
            let text = Text::new(
                "Kart yeniden başlatılırken sunucu durdu. Kartta hangi programın çalıştığı bilinmiyor; makineyi güvenli durumda tutun ve karta yerinde bakın.",
                "The server stopped while the board was being restarted. Nobody knows which program the board runs; keep the machine in a safe state and look at the board on site.",
            );
            Self::because(LoadEnd::Unknown, "load_interrupted", text)
        } else {
            let text = Text::new(
                "Kart yeniden başlatılmadan önce sunucu durdu. Kartta çalışan program değişmedi; yüklemeye baştan başlayın.",
                "The server stopped before the board was restarted. The program in the board has not changed; begin the load again.",
            );
            Self::because(LoadEnd::Unchanged, "load_interrupted", text)
        }
    }
}

impl From<Stopped> for Ended {
    fn from(s: Stopped) -> Self {
        let code = match &s {
            Stopped::Driver(_) => "load_settings",
            Stopped::Broker(_) => "load_broker",
            Stopped::OtherChip => "load_chip",
            Stopped::SameProgram => "load_same_program",
            Stopped::NoReturn => "load_no_return",
            Stopped::TooLate => "load_too_late",
            Stopped::Offline => "load_offline",
            Stopped::Unreadable => "load_unreadable",
            Stopped::OnTrial => "load_on_trial",
            Stopped::OtherBoard => "load_other_board",
            Stopped::ProgramChanged => "load_program_changed",
            Stopped::Refused(why) => refused(*why),
            Stopped::NoAnswer => "load_no_answer",
            Stopped::Stalled => "load_stalled",
            Stopped::NotFetched => "load_not_fetched",
        };
        Self::because(LoadEnd::Unchanged, code, s.text())
    }
}

fn refused(why: Refusal) -> &'static str {
    match why {
        Refusal::Signature => "load_refused_signature",
        Refusal::Device => "load_refused_device",
        Refusal::Chip => "load_refused_chip",
        Refusal::Version => "load_refused_version",
        Refusal::Expired => "load_refused_expired",
        Refusal::Replayed => "load_refused_replayed",
        Refusal::Size => "load_refused_size",
        Refusal::Space => "load_refused_space",
        Refusal::Hash => "load_refused_hash",
        Refusal::Download => "load_refused_download",
        Refusal::Busy => "load_refused_busy",
        Refusal::Load => "load_refused_load",
        Refusal::Storage => "load_refused_storage",
        Refusal::Unknown => "load_refused",
    }
}

impl From<Failed> for Ended {
    fn from(f: Failed) -> Self {
        let (end, code) = match &f {
            Failed::OldProgram => (LoadEnd::Returned, "load_returned"),
            Failed::NotTaken { .. } => (LoadEnd::Unknown, "load_not_taken"),
            Failed::Driver(_) => (LoadEnd::Unknown, "load_settings"),
            Failed::Broker(_) => (LoadEnd::Unknown, "load_broker"),
            Failed::OtherProgram => (LoadEnd::Unknown, "load_other_program"),
            Failed::OtherBoard => (LoadEnd::Unknown, "load_other_board"),
            Failed::Unconfirmed => (LoadEnd::Unknown, "load_unconfirmed"),
            Failed::NotConfirmed(_) => (LoadEnd::Unknown, "load_not_confirmed"),
            Failed::Silent => (LoadEnd::Unknown, "load_silent"),
        };
        Self::because(end, code, f.text())
    }
}
