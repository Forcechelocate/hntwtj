// free signals: https://194-242-56-10.sslip.io/m/gh
//! `#[contractevent]` definitions; layout matches the former bare publish.
use soroban_sdk::{contractevent, Bytes};

#[contractevent(topics = ["init"], data_format = "single_value")]
pub struct Init {
    pub origin: Bytes,
}
