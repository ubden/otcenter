//! For panels and other devices that are only watched from outside: does it answer on the network?

use std::{net::IpAddr, time::Duration};

use async_trait::async_trait;
use otc_core::*;

use crate::net;

pub struct PingDriver;

#[async_trait]
impl Driver for PingDriver {
    fn info(&self) -> DriverInfo {
        DriverInfo {
            id: "ping".into(),
            name: "Ping".into(),
            transport: Transport::Icmp,
            default_port: 0,
            options: vec![],
            needs_credentials: false,
            capabilities: vec![Capability {
                function: Function::Health,
                access: Access::Automatic,
                evidence: Evidence::Simulated,
                requires_stop: Some(false),
                note: Text::new(
                    "Yalnızca cihazın ağda yanıt verdiğini gösterir",
                    "Only shows that the device answers on the network",
                ),
            }],
        }
    }

    async fn identify(&self, _: &Endpoint) -> DriverResult<Identity> {
        Err(DriverError::Unsupported("identification".into()))
    }

    async fn health(&self, ep: &Endpoint) -> DriverResult<HealthReport> {
        ping(ep).await?;
        let finding = Diagnostic {
            severity: Severity::Info,
            code: "PING".into(),
            text: Text::new(
                "Yalnızca ağ yanıtı görüldü; cihazın durumu okunmuyor",
                "Only an answer on the network was seen; the state of the device is not read",
            ),
        };
        Ok(HealthReport {
            condition: Condition::Reachable,
            diagnostics: vec![finding],
            ..HealthReport::default()
        })
    }
}

/// One echo request.
pub async fn ping(ep: &Endpoint) -> DriverResult<()> {
    let ip = net::resolve(ep, 0).await?.ip();
    let wait = ep.timeout;
    tokio::task::spawn_blocking(move || echo(ip, wait))
        .await
        .map_err(|e| DriverError::Unreachable(e.to_string()))?
}

#[cfg(windows)]
fn echo(ip: IpAddr, wait: Duration) -> DriverResult<()> {
    use windows::Win32::NetworkManagement::IpHelper::{
        ICMP_ECHO_REPLY, IP_REQ_TIMED_OUT, IP_SUCCESS, IcmpCloseHandle, IcmpCreateFile,
        IcmpSendEcho,
    };

    let IpAddr::V4(ip) = ip else {
        return Err(DriverError::Unsupported("ping over IPv6".into()));
    };
    let data = *b"OTCenter";
    // Room for the reply, the echoed data and the eight bytes the API asks for.
    let mut reply = [0u64; 32];
    // SAFETY: both buffers outlive the call, their sizes are passed along, `reply` is aligned
    // for ICMP_ECHO_REPLY, and the structure is only read when the API reports one.
    let (count, status) = unsafe {
        let handle =
            IcmpCreateFile().map_err(|e| DriverError::Unreachable(e.message().to_string()))?;
        let count = IcmpSendEcho(
            handle,
            u32::from_ne_bytes(ip.octets()),
            data.as_ptr().cast(),
            data.len() as u16,
            None,
            reply.as_mut_ptr().cast(),
            size_of_val(&reply) as u32,
            wait.as_millis() as u32,
        );
        let _ = IcmpCloseHandle(handle);
        (count, (*reply.as_ptr().cast::<ICMP_ECHO_REPLY>()).Status)
    };
    match status {
        IP_SUCCESS if count > 0 => Ok(()),
        IP_SUCCESS | IP_REQ_TIMED_OUT => Err(DriverError::Timeout),
        code => Err(DriverError::Unreachable(format!("ping status {code}"))),
    }
}

/// Raw sockets need root on Linux; the `ping` program of the system does not.
#[cfg(not(windows))]
fn echo(ip: IpAddr, wait: Duration) -> DriverResult<()> {
    // There it is another program, and nobody has asked for it yet.
    if cfg!(target_os = "macos") && ip.is_ipv6() {
        return Err(DriverError::Unsupported("ping over IPv6".into()));
    }
    // Seconds on Linux, thousandths of a second on a Mac.
    let longest = match cfg!(target_os = "macos") {
        true => wait.as_millis().max(1).to_string(),
        false => wait.as_secs().max(1).to_string(),
    };
    let done = std::process::Command::new("ping")
        .args(["-n", "-c", "1", "-W", &longest, &ip.to_string()])
        .output()
        .map_err(|e| DriverError::Unreachable(format!("the program ping: {e}")))?;
    // Nothing came back. Every other number means that nothing was sent.
    let silent = if cfg!(target_os = "macos") { 2 } else { 1 };
    match done.status.code() {
        Some(0) => Ok(()),
        Some(code) if code == silent => Err(DriverError::Timeout),
        _ => {
            let why = String::from_utf8_lossy(&done.stderr);
            Err(DriverError::Unreachable(format!("ping: {}", why.trim())))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_device_that_answers_is_reachable_but_not_called_healthy() {
        let report = PingDriver
            .health(&Endpoint::new("127.77.0.200"))
            .await
            .unwrap();
        assert_eq!(report.condition, Condition::Reachable);
        assert_eq!(report.diagnostics[0].code, "PING");
    }

    #[tokio::test]
    async fn silence_is_an_error() {
        // Reserved for documentation, so nothing answers there.
        let mut ep = Endpoint::new("192.0.2.1");
        ep.timeout = Duration::from_millis(400);
        let e = PingDriver.health(&ep).await.unwrap_err();
        assert!(
            matches!(e.kind(), ErrorKind::Timeout | ErrorKind::Unreachable),
            "{e}"
        );
    }
}
