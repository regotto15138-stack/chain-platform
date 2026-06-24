use crate::mvcc::mvcc_store::MvccStore;
use crate::tables::account::Account;
use anyhow::Result;

/**
运行时状态
**/
pub struct Bank {
    //使用时间间隔作为 version, 防止 fork 场景下版本重复
    pub slot: u64,
}

impl Bank {
    pub fn new(slot: u64) -> Self {
        Self { slot }
    }

    pub fn store_account(
        &self,
        mvcc: &MvccStore,
        address: [u8; 32],
        account: &Account,
    ) -> Result<()> {
        mvcc.put_account(address, self.slot, account)
    }

    pub fn get_account(&self, mvcc: &MvccStore, address: [u8; 32]) -> Option<Account> {
        mvcc.get_account(address, self.slot).unwrap()
    }
}
