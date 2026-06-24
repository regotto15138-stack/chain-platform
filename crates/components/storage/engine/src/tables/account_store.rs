use anyhow::Result;
use dnp_common::utils::codec::{decode, encode};
use crate::engine::StorageEngine;
use crate::tables::account::Account;

/**
非版本锁 account 持久层操作
**/
pub struct AccountStore<'a> {
    engine: &'a StorageEngine,
}

impl<'a> AccountStore<'a> {
    pub fn new(engine: &'a StorageEngine) -> Self {
        Self { engine }
    }

    pub fn put(&self, address: [u8; 32], account: &Account) -> Result<()> {
        let cf = self.engine.db.cf_handle("accounts").unwrap();

        self.engine.db.put_cf(cf, address, encode(account))?;

        Ok(())
    }

    pub fn get(&self, address: [u8; 32]) -> Result<Option<Account>> {
        let cf = self.engine.db.cf_handle("accounts").unwrap();

        match self.engine.db.get_cf(cf, address)? {
            Some(v) => Ok(Some(decode::<Account>(&v))),
            None => Ok(None),
        }
    }
}
