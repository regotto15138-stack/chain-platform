use crate::tables::account::Account;

pub struct StateBatch {
    pub writes: Vec<(Vec<u8>, Vec<u8>)>,
}

impl StateBatch {
    pub fn new() -> Self {
        Self { writes: Vec::new() }
    }

    pub fn put(&mut self, key: Vec<u8>, value: Vec<u8>) {
        self.writes.push((key, value));
    }
}

pub struct StateDiff {

    pub address:[u8;32],

    pub before:Account,

    pub after:Account,
}

pub struct ExecutionResult {

    pub slot:u64,

    pub transitions:
        Vec<StateTransition>,
}