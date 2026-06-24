use serde::{Serialize, de::DeserializeOwned};

pub fn encode<T: Serialize>(data: &T) -> Vec<u8> {
    bincode::serialize(data).unwrap()
}

pub fn decode<T: DeserializeOwned>(data: &[u8]) -> T {
    bincode::deserialize(data).unwrap()
}
