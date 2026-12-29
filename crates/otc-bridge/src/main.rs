use std::{path::PathBuf, time::Duration};

use clap::{Parser, Subcommand};
use otc_bridge::{Bridge, Client, Config, Result};
use otc_core::bridge::Pairing;
use tracing_subscriber::EnvFilter;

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
    /// Show the server and the allowed folders.
    Status,
    /// Watch the folders (default).
    Run,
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
                allowed: Config::load(&path).map(|c| c.allowed).unwrap_or_default(),
            };
            for f in &folders {
                println!("Allowed: {}", config.allow(f)?.display());
            }
            Client::new(&config.server)?.work().await?;
            config.save(&path)?;
            println!("Paired. Start watching with: otcenter-bridge run");
        }
        Command::Allow { folder } => {
            let mut config = Config::load(&path)?;
            println!("Allowed: {}", config.allow(&folder)?.display());
            config.save(&path)?;
        }
        Command::Status => {
            let config = Config::load(&path)?;
            println!("Server: {}", config.server.urls.join(", "));
            for f in &config.allowed {
                println!("Allowed: {}", f.display());
            }
            let work = Client::new(&config.server)?.work().await?;
            println!("Connected, {} folders to watch.", work.watches.len());
        }
        Command::Run => {
            let mut bridge = Bridge::new(Config::load(&path)?)?;
            let mut failed = false;
            let mut tick = tokio::time::interval(Duration::from_secs(15));
            loop {
                tokio::select! {
                    _ = tick.tick() => {}
                    _ = tokio::signal::ctrl_c() => return Ok(()),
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
    }
    Ok(())
}
