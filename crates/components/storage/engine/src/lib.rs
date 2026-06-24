pub mod engine;
pub mod storage_component;
mod tables;
mod mvcc;
mod fork;
mod constants;
mod commit_pipeline;
mod batch;

#[cfg(test)]
mod tests {
    use dnp_common::utils::codec::encode;
    use dnp_common::utils::key_pair::generate_key_pair;
    use crate::engine::StorageEngine;
    use crate::mvcc::mvcc_store::MvccStore;
    use crate::tables::account::Account;
    use crate::tables::account_store::AccountStore;
    use crate::tables::bank::Bank;

    #[test]
    fn test_engine() {
        StorageEngine::open("test_engine").unwrap();
    }

    #[test]
    fn test_store_account_store_put() {
        let engine = StorageEngine::open("test_engine").unwrap();
        let acct_store = AccountStore::new(&engine);
        acct_store.put([1u8; 32], &Account {
            balance: 1,
            nonce: 1,
            code_hash: [1u8; 32],
            data: encode(&"tttttt".to_owned()),
        }).unwrap();
    }

    #[test]
    fn test_store_account_store_get() {
        let engine = StorageEngine::open("test_engine").unwrap();
        let acct_store = AccountStore::new(&engine);
        let account = acct_store.get([1u8; 32]).unwrap().unwrap();
        println!("{:?}", account);
        assert_eq!(account.balance, 1);
    }

    #[test]
    fn test_mvcc() {
        let engine = StorageEngine::open("test_engine").unwrap();
        let mvcc_store = MvccStore::new(&engine);
        let pair = generate_key_pair();
        mvcc_store.put_account(pair.public_key, 0, &Account {
            balance: 1,
            nonce: 1,
            code_hash: [1u8; 32],
            data: encode(&"tttttt".to_owned()),
        }).unwrap();
        let result = mvcc_store.get_account(pair.public_key, 0);
        println!("{:?}", result);
    }

    #[test]
    fn test_bank() {
        let engine = StorageEngine::open("test_engine").unwrap();
        let mvcc_store = MvccStore::new(&engine);
        let bank = Bank::new(1);
        let pair = generate_key_pair();
        bank.store_account(&mvcc_store, pair.public_key, &Account {
            balance: 1,
            nonce: 1,
            code_hash: [1u8; 32],
            data: encode(&"tttttt".to_owned()),
        }).unwrap();
        let result = mvcc_store.get_account(pair.public_key, 0);
        println!("{:?}", result);
    }
}