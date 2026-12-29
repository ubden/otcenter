//! For devices without a supported protocol: is the port open?

use async_trait::async_trait;
use otc_core::*;

use crate::net;

pub struct TcpDriver;

#[async_trait]
impl Driver for TcpDriver {
    fn info(&self) -> DriverInfo {
        DriverInfo {
            id: "tcp".into(),
            name: "TCP port".into(),
            transport: Transport::Tcp,
            default_port: 80,
            options: vec![],
            needs_credentials: false,
            capabilities: vec![Capability {
                function: Function::Health,
                access: Access::Automatic,
                evidence: Evidence::Simulated,
                requires_stop: Some(false),
                note: Text::new(
                    "Yalnızca portun açık olduğunu gösterir",
                    "Only shows that the port is open",
                ),
            }],
        }
    }

    async fn identify(&self, _: &Endpoint) -> DriverResult<Identity> {
        Err(DriverError::Unsupported("identification".into()))
    }

    async fn health(&self, ep: &Endpoint) -> DriverResult<HealthReport> {
        net::connect(ep, 80).await?;
        // The finding keeps an open port from looking like a healthy device.
        let finding = Diagnostic {
            severity: Severity::Info,
            code: "TCP".into(),
            text: Text::new(
                "Yalnızca portun açık olduğu görüldü; cihazın durumu okunmuyor",
                "Only an open port was seen; the state of the device is not read",
            ),
        };
        Ok(HealthReport {
            condition: Condition::Reachable,
            diagnostics: vec![finding],
            ..HealthReport::default()
        })
    }
}
