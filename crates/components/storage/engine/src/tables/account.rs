use serde::{Deserialize, Serialize};

/**
持久层状态
**/
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Account {
    pub balance: u64,

    pub nonce: u64,

    pub code_hash: [u8; 32],

    pub data: Vec<u8>,
}
