use std::{net::SocketAddr, path::PathBuf};

use clap::{Parser, Subcommand};
use otc_server::{App, Config, LoadPace, router};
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
        #[arg(long, env = "OTCENTER_LISTEN", default_value = "127.0.0.1:8470")]
        listen: SocketAddr,
    },
    /// Set a new password for a user who is locked out. Reads it from standard input.
    ResetPassword { username: String },
    /// Rebuild the key on a new computer. Reads the recovery code from standard input.
    Recover,
}

fn default_data_dir() -> PathBuf {
    if cfg!(windows) {
        PathBuf::from(std::env::var_os("ProgramData").unwrap_or_else(|| "C:\\ProgramData".into()))
            .join("OTCenter")
    } else {
        "/var/lib/otcenter".into()
    }
}

fn read_line(prompt: &str) -> std::io::Result<String> {
    eprint!("{prompt}: ");
    let mut line = String::new();
    std::io::stdin().read_line(&mut line)?;
    Ok(line.trim_end_matches(['\r', '\n']).to_string())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let filter = EnvFilter::try_from_env("OTCENTER_LOG").unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .init();

    // Paths shown to the user and stored in settings must not depend on the working directory.
    let dir = std::path::absolute(cli.data.unwrap_or_else(default_data_dir))?;
    match cli.command.unwrap_or(Command::Run {
        listen: ([127, 0, 0, 1], 8470).into(),
    }) {
        Command::Run { listen } => {
            if !listen.ip().is_loopback() {
                return Err("this address is only for the server computer itself, use 127.0.0.1; access from the network is switched on in the settings and is encrypted".into());
            }
            // First of all: OTCenter that is started twice has to end here, before it takes
            // the running work of the other one for leftovers.
            let listener = tokio::net::TcpListener::bind(listen).await?;
            let app = App::open(Config {
                dir,
                loads: LoadPace::default(),
            })
            .await?;
            app.start().await;
            tracing::info!("OTCenter is ready at http://{}", listener.local_addr()?);
            axum::serve(
                listener,
                router(app).into_make_service_with_connect_info::<SocketAddr>(),
            )
            .with_graceful_shutdown(async {
                let _ = tokio::signal::ctrl_c().await;
            })
            .await?;
        }
        Command::ResetPassword { username } => {
            let db = store::Db::open(&dir.join("otcenter.db"))?;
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
        }
        Command::Recover => {
            store::Vault::recover(&dir, &read_line("Recovery code")?)?;
            println!("Key restored. Start OTCenter normally.");
        }
    }
    Ok(())
}
