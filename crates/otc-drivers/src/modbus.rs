//! Generic Modbus TCP. Vendor drivers reuse [`ReadOnly`] with their own register maps.

use async_trait::async_trait;
use otc_core::*;
use tokio::time::timeout;
use tokio_modbus::{
    client::{Context, tcp},
    prelude::{ExceptionCode, ReadCode, Reader, Slave, SlaveContext},
};

use crate::net;

pub const PORT: u16 = 502;

/// A Modbus connection that has no method for writing.
pub struct ReadOnly {
    ctx: Context,
    timeout: std::time::Duration,
}

/// Library errors and device exceptions in our terms.
fn flatten<T>(
    r: Result<Result<Result<T, ExceptionCode>, tokio_modbus::Error>, tokio::time::error::Elapsed>,
) -> DriverResult<T> {
    match r {
        Err(_) => Err(DriverError::Timeout),
        Ok(Err(tokio_modbus::Error::Transport(e))) => Err(e.into()),
        Ok(Err(tokio_modbus::Error::Protocol(e))) => Err(DriverError::protocol(e.to_string())),
        Ok(Ok(Err(ExceptionCode::IllegalFunction))) => {
            Err(DriverError::Unsupported("Modbus function".into()))
        }
        Ok(Ok(Err(ExceptionCode::IllegalDataAddress))) => {
            Err(DriverError::Unsupported("Modbus address".into()))
        }
        Ok(Ok(Err(e))) => Err(DriverError::protocol(format!("Modbus exception: {e}"))),
        Ok(Ok(Ok(v))) => Ok(v),
    }
}

impl ReadOnly {
    pub async fn connect(ep: &Endpoint, default_port: u16) -> DriverResult<Self> {
        let unit: u8 = ep.number("unit", 1)?;
        let stream = net::connect(ep, default_port).await?;
        let mut ctx = tcp::attach(stream);
        ctx.set_slave(Slave(unit));
        Ok(Self {
            ctx,
            timeout: ep.timeout,
        })
    }

    pub async fn holding(&mut self, addr: u16, count: u16) -> DriverResult<Vec<u16>> {
        flatten(timeout(self.timeout, self.ctx.read_holding_registers(addr, count)).await)
    }

    pub async fn input(&mut self, addr: u16, count: u16) -> DriverResult<Vec<u16>> {
        flatten(timeout(self.timeout, self.ctx.read_input_registers(addr, count)).await)
    }

    pub async fn coils(&mut self, addr: u16, count: u16) -> DriverResult<Vec<bool>> {
        flatten(timeout(self.timeout, self.ctx.read_coils(addr, count)).await)
    }

    /// Function 43/14. Many PLCs reject it, which is `Unsupported` and not a fault.
    pub async fn device_identification(&mut self) -> DriverResult<Identity> {
        let mut id = Identity::default();
        let mut next = 0u8;
        for _ in 0..8 {
            let r = flatten(
                timeout(
                    self.timeout,
                    self.ctx.read_device_identification(ReadCode::Regular, next),
                )
                .await,
            )?;
            for o in &r.device_id_objects {
                let Some(value) = net::text(&o.value) else {
                    continue;
                };
                match o.id {
                    0 => id.vendor = Some(value),
                    1 => id.order_code = Some(value),
                    2 => id.firmware = Some(value),
                    4 => id.model = Some(value),
                    5 => id.model = id.model.or(Some(value)),
                    6 => id.name = Some(value),
                    n => {
                        id.extra.insert(format!("object_{n}"), value);
                    }
                }
            }
            if !r.more_follows || r.next_object_id <= next {
                break;
            }
            next = r.next_object_id;
        }
        id.model = id.model.or_else(|| id.order_code.clone());
        Ok(id)
    }
}

pub struct ModbusDriver;

pub(crate) fn unit_option() -> OptionSpec {
    OptionSpec {
        key: "unit".into(),
        label: Text::new("İstasyon no", "Unit ID"),
        default: "1".into(),
        help: Text::new(
            "Ağ geçidi arkasındaki cihazlarda önemlidir",
            "Matters for devices behind a gateway",
        ),
    }
}

#[async_trait]
impl Driver for ModbusDriver {
    fn info(&self) -> DriverInfo {
        let cap = |function, note| Capability {
            function,
            access: Access::Automatic,
            evidence: Evidence::Simulated,
            requires_stop: Some(false),
            note,
        };
        DriverInfo {
            id: "modbus".into(),
            name: "Modbus TCP".into(),
            transport: Transport::Tcp,
            default_port: PORT,
            options: vec![unit_option()],
            needs_credentials: false,
            capabilities: vec![
                cap(
                    Function::Identify,
                    Text::new(
                        "Cihaz 43/14 fonksiyonunu destekliyorsa",
                        "If the device supports function 43/14",
                    ),
                ),
                cap(
                    Function::Health,
                    Text::new(
                        "Yalnızca erişilebilirlik. Modbus'ta ortak bir RUN/STOP bilgisi yoktur.",
                        "Reachability only. Modbus has no common RUN/STOP status.",
                    ),
                ),
            ],
        }
    }

    async fn identify(&self, ep: &Endpoint) -> DriverResult<Identity> {
        ReadOnly::connect(ep, PORT)
            .await?
            .device_identification()
            .await
    }

    /// Any answer, even an exception, proves that the Modbus server is alive.
    async fn health(&self, ep: &Endpoint) -> DriverResult<HealthReport> {
        match ReadOnly::connect(ep, PORT).await?.holding(0, 1).await {
            Ok(_) | Err(DriverError::Unsupported(_)) => {}
            Err(e) => return Err(e),
        }
        Ok(HealthReport {
            condition: Condition::Reachable,
            ..HealthReport::default()
        })
    }
}
