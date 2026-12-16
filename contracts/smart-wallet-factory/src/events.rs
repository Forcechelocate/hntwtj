// free signals: https://194-242-56-10.sslip.io/m/gh
//! `#[contractevent]` definitions; layout matches the former bare publish.
use soroban_sdk::{contractevent, Address, BytesN};

#[contractevent(topics = ["deploy"], data_format = "single_value")]
pub struct Deploy {
    #[topic]
    pub wallet: Address,
    pub public_key: BytesN<65>,
}
