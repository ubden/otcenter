//! Generic Modbus TCP. Vendor drivers reuse [`ReadOnly`] with their own register maps.

use std::time::Duration;

use async_trait::async_trait;
use otc_core::*;
use tokio::time::{sleep, timeout};
use tokio_modbus::{
    client::{Client, Context, tcp},
    prelude::{
        ExceptionCode, ReadCode, ReadDeviceIdentificationResponse, Request, Response, Slave,
        SlaveContext,
    },
};

use crate::net;

pub const PORT: u16 = 502;

/// Answers of function 43/14 before a device that never ends its list is left.
const MAX_PAGES: usize = 8;
/// Before the only repeat to a device that says it is busy.
const BUSY: Duration = Duration::from_millis(100);
/// Begins the message when a gateway answers in place of a silent device behind it.
pub const GATEWAY: &str = "Modbus gateway";

/// A Modbus connection that has no method for writing.
pub struct ReadOnly {
    ctx: Context,
    timeout: Duration,
}

/// What a refusal of the device means in our terms.
fn refusal(code: ExceptionCode) -> DriverError {
    match code {
        ExceptionCode::IllegalFunction => DriverError::Unsupported("Modbus function".into()),
        ExceptionCode::IllegalDataAddress => DriverError::Unsupported("Modbus address".into()),
        ExceptionCode::GatewayPathUnavailable | ExceptionCode::GatewayTargetDevice => {
            DriverError::Unreachable(format!("{GATEWAY}: {code}"))
        }
        code => DriverError::protocol(format!("Modbus exception: {code}")),
    }
}

fn broken(e: tokio_modbus::Error) -> DriverError {
    match e {
        tokio_modbus::Error::Protocol(e) => DriverError::protocol(e.to_string()),
        // Not from the system, so the library could not make sense of the answer.
        tokio_modbus::Error::Transport(e) if e.raw_os_error().is_none() => {
            DriverError::protocol(e.to_string())
        }
        tokio_modbus::Error::Transport(e) => match e.into() {
            // At the end of a connection the library passes on whatever error the
            // system had last, which says nothing.
            DriverError::Io(_) => DriverError::Io("the device closed the connection".into()),
            e => e,
        },
    }
}

impl ReadOnly {
    pub async fn connect(ep: &Endpoint, default_port: u16) -> DriverResult<Self> {
        Self::open(ep, default_port, ep.number("unit", 1)?).await
    }

    pub async fn open(ep: &Endpoint, default_port: u16, unit: u8) -> DriverResult<Self> {
        let stream = net::connect(ep, default_port).await?;
        let mut ctx = tcp::attach(stream);
        ctx.set_slave(Slave(unit));
        Ok(Self {
            ctx,
            timeout: ep.timeout,
        })
    }

    async fn once(
        &mut self,
        request: Request<'_>,
    ) -> DriverResult<Result<Response, ExceptionCode>> {
        timeout(self.timeout, self.ctx.call(request))
            .await
            .map_err(|_| DriverError::Timeout)?
            .map_err(broken)
    }

    /// One request and its answer. Whether the answer has the right size is for the
    /// callers to check, because the library does not.
    async fn call(
        &mut self,
        request: Request<'_>,
    ) -> DriverResult<Result<Response, ExceptionCode>> {
        match self.once(request.clone()).await? {
            Err(ExceptionCode::Acknowledge | ExceptionCode::ServerDeviceBusy) => {
                sleep(BUSY).await;
                self.once(request).await
            }
            answer => Ok(answer),
        }
    }

    async fn words(&mut self, request: Request<'_>, count: u16) -> DriverResult<Vec<u16>> {
        match self.call(request).await?.map_err(refusal)? {
            Response::ReadHoldingRegisters(list) | Response::ReadInputRegisters(list)
                if list.len() == usize::from(count) =>
            {
                Ok(list)
            }
            _ => Err(DriverError::protocol("not the number of registers asked")),
        }
    }

    async fn bits(&mut self, request: Request<'_>, count: u16) -> DriverResult<Vec<bool>> {
        let count = usize::from(count);
        match self.call(request).await?.map_err(refusal)? {
            // The answer consists of whole bytes.
            Response::ReadCoils(mut list) | Response::ReadDiscreteInputs(mut list)
                if list.len() == count.next_multiple_of(8) =>
            {
                list.truncate(count);
                Ok(list)
            }
            _ => Err(DriverError::protocol("not the number of bits asked")),
        }
    }

    pub async fn holding(&mut self, addr: u16, count: u16) -> DriverResult<Vec<u16>> {
        self.words(Request::ReadHoldingRegisters(addr, count), count)
            .await
    }

    pub async fn input(&mut self, addr: u16, count: u16) -> DriverResult<Vec<u16>> {
        self.words(Request::ReadInputRegisters(addr, count), count)
            .await
    }

    pub async fn coils(&mut self, addr: u16, count: u16) -> DriverResult<Vec<bool>> {
        self.bits(Request::ReadCoils(addr, count), count).await
    }

    pub async fn discrete(&mut self, addr: u16, count: u16) -> DriverResult<Vec<bool>> {
        self.bits(Request::ReadDiscreteInputs(addr, count), count)
            .await
    }

    /// The points of a range in the notation of [`place`].
    pub async fn points(&mut self, range: &IoRange) -> DriverResult<Vec<IoPoint>> {
        let (letters, first) = place(range)?;
        let bit = |direction, list: Vec<bool>| -> Vec<IoPoint> {
            let name = |i| format!("{letters}{}", first + i);
            (0..)
                .zip(list)
                .map(|(i, on)| IoPoint::digital(name(i), direction, on))
                .collect()
        };
        let word = |direction, list: Vec<u16>| -> Vec<IoPoint> {
            let name = |i| format!("{letters}{}", first + i);
            (0..)
                .zip(list)
                .map(|(i, v)| IoPoint::analog(name(i), direction, f64::from(v)))
                .collect()
        };
        Ok(match letters.as_str() {
            "DI" => bit(Direction::Input, self.discrete(first, range.count).await?),
            "CO" => bit(Direction::Output, self.coils(first, range.count).await?),
            "IR" => word(Direction::Input, self.input(first, range.count).await?),
            // Memory the program shares; whether it drives a terminal only the program knows.
            "HR" => word(Direction::Other, self.holding(first, range.count).await?),
            _ => return Err(range.invalid()),
        })
    }

    /// One answer of function 43/14, beginning with `object`. Many PLCs reject the
    /// function, which is `Unsupported` and not a fault.
    pub async fn identification(
        &mut self,
        code: ReadCode,
        object: u8,
    ) -> DriverResult<ReadDeviceIdentificationResponse> {
        let request = Request::ReadDeviceIdentification(code, object);
        match self.call(request).await? {
            // A device that knows fewer objects may answer with its own, lower code.
            Ok(Response::ReadDeviceIdentification(page))
                if page.read_code.value() <= code.value() =>
            {
                Ok(page)
            }
            Ok(_) => Err(DriverError::protocol("answer to another identification")),
            Err(code) => Err(match refusal(code) {
                e @ DriverError::Unreachable(_) => e,
                _ => DriverError::Unsupported("Modbus function 43/14".into()),
            }),
        }
    }

    pub async fn device_identification(&mut self) -> DriverResult<Identity> {
        let mut id = Identity::default();
        let mut next = Some(0);
        for _ in 0..MAX_PAGES {
            let Some(object) = next else { break };
            let page = self.identification(ReadCode::Regular, object).await?;
            next = add_objects(&mut id, &page, object);
        }
        id.model = id.model.or_else(|| id.order_code.clone());
        Ok(id)
    }
}

/// Enters the objects of one answer that was asked from `object` on, and returns the
/// object to go on with. A list that does not get ahead ends there.
pub fn add_objects(
    id: &mut Identity,
    page: &ReadDeviceIdentificationResponse,
    object: u8,
) -> Option<u8> {
    for o in &page.device_id_objects {
        let Some(value) = net::text(&o.value) else {
            continue;
        };
        match o.id {
            0 => id.vendor = Some(value),
            1 => id.order_code = Some(value),
            2 => id.firmware = Some(value),
            4 => id.model = Some(value),
            5 => id.model = id.model.take().or(Some(value)),
            6 => id.name = Some(value),
            n => {
                id.extra.insert(format!("object_{n}"), value);
            }
        }
    }
    (page.more_follows && page.next_object_id > object).then_some(page.next_object_id)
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
        ..Default::default()
    }
}

/// Table and first address: `DI` discrete inputs, `CO` coils, `IR` input registers, `HR` holding
/// registers, each with the address of the frame, which begins at 0.
fn place(range: &IoRange) -> DriverResult<(String, u16)> {
    let (letters, place) = range.split()?;
    let first: u16 = place.trim_end().parse().map_err(|_| range.invalid())?;
    let fits = first.checked_add(range.count).is_some();
    if fits && ["DI", "CO", "IR", "HR"].contains(&letters.as_str()) {
        Ok((letters, first))
    } else {
        Err(range.invalid())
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
                cap(
                    Function::Io,
                    Text::new(
                        "Hangi adresin hangi klemense karşılık geldiği cihazın kılavuzunda yazar.",
                        "The manual of the device says which address belongs to which terminal.",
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

    async fn read_io(&self, ep: &Endpoint, ranges: &[IoRange]) -> DriverResult<IoReport> {
        IoRange::check(ranges)?;
        ranges.iter().try_for_each(|r| place(r).map(|_| ()))?;
        let mut c = ReadOnly::connect(ep, PORT).await?;
        let mut points = Vec::new();
        for range in ranges {
            points.extend(c.points(range).await?);
        }
        Ok(IoReport {
            source: IoSource::ProcessImage,
            points,
        })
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
