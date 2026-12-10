use crate::peers::configurator::types::PeerMisconfigurationError;
use leptos::prelude::*;
use opendut_lea_components::{NON_BREAKING_SPACE, UserInputValue};
use opendut_model::util::net::{
    CanSamplePoint, NetworkInterfaceConfiguration, NetworkInterfaceDescriptor, NetworkInterfaceId,
    NetworkInterfaceName,
};

#[derive(Clone, Debug)]
pub struct UserPeerNetwork {
    pub network_interfaces: Vec<RwSignal<UserNetworkInterface>>,
    pub bridge_name: UserInputValue,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterfaceKind {
    Ethernet,
    Can,
    Vcan,
}

impl InterfaceKind {
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Ethernet => "Ethernet",
            Self::Can => "CAN",
            Self::Vcan => "VCAN",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserNetworkInterface {
    pub id: NetworkInterfaceId,
    pub name: UserInputValue,
    pub kind: InterfaceKind,
    pub bitrate: UserInputValue,
    pub sample_point: UserInputValue,
    pub fd: bool,
    pub data_bitrate: UserInputValue,
    pub data_sample_point: UserInputValue,
}

impl Default for UserNetworkInterface {
    fn default() -> Self {
        Self {
            id: NetworkInterfaceId::random(),
            name: UserInputValue::Left(String::from(NON_BREAKING_SPACE)),
            kind: InterfaceKind::Ethernet,
            bitrate: UserInputValue::Right("500".into()),
            sample_point: UserInputValue::Right("0.7".into()),
            fd: false,
            data_bitrate: UserInputValue::Right("2000".into()),
            data_sample_point: UserInputValue::Right("0.7".into()),
        }
    }
}

impl UserNetworkInterface {
    pub fn is_valid(&self) -> bool {
        NetworkInterfaceDescriptor::try_from(self.clone()).is_ok()
    }
}

pub fn parse_bitrate(input: &str) -> Result<u32, PeerMisconfigurationError> {
    input
        .parse::<u32>()
        .ok()
        .and_then(|value| value.checked_mul(1000))
        .ok_or(PeerMisconfigurationError::InvalidPeerNetwork)
}

pub fn parse_sample_point(input: &str) -> Result<CanSamplePoint, PeerMisconfigurationError> {
    let value = input
        .parse::<f32>()
        .map_err(|_| PeerMisconfigurationError::InvalidPeerNetwork)?;
    if !(0.0..1.0).contains(&value) {
        return Err(PeerMisconfigurationError::InvalidPeerNetwork);
    }
    CanSamplePoint::try_from(value).map_err(|_| PeerMisconfigurationError::InvalidPeerNetwork)
}

fn valid_input(input: UserInputValue) -> Result<String, PeerMisconfigurationError> {
    match input {
        UserInputValue::Right(value) => Ok(value),
        _ => Err(PeerMisconfigurationError::InvalidPeerNetwork),
    }
}

impl From<NetworkInterfaceDescriptor> for UserNetworkInterface {
    fn from(interface: NetworkInterfaceDescriptor) -> Self {
        let mut result = Self {
            id: interface.id,
            name: UserInputValue::Right(interface.name.name()),
            ..Default::default()
        };
        result.kind = match interface.configuration {
            NetworkInterfaceConfiguration::Ethernet => InterfaceKind::Ethernet,
            NetworkInterfaceConfiguration::Vcan => InterfaceKind::Vcan,
            NetworkInterfaceConfiguration::Can {
                bitrate,
                sample_point,
                fd,
                data_bitrate,
                data_sample_point,
            } => {
                result.bitrate = UserInputValue::Right((f64::from(bitrate) / 1000.0).to_string());
                result.sample_point = UserInputValue::Right(sample_point.to_string());
                result.fd = fd;
                result.data_bitrate =
                    UserInputValue::Right((f64::from(data_bitrate) / 1000.0).to_string());
                result.data_sample_point = UserInputValue::Right(data_sample_point.to_string());
                InterfaceKind::Can
            }
        };
        result
    }
}

impl TryFrom<UserNetworkInterface> for NetworkInterfaceDescriptor {
    type Error = PeerMisconfigurationError;

    fn try_from(input: UserNetworkInterface) -> Result<Self, Self::Error> {
        let name = valid_input(input.name)?;
        let name = NetworkInterfaceName::try_from(name.trim())
            .map_err(|_| PeerMisconfigurationError::InvalidPeerNetwork)?;
        let configuration = match input.kind {
            InterfaceKind::Ethernet => NetworkInterfaceConfiguration::Ethernet,
            InterfaceKind::Vcan => NetworkInterfaceConfiguration::Vcan,
            InterfaceKind::Can => {
                let bitrate = parse_bitrate(&valid_input(input.bitrate)?)?;
                let sample_point = parse_sample_point(&valid_input(input.sample_point)?)?;
                let (data_bitrate, data_sample_point) = if input.fd {
                    (
                        parse_bitrate(&valid_input(input.data_bitrate)?)?,
                        parse_sample_point(&valid_input(input.data_sample_point)?)?,
                    )
                } else {
                    (
                        valid_input(input.data_bitrate)
                            .and_then(|value| parse_bitrate(&value))
                            .or_else(|_| parse_bitrate("2000"))?,
                        valid_input(input.data_sample_point)
                            .and_then(|value| parse_sample_point(&value))
                            .or_else(|_| parse_sample_point("0.7"))?,
                    )
                };
                NetworkInterfaceConfiguration::Can {
                    bitrate,
                    sample_point,
                    fd: input.fd,
                    data_bitrate,
                    data_sample_point,
                }
            }
        };
        Ok(Self {
            id: input.id,
            name,
            configuration,
        })
    }
}
