//! Controllers and panels whose vendors publish fixed Modbus addresses for their state.
//!
//! The same address means something else on every brand: register 60012 with the value 2
//! is RUN on an M241 and STOP on an M221. So the user chooses the map, and a value that
//! only the right device has is checked before anything read with it is shown.

mod dvp;
mod fbs;
mod permit;
mod place;
mod profile;
mod schneider;
mod schneider_text;
mod state;
mod weintek;
mod wire;

use async_trait::async_trait;
use otc_core::*;

pub use profile::{ALL, DVP, FBS, M2X1, M221, Profile, WEINTEK};
pub use wire::{Answer, MapClient};

use place::Place;
use profile::Map;
use state::State;

pub struct MapDriver(pub &'static Profile);

/// Why a map gave no result.
#[derive(Debug)]
enum Trouble {
    /// The map belongs to another device; holds the value that shows it.
    Foreign(String),
    Driver(DriverError),
}

type Checked<T> = Result<T, Trouble>;

impl From<DriverError> for Trouble {
    fn from(e: DriverError) -> Self {
        Self::Driver(e)
    }
}

const NO_PROGRAM: &str =
    "the program cannot be read over Modbus; use the vendor software or an SD card backup";

impl MapDriver {
    fn or_error(&self, trouble: Trouble) -> DriverError {
        match trouble {
            Trouble::Foreign(shown) => DriverError::Unsupported(format!(
                "the register map {} does not fit this device ({shown})",
                self.0.id
            )),
            Trouble::Driver(e) => e,
        }
    }

    async fn points(&self, ep: &Endpoint, places: Vec<Place>) -> Checked<Vec<IoPoint>> {
        let mut c = MapClient::connect(ep, self.0).await?;
        if self.0.map == Map::Fbs {
            fbs::verify(&mut c).await?;
        } else {
            dvp::verify(&mut c).await?;
        }
        let mut points = Vec::new();
        for place in places {
            let mut states = Vec::new();
            for block in place.blocks() {
                states.extend(c.states(block).await?);
            }
            points.extend(place.points(&states));
        }
        Ok(points)
    }
}

/// A wrong map says nothing about the device, except that it answers. So nothing that was
/// found before is over.
fn wrong_map(map: Map, shown: String) -> HealthReport {
    let mut state = State::default();
    state.leave_open(match map {
        Map::M2x1 => schneider::m2x1_codes(),
        Map::M221 => schneider::m221_codes(),
        Map::Dvp => dvp::codes(),
        Map::Weintek => weintek::codes(),
        Map::Fbs => fbs::codes(),
    });
    state.add(
        Severity::Info,
        shown,
        (
            "Seçilen sürücünün adres haritası bu cihaza uymuyor, bu yüzden değerler gösterilmiyor",
            "The address map of the chosen driver does not fit this device, so no values are shown",
        ),
    );
    state.report()
}

#[async_trait]
impl Driver for MapDriver {
    fn info(&self) -> DriverInfo {
        let p = self.0;
        DriverInfo {
            id: p.id.into(),
            name: p.name.into(),
            transport: Transport::Tcp,
            default_port: p.ports[0],
            options: vec![OptionSpec {
                default: p.unit.to_string(),
                help: Text::new(p.unit_help.0, p.unit_help.1),
                ..crate::modbus::unit_option()
            }],
            needs_credentials: false,
            capabilities: (p.functions.iter())
                .map(|(function, (tr, en))| Capability {
                    function: *function,
                    access: Access::Automatic,
                    evidence: Evidence::Simulated,
                    requires_stop: Some(false),
                    note: Text::new(*tr, *en),
                })
                .collect(),
        }
    }

    async fn identify(&self, ep: &Endpoint) -> DriverResult<Identity> {
        match self.0.map {
            Map::M2x1 => schneider::m2x1_identify(ep, self.0).await,
            Map::M221 => schneider::m221_identify(ep, self.0).await,
            Map::Dvp => dvp::identify(ep, self.0).await,
            Map::Weintek => weintek::identify(ep, self.0).await,
            Map::Fbs => fbs::identify(ep, self.0).await,
        }
        .map_err(|e| self.or_error(e))
    }

    async fn health(&self, ep: &Endpoint) -> DriverResult<HealthReport> {
        let state = match self.0.map {
            Map::M2x1 => schneider::m2x1_health(ep, self.0).await,
            Map::M221 => schneider::m221_health(ep, self.0).await,
            Map::Dvp => dvp::health(ep, self.0).await,
            Map::Weintek => weintek::health(ep, self.0).await,
            Map::Fbs => fbs::health(ep, self.0).await,
        };
        match state {
            Ok(state) => Ok(state.report()),
            Err(Trouble::Foreign(shown)) => Ok(wrong_map(self.0.map, shown)),
            Err(Trouble::Driver(e)) => Err(e),
        }
    }

    async fn fingerprint(&self, ep: &Endpoint) -> DriverResult<Fingerprint> {
        match self.0.map {
            Map::M2x1 => schneider::m2x1_fingerprint(ep, self.0).await,
            Map::M221 => schneider::m221_fingerprint(ep, self.0).await,
            Map::Dvp => dvp::fingerprint(ep, self.0).await,
            Map::Weintek => weintek::fingerprint(ep, self.0).await,
            Map::Fbs => Err(DriverError::Unsupported(
                "an FBs has no register that changes with the program".into(),
            )
            .into()),
        }
        .map_err(|e| self.or_error(e))
    }

    async fn read_io(&self, ep: &Endpoint, ranges: &[IoRange]) -> DriverResult<IoReport> {
        IoRange::check(ranges)?;
        let places = ranges
            .iter()
            .map(|r| Place::parse(self.0, r))
            .collect::<DriverResult<Vec<_>>>()?;
        let points = self.points(ep, places).await;
        Ok(IoReport {
            source: IoSource::ProcessImage,
            points: points.map_err(|e| self.or_error(e))?,
        })
    }

    async fn capture(&self, _: &Endpoint, _: &Progress) -> DriverResult<Capture> {
        Err(DriverError::Unsupported(NO_PROGRAM.into()))
    }
}
