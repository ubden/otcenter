//! `otcenter-card service …`: sets the helper up, and is the helper.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    process::ExitCode,
    time::Duration,
};

use clap::Subcommand;
use otc_card::{Folders, Helper, PIPE, Updates};
use otc_service::{
    CARDS, Failed, Plan, SERVER, State, arguments, in_program_files, install, needs_administrator,
    option, pipe_list, remove, service_list, service_sid, state,
};

use crate::guard;

/// Long enough for a person who looks at the cards again.
const IDLE: Duration = Duration::from_secs(120);

#[derive(Subcommand)]
pub enum Command {
    /// Let OTCenter reach cards without administrator rights of its own
    Install {
        /// Data folder of OTCenter [default: the one of the installed service OTCenter,
        /// otherwise OTCenter in ProgramData]
        #[arg(long)]
        data: Option<PathBuf>,
        /// Backup folder of OTCenter; the service touches images nowhere else
        /// [default: as it was installed before, otherwise backups in the data folder]
        #[arg(long)]
        backups: Option<PathBuf>,
    },
    /// Remove the service
    Remove,
    /// Show whether the service is installed
    Status,
    /// For the setup: start the server again if the setup is ended in the middle of its work
    #[command(hide = true)]
    Guard {
        /// Number of the process of the setup. Without one the setup is gone already
        setup: Option<u32>,
        /// Wait here. Otherwise a copy of this program does that and this one ends
        #[arg(long)]
        stay: bool,
    },
    /// Started by Windows
    #[command(hide = true)]
    Run(Place),
}

#[derive(clap::Args, Clone)]
pub struct Place {
    #[arg(long)]
    data: PathBuf,
    #[arg(long)]
    backups: PathBuf,
}

impl Place {
    /// Where OTCenter keeps its things unless somebody has chosen another place.
    fn usual(data: Option<PathBuf>, backups: Option<PathBuf>) -> Self {
        let data = data.unwrap_or_else(|| {
            let all = std::env::var_os("ProgramData").unwrap_or_else(|| r"C:\ProgramData".into());
            PathBuf::from(all).join("OTCenter")
        });
        let backups = backups.unwrap_or_else(|| data.join("backups"));
        Self { data, backups }
    }

    /// What nobody says stays as it is: the data folder of the installed server, and the
    /// backup folder that this service has now.
    fn after(
        data: Option<PathBuf>,
        backups: Option<PathBuf>,
        server: &[OsString],
        cards: &[OsString],
    ) -> Self {
        let of = |given: &[OsString], name| option(given, name).map(PathBuf::from);
        let before = of(cards, "--data");
        let data = data
            .or_else(|| of(server, "--data"))
            .or_else(|| before.clone());
        let same = before.filter(|before| data.as_ref() == Some(before));
        let backups = backups.or_else(|| same.and_then(|_| of(cards, "--backups")));
        Self::usual(data, backups)
    }
}

pub fn carry_out(command: Command) -> ExitCode {
    let done = match command {
        Command::Install { data, backups } => {
            let given = |name| Ok::<_, Failed>(arguments(name)?.unwrap_or_default());
            given(SERVER).and_then(|server| {
                let place = Place::after(data, backups, &server, &given(CARDS)?);
                set_up(&place)
            })
        }
        Command::Remove => take_away(),
        Command::Status => show(),
        Command::Guard { setup, stay: false } => guard::post(setup),
        Command::Guard { setup, stay: true } => guard::stay(setup),
        Command::Run(place) => run(place),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(e.code)
        }
    }
}

fn plan(program: &Path, place: &Place) -> Plan {
    Plan {
        name: CARDS,
        description: "Does two things for OTCenter, which has no administrator rights itself: it \
                      copies memory cards and writes them back, and it installs signed updates \
                      of OTCenter.",
        program: program.into(),
        arguments: vec![
            "service".into(),
            "run".into(),
            "--data".into(),
            place.data.clone().into(),
            "--backups".into(),
            place.backups.clone().into(),
        ],
        account: None,
        automatic: false,
        // The next one who needs it starts it again.
        again_after: vec![],
        access: Some(service_list(&service_sid(SERVER))),
        // It opens disks and starts setups, which is what it is there for.
        privileges: None,
    }
}

/// This service may do everything on the computer, and so may whoever can change its program.
/// There is no way around this: without the service cards still work for an administrator.
fn safe(program: &Path) -> Result<PathBuf, Failed> {
    in_program_files(program).ok_or_else(|| {
        let at = program.display();
        Failed::new(
            Failed::OTHER,
            format!(
                "{at} \"Program Files\" altında değil. Bu hizmet bilgisayarda her şeyi yapabilir; programını değiştirebilen herkes de aynısını yapabilirdi. Programları yalnızca yöneticilerin değiştirebildiği C:\\Program Files\\OTCenter klasörüne koyup komutu oradan çalıştırın."
            ),
            format!(
                "{at} is not below \"Program Files\". This service may do everything on the computer, and so could whoever can change its program. Put the programs into C:\\Program Files\\OTCenter, where only administrators can change them, and run the command from there."
            ),
        )
    })
}

fn set_up(place: &Place) -> Result<(), Failed> {
    needs_administrator()?;
    for folder in [&place.data, &place.backups] {
        let is_link = folder
            .symlink_metadata()
            .is_ok_and(|about| about.file_type().is_symlink());
        if !folder.is_absolute() || is_link {
            let at = folder.display();
            return Err(Failed::new(
                Failed::OTHER,
                format!("Klasör tam yoluyla verilmeli ve başka bir yere bağlantı olmamalı: {at}"),
                format!("The folder needs its full path and must not be a link: {at}"),
            ));
        }
    }
    let program = safe(&std::env::current_exe()?)?;
    install(&plan(&program, place))?;
    let at = place.backups.display();
    println!("{CARDS} hizmeti kuruldu. Yedek klasörü: {at}");
    println!("The service {CARDS} is installed. Backup folder: {at}");
    Ok(())
}

fn take_away() -> Result<(), Failed> {
    match remove(CARDS)? {
        true => {
            println!("{CARDS} hizmeti kaldırıldı.");
            println!("The service {CARDS} was removed.");
        }
        false => {
            println!("{CARDS} hizmeti zaten kurulu değildi.");
            println!("The service {CARDS} was not installed.");
        }
    }
    Ok(())
}

fn show() -> Result<(), Failed> {
    match state(CARDS)? {
        None => Err(Failed::new(
            Failed::NOT_INSTALLED,
            format!("{CARDS} hizmeti kurulu değil."),
            format!("The service {CARDS} is not installed."),
        )),
        Some(State::Running { process }) => {
            println!("{CARDS} çalışıyor (işlem {process}).");
            println!("{CARDS} is running (process {process}).");
            Ok(())
        }
        // Nothing is wrong: it runs only while somebody works with cards.
        Some(_) => {
            println!("{CARDS} kurulu; kart gerekince kendiliğinden başlar.");
            println!("{CARDS} is installed; it starts when a card is needed.");
            Ok(())
        }
    }
}

fn run(place: Place) -> Result<(), Failed> {
    otc_service::run(CARDS, move |control| {
        let Ok(program) = std::env::current_exe() else {
            return Failed::OTHER;
        };
        if guard::is_needed(&program) {
            // The cards do not wait for it.
            std::thread::spawn(|| guard::post(None));
        }
        let helper = Helper {
            pipe: PIPE.into(),
            access: pipe_list(&service_sid(SERVER)),
            // The setup of an update is put beside the program, and so it has all rights, too.
            updates: in_program_files(&program).and_then(|at| Updates::beside(&at)),
            program,
            folders: Folders {
                data: place.data.clone(),
                backups: place.backups.clone(),
                trial_only: false,
            },
            idle: IDLE,
        };
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build();
        let Ok(runtime) = runtime else {
            return Failed::OTHER;
        };
        let served = runtime.block_on(helper.run(|| control.ready(), control.stopped()));
        runtime.shutdown_timeout(Duration::from_secs(1));
        match served {
            Ok(()) => 0,
            Err(_) => Failed::OTHER,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_that_others_could_change_never_becomes_the_service() {
        let own = std::env::current_exe().unwrap();
        let e = safe(&own).unwrap_err();
        assert!(e.text.contains("is not below \"Program Files\""), "{e}");
        assert_eq!(e.text.lines().count(), 2, "both languages");
        // Any file that is there on every Windows.
        let files = PathBuf::from(std::env::var_os("ProgramFiles").unwrap());
        assert!(safe(&files.join("Common Files")).unwrap().is_absolute());
        assert!(safe(&files.join(r"OTCenter\..\..\Windows")).is_err());
    }

    #[test]
    fn the_backups_lie_in_the_data_folder_unless_somebody_says_otherwise() {
        let place = Place::usual(Some("D:/OT".into()), None);
        assert_eq!(place.backups, Path::new("D:/OT/backups"));
        let place = Place::usual(None, Some("E:/Yedek".into()));
        assert!(place.data.ends_with("OTCenter") && place.data.is_absolute());
        assert_eq!(place.backups, Path::new("E:/Yedek"));
    }

    #[test]
    fn what_nobody_says_stays_as_it_was_installed() {
        let words = |line: &str| line.split(' ').map(Into::into).collect::<Vec<OsString>>();
        let server = words("--data D:/OT service run --listen 127.0.0.1:8470");
        let cards = words("service run --data D:/OT --backups E:/Yedek");
        let place = |data: Option<&str>, backups: Option<&str>, cards: &[OsString]| {
            let place = Place::after(
                data.map(Into::into),
                backups.map(Into::into),
                &server,
                cards,
            );
            (place.data, place.backups)
        };
        let is = |a: &str, b: &str| (PathBuf::from(a), PathBuf::from(b));
        assert_eq!(place(None, None, &cards), is("D:/OT", "E:/Yedek"));
        assert_eq!(place(None, Some("F:/Y"), &cards), is("D:/OT", "F:/Y"));
        assert_eq!(place(None, None, &[]), is("D:/OT", "D:/OT/backups"));
        // Another data folder has backups of its own.
        assert_eq!(
            place(Some("G:/X"), None, &cards),
            is("G:/X", "G:/X/backups")
        );
    }

    #[test]
    fn the_folders_are_fixed_when_it_is_installed() {
        let place = Place {
            data: r"C:\ProgramData\OTCenter".into(),
            backups: r"D:\Yedek 1".into(),
        };
        let plan = plan(
            Path::new(r"C:\Program Files\OTCenter\otcenter-card.exe"),
            &place,
        );
        assert_eq!(plan.name, "OTCenterCard");
        assert_eq!((plan.account.as_ref(), plan.automatic), (None, false));
        let words: Vec<_> = plan.arguments.iter().map(|a| a.to_str().unwrap()).collect();
        assert_eq!(
            words,
            [
                "service",
                "run",
                "--data",
                r"C:\ProgramData\OTCenter",
                "--backups",
                r"D:\Yedek 1"
            ]
        );
        assert!(plan.access.unwrap().contains(&service_sid("OTCenter")));
        let is_told = |word| plan.description.contains(word);
        assert!(is_told("memory cards") && is_told("updates of OTCenter"));
    }
}
