use std::{
    path::{Path, PathBuf},
    time::Duration,
};

use clap::{Parser, Subcommand};
use otc_bridge::{Bridge, Client, Config, Result, Tool, clear, tool};
use otc_core::bridge::{Pairing, Purpose};
use tracing_subscriber::EnvFilter;

/// Goes on until something in the settings is wrong.
async fn watch(bridge: &mut Bridge, path: &Path) -> Result<()> {
    let mut failed = false;
    let mut tick = tokio::time::interval(Duration::from_secs(15));
    loop {
        tick.tick().await;
        // Whatever was allowed meanwhile counts without a new start.
        if let Ok(now) = Config::load(path)
            && now != *bridge.config()
        {
            bridge.adopt(now)?;
        }
        match bridge.round().await {
            Ok(n) => {
                if failed {
                    tracing::info!("connected again");
                }
                failed = false;
                if n > 0 {
                    tracing::info!("delivered {n} folders");
                }
            }
            // One line per interruption, not one per attempt.
            Err(e) if !failed => {
                tracing::warn!("{e}");
                failed = true;
            }
            Err(_) => {}
        }
    }
}

/// Ctrl+C, and what the system sends when the window is closed, the user signs out or the
/// computer goes down; on Linux and Mac what it sends to a service.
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
    #[cfg(windows)]
    {
        use tokio::signal::windows::{ctrl_close, ctrl_logoff, ctrl_shutdown};
        if let (Ok(mut close), Ok(mut logoff), Ok(mut down)) =
            (ctrl_close(), ctrl_logoff(), ctrl_shutdown())
        {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {}
                _ = close.recv() => {}
                _ = logoff.recv() => {}
                _ = down.recv() => {}
            }
            return;
        }
    }
    let _ = tokio::signal::ctrl_c().await;
}

/// Delivers project folders of this computer to OTCenter.
#[derive(Parser)]
#[command(name = "otcenter-bridge", version)]
struct Cli {
    /// Settings of this bridge; the default lies in your user profile.
    #[arg(long, env = "OTCENTER_BRIDGE", global = true)]
    config: Option<PathBuf>,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Connect this computer with the code from OTCenter.
    Pair {
        code: String,
        /// Folder that OTCenter may read, with everything below it.
        #[arg(long = "allow")]
        folders: Vec<PathBuf>,
    },
    /// Let OTCenter read one more folder.
    Allow { folder: PathBuf },
    /// Programs on this computer that OTCenter may start.
    Tool {
        #[command(subcommand)]
        command: ToolCommand,
    },
    /// Show the server, the allowed folders and the allowed programs.
    Status,
    /// Watch the folders and wait for work (default).
    Run,
}

#[derive(Subcommand)]
enum ToolCommand {
    /// Allow one more program, or change the one with this name.
    ///
    /// The places stand in quotes, because PowerShell reads bare braces as something else.
    ///
    /// Example: otcenter-bridge tool add "Line 1 upload" --for read -- C:\Tools\upload.exe
    /// --to "{folder}" "{address}"
    ///
    /// Example: otcenter-bridge tool add "Disk C" --for image --folder D:\Images --
    /// C:\Tools\wimlib-imagex.exe capture C:\ "{folder}\{name}.wim" --snapshot --check
    Add {
        /// The name that OTCenter shows.
        name: String,
        /// What it does: `read` a device, `write` to a device, `export` a project, or make an
        /// `image` of a disk of this computer.
        #[arg(long = "for", value_parser = purpose)]
        purpose: Purpose,
        /// After this time it is ended. Without it 30, for an image 360.
        #[arg(long)]
        minutes: Option<u32>,
        /// Where its empty folder is made. An image needs a disk with enough room.
        #[arg(long)]
        folder: Option<PathBuf>,
        /// Full path of the program and its arguments. {folder}, {address}, {port}, {name},
        /// {extra} and {project} are replaced. User name and password come in the
        /// environment as OTC_USER and OTC_PASSWORD.
        #[arg(last = true, required = true)]
        command: Vec<String>,
    },
    /// Show the allowed programs and the places in their arguments.
    List,
    /// OTCenter may not start this program any more.
    Remove { name: String },
}

fn purpose(text: &str) -> std::result::Result<Purpose, String> {
    match text {
        "read" => Ok(Purpose::Read),
        "write" => Ok(Purpose::Write),
        "export" => Ok(Purpose::Export),
        "image" => Ok(Purpose::Image),
        _ => Err("read, write, export or image".into()),
    }
}

fn show(t: &Tool) {
    let arguments = t.arguments.join(" ");
    println!(
        "{} ({:?}, {} min): {} {arguments}",
        t.name,
        t.purpose,
        t.minutes,
        t.program.display()
    );
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let filter = EnvFilter::try_from_env("OTCENTER_LOG").unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .init();
    let path = cli
        .config
        .or_else(Config::default_path)
        .ok_or("no user profile; use --config")?;
    match cli.command.unwrap_or(Command::Run) {
        Command::Pair { code, folders } => {
            let server = Pairing::decode(&code).ok_or("this is not a pairing code")?;
            let mut config = Config {
                server,
                allowed: vec![],
                tools: vec![],
            };
            if let Ok(old) = Config::load(&path) {
                (config.allowed, config.tools) = (old.allowed, old.tools);
            }
            for f in &folders {
                println!("Allowed: {}", config.allow(f)?.display());
            }
            Client::new(&config.server)?.look().await?;
            config.save(&path)?;
            println!("Paired. Start watching with: otcenter-bridge run");
        }
        Command::Allow { folder } => {
            let mut config = Config::load(&path)?;
            println!("Allowed: {}", config.allow(&folder)?.display());
            config.save(&path)?;
        }
        Command::Tool { command } => {
            let mut config = Config::load(&path)?;
            match command {
                ToolCommand::Add {
                    name,
                    purpose,
                    minutes,
                    folder,
                    command,
                } => {
                    let (program, arguments) = command.split_first().ok_or("no program")?;
                    let tool = Tool {
                        name: name.trim().into(),
                        purpose,
                        program: program.into(),
                        arguments: arguments.to_vec(),
                        minutes: minutes.unwrap_or_else(|| tool::usual_minutes(purpose)),
                        folder,
                    };
                    config.set_up(tool.clone())?;
                    config.save(&path)?;
                    show(&tool);
                    if !tool.has_places() {
                        println!(
                            "Its arguments hold no place such as \"{{folder}}\". If you typed one, \
                             put it in quotes and add the program again."
                        );
                    }
                }
                ToolCommand::List => {
                    config.tools.iter().for_each(show);
                    println!("Places in the arguments:");
                    for (place, meaning) in tool::PLACES {
                        println!("  {{{place}}}  {meaning}");
                    }
                }
                ToolCommand::Remove { name } => {
                    let before = config.tools.len();
                    config.tools.retain(|t| t.name != name);
                    if config.tools.len() == before {
                        return Err(format!("there is no program {name:?}").into());
                    }
                    config.save(&path)?;
                }
            }
        }
        Command::Status => {
            let config = Config::load(&path)?;
            println!("Server: {}", config.server.urls.join(", "));
            for f in &config.allowed {
                println!("Allowed: {}", f.display());
            }
            config.tools.iter().for_each(show);
            let work = Client::new(&config.server)?.look().await?;
            println!("Connected, {} folders to watch.", work.watches.len());
        }
        Command::Run => {
            let config = Config::load(&path)?;
            clear(None);
            for folder in config.tools.iter().filter_map(|t| t.folder.as_deref()) {
                clear(Some(folder));
            }
            let mut bridge = Bridge::new(config)?;
            let end = tokio::select! {
                end = watch(&mut bridge, &path) => end,
                () = asked_to_stop() => Ok(()),
            };
            // Also after a mistake: a program that loads a controller is waited for.
            bridge.close().await;
            end?;
        }
    }
    Ok(())
}
