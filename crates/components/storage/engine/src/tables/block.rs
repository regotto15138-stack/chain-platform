use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct Block {
    pub height: u64,

    pub hash: [u8; 32],

    pub parent: [u8; 32],
}
