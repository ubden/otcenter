//! The way to cards through the service `OTCenterCard`, for a server without administrator
//! rights. The other end is in `otc-card`.

use std::{
    io,
    os::windows::{
        fs::OpenOptionsExt,
        io::{AsRawHandle, IntoRawHandle},
    },
    time::Duration,
};

use otc_card::{Ask, PIPE, Request};
use otc_service::{CARDS, PIPE_RIGHTS, is_administrator, start, state};
use tokio::{io::AsyncWriteExt, net::windows::named_pipe::NamedPipeClient, time::sleep};
use windows_sys::Win32::{
    Foundation::{ERROR_FILE_NOT_FOUND, ERROR_PIPE_BUSY},
    Storage::FileSystem::{FILE_FLAG_OVERLAPPED, SECURITY_IMPERSONATION},
    System::Pipes::GetNamedPipeServerProcessId,
};

/// The pipe is there when the service says that it runs; between two clients it can be busy.
const TRIES: u32 = 50;
const PAUSE: Duration = Duration::from_millis(100);

/// Whether cards are reached through the service. An administrator needs nobody.
pub async fn is_needed() -> bool {
    let look = || !is_administrator() && matches!(state(CARDS), Ok(Some(_)));
    tokio::task::spawn_blocking(look).await.unwrap_or(false)
}

/// Connects and hands over the request. `pipe` is another one than that of the service, for
/// tests.
pub async fn ask(pipe: Option<&str>, request: &Request) -> io::Result<NamedPipeClient> {
    let service = match pipe {
        Some(_) => None,
        None => {
            let started = tokio::task::spawn_blocking(|| start(CARDS)).await?;
            Some(started.map_err(|e| io::Error::other(e.text))?)
        }
    };
    let mut client = open(pipe.unwrap_or(PIPE)).await?;
    // Another program could have taken the name of the pipe.
    if let Some(service) = service
        && owner(&client)? != service
    {
        return Err(io::Error::other("the pipe does not belong to the service"));
    }
    let mut line = serde_json::to_vec(request)?;
    line.push(b'\n');
    client.write_all(&line).await?;
    client.flush().await?;
    Ok(client)
}

async fn open(pipe: &str) -> io::Result<NamedPipeClient> {
    let mut tries = 0;
    loop {
        let opened = std::fs::OpenOptions::new()
            .access_mode(PIPE_RIGHTS)
            .custom_flags(FILE_FLAG_OVERLAPPED)
            // The service opens our files with our rights.
            .security_qos_flags(SECURITY_IMPERSONATION)
            .open(pipe);
        match opened {
            // SAFETY: a pipe that was opened for overlapped use, and nobody else has it.
            Ok(file) => return unsafe { NamedPipeClient::from_raw_handle(file.into_raw_handle()) },
            Err(e)
                if tries < TRIES
                    && [ERROR_FILE_NOT_FOUND, ERROR_PIPE_BUSY]
                        .contains(&(e.raw_os_error().unwrap_or(0) as u32)) =>
            {
                tries += 1;
                sleep(PAUSE).await;
            }
            Err(e) => return Err(e),
        }
    }
}

/// The process at the other end.
fn owner(client: &NamedPipeClient) -> io::Result<u32> {
    let mut process = 0;
    // SAFETY: the pipe is open.
    match unsafe { GetNamedPipeServerProcessId(client.as_raw_handle(), &mut process) } {
        0 => Err(io::Error::last_os_error()),
        _ => Ok(process),
    }
}

/// `None` for what needs no card and therefore no rights.
pub fn request(task: &super::tool::Task) -> Option<Ask> {
    use super::tool::Task;
    Some(match task.clone() {
        Task::List => Ask::List {},
        Task::Show { disk } => Ask::Show { disk },
        Task::Read { disk, image } => Ask::Read { disk, image },
        Task::Write {
            disk,
            image,
            token,
            save,
        } => Ask::Write {
            disk,
            image,
            token: token.as_str().into(),
            save,
        },
        Task::Inspect { .. } | Task::MakeTrial { .. } => return None,
    })
}
