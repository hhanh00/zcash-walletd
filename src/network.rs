use zcash_protocol::{
    consensus::{BlockHeight, MainNetwork, NetworkUpgrade, Parameters},
    local_consensus::LocalNetwork,
};

#[derive(Copy, Clone, Debug)]
pub enum Network {
    Main,
    Regtest,
}

impl Parameters for Network {
    fn network_type(&self) -> zcash_protocol::consensus::NetworkType {
        match self {
            Network::Main => MainNetwork.network_type(),
            Network::Regtest => REGTEST.network_type(),
        }
    }

    fn activation_height(
        &self,
        nu: NetworkUpgrade,
    ) -> Option<zcash_protocol::consensus::BlockHeight> {
        match self {
            Network::Main => MainNetwork.activation_height(nu),
            Network::Regtest => REGTEST.activation_height(nu),
        }
    }
}

pub const REGTEST: LocalNetwork =
    match LocalNetwork::new(&[(NetworkUpgrade::Nu6_3, BlockHeight::from_u32(1))]) {
        Ok(network) => network,
        Err(_) => panic!("invalid regtest upgrade schedule"),
    };
