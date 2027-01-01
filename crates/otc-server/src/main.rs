#[cfg(windows)]
use std::ffi::OsString;
use std::{
    io::IsTerminal,
    net::SocketAddr,
    path::{Path, PathBuf},
    process::ExitCode,
    sync::Mutex,
    time::Duration,
};

use clap::{Parser, Subcommand};
use otc_server::{
    App, Config, DataLock, LoadPace, RestoreInput, RestoreLook, RestorePhase, look, restore, serve,
};
use otc_service::Failed;
use otc_store as store;
use tracing_subscriber::EnvFilter;

/// Central management for PLCs, HMI panels and other OT devices.
#[derive(Parser)]
#[command(name = "otcenter", version)]
struct Cli {
    /// Folder for the database, keys and backups.
    #[arg(long, env = "OTCENTER_DATA", global = true)]
    data: Option<PathBuf>,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Start the server (default).
    Run {
        #[arg(long, env = "OTCENTER_LISTEN", default_value = LISTEN)]
        listen: SocketAddr,
    },
    /// The server as a Windows service, which starts with the computer.
    #[cfg(windows)]
    #[command(subcommand)]
    Service(ServiceCommand),
    /// Set a new password for a user who is locked out. Reads it from standard input.
    ResetPassword { username: String },
    /// Rebuild the key on a new computer. Reads the recovery code from standard input.
    Recover,
    /// Bring an installation back from a second copy into an empty data folder. Reads the
    /// recovery code from standard input, and before it the password when there is a --user.
    Restore {
        /// Folder of the second copy, or the one of a single installation in it.
        #[arg(long)]
        from: String,
        /// Account on the other computer, when the folder needs one.
        #[arg(long, default_value = "")]
        user: String,
        /// Needed when the folder holds copies of several installations.
        #[arg(long)]
        installation: Option<String>,
        /// Day of the database, such as 2026-12-29. The one written last when left out.
        #[arg(long)]
        day: Option<String>,
        /// Backup folder on this computer.
        #[arg(long, default_value = "")]
        storage: String,
    },
}

const LISTEN: &str = "127.0.0.1:8470";

#[cfg(windows)]
#[derive(Subcommand)]
enum ServiceCommand {
    /// Install the service, or bring it up to date, and start it. The data folder is left to
    /// the service and the administrators only. An installed service keeps its data folder and
    /// address unless others are given.
    Install {
        /// [default: as it was installed before, otherwise 127.0.0.1:8470]
        #[arg(long)]
        listen: Option<SocketAddr>,
        /// A backup folder outside the data folder that the service has to reach.
        #[arg(long)]
        backups: Option<PathBuf>,
    },
    /// Stop and remove the service. The data stays.
    Remove,
    /// Show whether the service is installed and running.
    Status,
    /// Show the backup folder that is chosen in the settings, and nothing else. The setup gives
    /// it to the helper for memory cards.
    Backups,
    /// For the setup, before an update: copy the programs that work.
    #[command(hide = true)]
    Keep,
    /// For the setup, while programs are replaced: let Windows start the copies.
    #[command(hide = true)]
    Hold {
        /// Clear the place of this program, although it may still be open.
        #[arg(long)]
        aside: Vec<String>,
    },
    /// For the setup, after an update that has failed: bring the copies back.
    #[command(hide = true)]
    PutBack,
    /// For the guard of an update, when the setup is gone and the new server does not come up.
    /// Setups of later versions still call this program with all four of these.
    #[command(hide = true)]
    Recover,
    /// Started by Windows.
    #[command(hide = true)]
    Run {
        #[arg(long, default_value = LISTEN)]
        listen: SocketAddr,
    },
}

#[cfg(windows)]
impl ServiceCommand {
    /// Whether this looks after the service that is installed, and never after another folder.
    fn is_about_installed(&self) -> bool {
        matches!(
            self,
            Self::Keep | Self::Hold { .. } | Self::PutBack | Self::Recover
        )
    }
}

fn default_data_dir() -> PathBuf {
    if cfg!(windows) {
        PathBuf::from(std::env::var_os("ProgramData").unwrap_or_else(|| "C:\\ProgramData".into()))
            .join("OTCenter")
    } else if cfg!(target_os = "macos") {
        "/Library/Application Support/OTCenter".into()
    } else {
        "/var/lib/otcenter".into()
    }
}

/// Ends with Ctrl+C, and with the signal that Linux and a Mac send to a service.
async fn asked_to_stop() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        if let Ok(mut end) = signal(SignalKind::terminate()) {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {}
                _ = end.recv() => {}
            }
            return;
        }
    }
    let _ = tokio::signal::ctrl_c().await;
}

fn read_line(prompt: &str) -> std::io::Result<String> {
    eprint!("{prompt}: ");
    let mut line = String::new();
    std::io::stdin().read_line(&mut line)?;
    Ok(line.trim_end_matches(['\r', '\n']).to_string())
}

/// The backup folder that the installed service may have no rights on. Only a service that works
/// with this data needs it.
#[cfg(windows)]
fn closed_to_service(dir: &Path, storage: &str, installed: Option<OsString>) -> Option<PathBuf> {
    let lower = |path: &Path| PathBuf::from(path.to_string_lossy().to_lowercase());
    installed.filter(|at| lower(at.as_ref()) == lower(dir))?;
    let at = std::path::absolute(dir.join(storage)).ok()?;
    let is_apart = !lower(&at).starts_with(lower(dir));
    (is_apart && !otc_service::is_network(&at)).then_some(at)
}

/// The account of the service has no rights on a backup folder of its own place yet.
#[cfg(windows)]
async fn let_services_in(app: &App) -> Result<(), Box<dyn std::error::Error>> {
    let installed = otc_server::installed_option("--data").map_err(|e| e.to_string())?;
    let storage = app
        .db
        .run(|c| store::setting::<String>(c, "storage"))
        .await?;
    let closed = storage.and_then(|at| closed_to_service(&app.dir, &at, installed));
    let Some(at) = closed else {
        return Ok(());
    };
    let at = at.display();
    println!("Önce hizmetlere yedek klasörünü açın (yönetici komut isteminde):");
    println!("First give the services access to the backup folder (as administrator):");
    println!("  otcenter service install --backups \"{at}\"");
    println!("  otcenter-card service install --backups \"{at}\"");
    Ok(())
}

/// Shows what is there, asks for the code, and waits until everything is back.
async fn bring_back(
    dir: PathBuf,
    at: RestoreLook,
    installation: Option<String>,
    day: Option<String>,
    storage: String,
) -> Result<(), Box<dyn std::error::Error>> {
    let failed = |code: &str, detail: &str| format!("{code} {detail}").trim().to_string();
    let list = look(at.clone())
        .await
        .map_err(|e| failed(&e.code, &e.detail))?;
    for f in &list {
        println!(
            "{}  {} ({}), {} devices, {} versions, {} MB, last day {}",
            f.installation,
            f.plant,
            f.computer,
            f.devices,
            f.versions,
            f.size.div_ceil(1 << 20),
            f.day
        );
        println!("    {}", PathBuf::from(&at.path).join(&f.folder).display());
    }
    let chosen = match (installation, &list[..]) {
        // The newest one. An older copy of the same installation has its own folder for --from.
        (Some(id), _) => (list.iter().find(|f| f.installation == id))
            .ok_or("there is no copy of this installation in this folder")?,
        (None, [one]) => one,
        (None, []) => return Err("there is no second copy in this folder".into()),
        (None, _) => return Err("choose one of them with --installation".into()),
    };
    let app = App::open(Config {
        dir,
        loads: LoadPace::default(),
    })
    .await?;
    let input = RestoreInput {
        path: at.path,
        username: at.username,
        password: at.password,
        installation: chosen.installation.clone(),
        folder: Some(chosen.folder.clone()),
        day,
        storage,
        recovery_code: read_line("Recovery code")?,
    };
    let begun = restore(&app, input, false).await;
    begun.map_err(|e| failed(&e.code, &e.detail))?;
    let mut shown = String::new();
    loop {
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        let s = app.copies.restores.state();
        let line = format!("{} {}/{} MB", s.step, s.done, s.total);
        if s.phase == RestorePhase::Running && line != shown {
            eprintln!("{line}");
            shown = line;
        }
        match s.phase {
            RestorePhase::Idle | RestorePhase::Running => {}
            RestorePhase::Failed => {
                return Err(failed(s.code.as_deref().unwrap_or_default(), &s.detail).into());
            }
            RestorePhase::Done => {
                println!("{} files are back.", s.files);
                if s.not_compared > 0 {
                    println!(
                        "For {} of them nobody knows whether they are as they were.",
                        s.not_compared
                    );
                }
                if s.missing + s.missing_images + s.missing_screens > 0 {
                    println!(
                        "Not in the copy or damaged there: {} programs, {} card images, {} screen recordings.",
                        s.missing, s.missing_images, s.missing_screens
                    );
                    s.missing_files.iter().for_each(|f| println!("  {f}"));
                }
                println!("OTCenter'ı başlatın ve eskisi gibi giriş yapın.");
                println!("Start OTCenter and log in as before.");
                // From now on the data is that of this version.
                #[cfg(windows)]
                otc_server::note_last(&app.dir, Ok(()))?;
                #[cfg(windows)]
                let_services_in(&app).await?;
                return Ok(());
            }
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match carry_out(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(e.code)
        }
    }
}

fn carry_out(cli: Cli) -> Result<(), Failed> {
    // Paths shown to the user and stored in settings must not depend on the working directory.
    let given = cli.data.map(std::path::absolute).transpose()?;
    #[cfg(windows)]
    let given = match &cli.command {
        // A variable of the computer may name another folder.
        Some(Command::Service(command)) if command.is_about_installed() => {
            otc_server::installed_option("--data")?
                .map(PathBuf::from)
                .or(given)
        }
        // Another server beside the service has a folder of its own.
        None | Some(Command::Run { .. }) => given,
        // What was chosen at the installation stays until somebody says otherwise.
        Some(_) if given.is_none() => otc_server::installed_option("--data")?.map(PathBuf::from),
        Some(_) => given,
    };
    let dir = given.unwrap_or_else(default_data_dir);
    let command = cli.command.unwrap_or(Command::Run {
        listen: ([127, 0, 0, 1], 8470).into(),
    });
    #[cfg(windows)]
    let command = match command {
        Command::Service(command) => return service(command, dir),
        command => command,
    };
    let filter = EnvFilter::try_from_env("OTCENTER_LOG").unwrap_or_else(|_| EnvFilter::new("info"));
    let lines = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false);
    // Where nobody shortens the output of a service, it gets a file for each day.
    match std::env::var_os("OTCENTER_LOGS") {
        Some(folder) => {
            let files = Mutex::new(otc_server::DailyLog::new(folder.into()));
            lines.with_ansi(false).with_writer(files).init();
        }
        None => lines.with_ansi(std::io::stdout().is_terminal()).init(),
    }
    let runtime = tokio::runtime::Runtime::new()?;
    let done = runtime.block_on(work(command, dir));
    // Some work cannot be interrupted, and nobody waits for it at the end. Until then nobody
    // else gets the data folder.
    runtime.shutdown_timeout(Duration::from_secs(3));
    done.map(drop)
}

#[cfg(windows)]
fn service(command: ServiceCommand, dir: PathBuf) -> Result<(), Failed> {
    match command {
        ServiceCommand::Install { listen, backups } => {
            let before = || {
                let before = otc_server::installed_option("--listen")?;
                let before = before.and_then(|a| a.to_str()?.parse().ok());
                Ok::<SocketAddr, Failed>(before.unwrap_or(LISTEN.parse()?))
            };
            let listen = listen.map_or_else(before, Ok)?;
            otc_server::install_service(&dir, listen, backups)
        }
        ServiceCommand::Remove => otc_server::remove_service(&dir),
        ServiceCommand::Status => otc_server::service_status(),
        ServiceCommand::Backups => {
            println!("{}", backup_folder(&dir)?.display());
            Ok(())
        }
        ServiceCommand::Keep => otc_server::keep_programs(&dir),
        ServiceCommand::Hold { aside } => otc_server::hold_programs(&dir, &aside),
        ServiceCommand::PutBack => otc_server::put_back_programs(&dir),
        ServiceCommand::Recover => otc_server::recover(&dir),
        ServiceCommand::Run { listen } => otc_server::run_service(dir, listen),
    }
}

/// Only reads, because the server works with the database meanwhile.
#[cfg(windows)]
fn backup_folder(dir: &Path) -> Result<PathBuf, Failed> {
    let db = dir.join("otcenter.db");
    // Without rights on the folder this has to fail: the usual folder could be wrong.
    let chosen = match db.try_exists()? {
        true => store::Db::open_copy(&db)?.run_blocking(|c| store::setting(c, "storage"))?,
        false => None,
    };
    Ok(chosen.unwrap_or_else(|| dir.join("backups")))
}

/// What the administrator writes there, the account of the service could not read.
#[cfg(unix)]
fn as_its_owner(dir: &Path) -> Result<(), Failed> {
    use std::os::unix::fs::MetadataExt;
    let owner = std::fs::metadata(dir).map_or(0, |m| m.uid());
    if owner == 0 || !rustix::process::geteuid().is_root() {
        return Ok(());
    }
    // Any other folder belongs to a person, and an account for the service need not exist.
    let account = match dir == default_data_dir() {
        true if cfg!(target_os = "macos") => "_otcenter".to_owned(),
        true => "otcenter".to_owned(),
        false => format!("'#{owner}'"),
    };
    Err(Failed::new(
        Failed::OTHER,
        format!("Bu komutu verilerin sahibi olan hesapla çalıştırın: sudo -u {account} otcenter …"),
        format!(
            "Run this command with the account that owns the data: sudo -u {account} otcenter …"
        ),
    ))
}

async fn work(command: Command, dir: PathBuf) -> Result<Option<DataLock>, Failed> {
    #[cfg(unix)]
    as_its_owner(&dir)?;
    Ok(match command {
        Command::Run { listen } => Some(serve(dir, listen, |_| {}, asked_to_stop()).await?),
        #[cfg(windows)]
        Command::Service(_) => unreachable!("carried out before"),
        // Safe beside a running server: it asks the database for the password every time.
        Command::ResetPassword { username } => {
            let db = store::Db::open_as_it_is(&dir.join("otcenter.db"));
            let db = db.map_err(|e| otc_server::unopened(&dir, e))?;
            let password = read_line("New password")?;
            db.run_blocking(|c| {
                let user = store::users(c)?
                    .into_iter()
                    .find(|u| u.username.eq_ignore_ascii_case(&username))
                    .ok_or(store::StoreError::NotFound("user"))?;
                store::set_password(c, &user.id, &password)?;
                store::audit(
                    c,
                    "console",
                    "user.password",
                    &user.username,
                    serde_json::json!({}),
                )
            })?;
            println!("Password changed.");
            None
        }
        Command::Recover => {
            // A running server would go on with the key it has read.
            let alone = DataLock::take(&dir)?;
            store::Vault::recover(&dir, &read_line("Recovery code")?)?;
            println!("Key restored. Start OTCenter normally.");
            Some(alone)
        }
        Command::Restore {
            from,
            user,
            installation,
            day,
            storage,
        } => {
            // A running server would go on with the data that is replaced.
            let alone = DataLock::take(&dir)?;
            // Another version may be at home there, so this comes before the schema is raised.
            let is_set_up = store::Db::is_set_up(&dir.join("otcenter.db"));
            if is_set_up.map_err(|e| otc_server::unopened(&dir, e))? {
                return Err(Failed::other("already_set_up"));
            }
            let password = match user.is_empty() {
                true => String::new(),
                false => read_line("Password of the account")?,
            };
            let at = RestoreLook {
                path: from,
                username: user,
                password,
            };
            let back = bring_back(dir, at, installation, day, storage).await;
            back.map_err(Failed::other)?;
            Some(alone)
        }
    })
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn after_a_restore_only_the_service_with_this_data_is_named() {
        let get = |storage: &str, installed: Option<&str>| {
            let dir = Path::new(r"C:\ProgramData\OTCenter");
            closed_to_service(dir, storage, installed.map(Into::into))
        };
        let same = Some(r"c:\programdata\otcenter");
        assert_eq!(get(r"D:\Yedek", same), Some(r"D:\Yedek".into()));
        assert_eq!(get(r"D:\Yedek", Some(r"D:\Deneme")), None);
        assert_eq!(get(r"D:\Yedek", None), None);
        assert_eq!(get(r"C:\ProgramData\OTCenter\backups", same), None);
        assert_eq!(get(r"\\nas\yedek", same), None);
        assert_eq!(get("//nas/yedek", same), None);
    }
}
