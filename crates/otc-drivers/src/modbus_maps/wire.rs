//! A connection on which only the blocks of one profile can be asked.

use otc_core::{DriverError, DriverResult, Endpoint, Identity};
use tokio_modbus::prelude::{ReadCode, ReadDeviceIdentificationResponse};

use super::{
    Checked, Trouble,
    permit::{self, Ask, Block, LAST_BASIC},
    profile::Profile,
};
use crate::modbus::{GATEWAY, ReadOnly, add_objects};

/// What a device answered, by the kind of the request.
#[derive(Debug)]
pub enum Answer {
    /// Coils or inputs.
    Bits(Vec<bool>),
    Registers(Vec<u16>),
    Identity(ReadDeviceIdentificationResponse),
}

pub struct MapClient {
    /// Empty after a failed exchange, so that nothing late can be taken for an answer.
    link: Option<ReadOnly>,
    profile: &'static Profile,
}

/// Adds the two usual reasons, which cannot be told apart from outside.
fn no_server(e: DriverError) -> DriverError {
    match e {
        DriverError::Unreachable(why) if why.starts_with(GATEWAY) => DriverError::Unreachable(why),
        DriverError::Unreachable(why) | DriverError::Io(why) => DriverError::Unreachable(format!(
            "{why}; the Modbus server of the device may be switched off, or its list of permitted addresses may lack this computer"
        )),
        e => e,
    }
}

impl MapClient {
    pub async fn connect(ep: &Endpoint, profile: &'static Profile) -> DriverResult<Self> {
        let unit = ep.number("unit", profile.unit)?;
        let mut result = Err(DriverError::Timeout);
        for port in profile.ports_for(ep) {
            result = ReadOnly::open(ep, port, unit).await;
            if result.is_ok() {
                break;
            }
        }
        Ok(Self {
            link: Some(result.map_err(no_server)?),
            profile,
        })
    }

    /// The only way to the wire.
    pub async fn request(&mut self, request: &[u8]) -> DriverResult<Answer> {
        let ask = permit::check(self.profile, request)?;
        let mut link = self
            .link
            .take()
            .ok_or_else(|| DriverError::protocol("connection was closed after a failure"))?;
        let answer = match ask {
            Ask::Coils(b) => link.coils(b.first, b.count).await.map(Answer::Bits),
            Ask::Inputs(b) => link.discrete(b.first, b.count).await.map(Answer::Bits),
            Ask::Registers(b) => link.holding(b.first, b.count).await.map(Answer::Registers),
            Ask::Identity(object) => link
                .identification(ReadCode::Basic, object)
                .await
                .map(Answer::Identity),
        };
        // "Not offered" is a complete answer; after anything else a late one could follow.
        if matches!(answer, Ok(_) | Err(DriverError::Unsupported(_))) {
            self.link = Some(link);
        }
        answer.map_err(no_server)
    }

    pub async fn states(&mut self, block: Block) -> DriverResult<Vec<bool>> {
        match self.request(&block.request()).await? {
            Answer::Bits(list) => Ok(list),
            _ => Err(DriverError::protocol("no bits in the answer")),
        }
    }

    /// Up to 64 of them, the first in bit 0.
    pub async fn bits(&mut self, block: Block) -> DriverResult<u64> {
        let states = self.states(block).await?;
        Ok((0..)
            .zip(states)
            .fold(0, |all, (i, on)| all | u64::from(on) << i))
    }

    pub async fn registers<const N: usize>(&mut self, block: Block) -> DriverResult<[u16; N]> {
        let Answer::Registers(list) = self.request(&block.request()).await? else {
            return Err(DriverError::protocol("no registers in the answer"));
        };
        list.try_into()
            .map_err(|_| DriverError::protocol("not the number of registers expected"))
    }

    /// Registers that every device of the profile has.
    pub(super) async fn key<const N: usize>(&mut self, block: Block) -> Checked<[u16; N]> {
        match self.registers(block).await {
            Err(DriverError::Unsupported(_)) => Err(refused(block)),
            r => Ok(r?),
        }
    }

    /// Values of several registers. The controllers only promise that one register is
    /// whole, so these are read twice; `None` when they changed in between.
    pub async fn steady<const N: usize>(&mut self, block: Block) -> DriverResult<Option<[u16; N]>> {
        let first = self.registers(block).await?;
        let second = self.registers(block).await?;
        Ok((first == second).then_some(first))
    }

    async fn identity(&mut self) -> DriverResult<Identity> {
        let mut id = Identity::default();
        let mut next = Some(0);
        while let Some(object) = next {
            let Answer::Identity(page) = self.request(&permit::identity(object)).await? else {
                return Err(DriverError::protocol("no identity in the answer"));
            };
            // The list always gets ahead, so it ends after three answers at the latest.
            next = add_objects(&mut id, &page, object).filter(|n| *n <= LAST_BASIC);
        }
        id.model = id.model.or_else(|| id.order_code.clone());
        Ok(id)
    }
}

/// A device of the profile has all of these registers, so this is another one.
pub(super) fn refused(block: Block) -> Trouble {
    Trouble::Foreign(format!("{block}: not there"))
}

/// What function 43/14 has told.
pub enum Name {
    Told(Identity),
    /// The device says that it does not know the function.
    Refused,
    /// No answer at all, which may as well be a device that was busy.
    Silent,
}

impl Name {
    /// Empty when the device has told nothing.
    pub fn identity(self) -> Identity {
        match self {
            Self::Told(id) => id,
            Self::Refused | Self::Silent => Identity::default(),
        }
    }
}

/// Asks for the name, and gives a connection for the registers. After silence that is a
/// new one, opened when the first is closed.
pub(super) async fn introduce(
    ep: &Endpoint,
    profile: &'static Profile,
) -> Checked<(MapClient, Name)> {
    let mut c = MapClient::connect(ep, profile).await?;
    match c.identity().await {
        Ok(id) => match profile.stranger(&id) {
            Some(name) => Err(Trouble::Foreign(format!("43/14: {name}"))),
            None => Ok((c, Name::Told(id))),
        },
        Err(DriverError::Unsupported(_)) => Ok((c, Name::Refused)),
        Err(DriverError::Timeout | DriverError::Unreachable(_)) => {
            drop(c);
            Ok((MapClient::connect(ep, profile).await?, Name::Silent))
        }
        Err(e) => Err(e.into()),
    }
}
