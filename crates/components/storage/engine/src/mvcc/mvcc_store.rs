use crate::batch::transaction::StateBatch;
use crate::constants::CF_ACCOUNTS;
use crate::engine::StorageEngine;
use crate::mvcc::versioned::VersionedKey;
use crate::tables::account::Account;
use anyhow::Result;
use dnp_common::utils::codec::{decode, encode};
use rocksdb::IteratorMode;

pub struct MvccStore<'a> {
    storage: &'a StorageEngine,
}

impl<'a> MvccStore<'a> {
    pub fn new(storage: &'a StorageEngine) -> Self {
        Self { storage }
    }

    pub fn put_account(&self, address: [u8; 32], version: u64, account: &Account) -> Result<()> {
        let cf = self.storage.db.cf_handle(CF_ACCOUNTS).unwrap();

        let key = VersionedKey { address, version }.encode();

        self.storage.db.put_cf(cf, key, encode(account))?;

        Ok(())
    }

    pub fn get_account(&self, address: [u8; 32], version: u64) -> Result<Option<Account>> {
        let cf = self.storage.db.cf_handle(CF_ACCOUNTS).unwrap();

        let seek_key = VersionedKey { address, version }.encode();

        let iter = self.storage.db.iterator_cf(
            cf,
            IteratorMode::From(&seek_key, rocksdb::Direction::Forward),
        );

        for item in iter {
            let (key, value) = item?;

            if &key[0..32] != &address {
                break;
            }

            let account: Account = decode(&value);

            return Ok(Some(account));
        }

        Ok(None)
    }

    pub fn commit_batch(&self, batch: StateBatch) -> Result<()> {
        let mut wb = rocksdb::WriteBatch::default();

        let cf = self.storage.db.cf_handle(CF_ACCOUNTS).unwrap();

        for (k, v) in batch.writes {
            wb.put_cf(cf, k, v);
        }

        self.storage.db.write(wb)?;

        Ok(())
    }
}
