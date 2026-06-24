use serde::{Deserialize, Serialize};

#[derive(Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct VersionedKey {
    pub address: [u8; 32],

    pub version: u64,
}

impl VersionedKey {
    pub fn encode(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(40);

        buf.extend_from_slice(&self.address);

        let rev = u64::MAX - self.version;

        buf.extend_from_slice(&rev.to_be_bytes());

        buf
    }
}

#[derive(Serialize, Deserialize)]
pub struct VersionedValue<T> {
    pub version: u64,

    pub value: T,
}
