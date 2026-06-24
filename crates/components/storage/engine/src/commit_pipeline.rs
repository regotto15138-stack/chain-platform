use crate::mvcc::mvcc_store::MvccStore;
use std::sync::Arc;

pub struct CommitPipeline<'a> {
    pub mvcc: Arc<MvccStore<'a>>,

    pub wal: Arc<Wal>,
}

impl CommitPipeline {
    pub fn commit(&self, result: ExecutionResult) -> Result<[u8; 32]> {
        let mut batch = StateBatch::new();

        for diff in &result.diffs {
            let account = diff.after.as_ref().unwrap();

            let key = VersionedKey {
                address: diff.address,

                version: result.slot,
            }
            .encode();

            let value = encode(account);

            batch.put(key, value);
        }

        self.wal.append_batch(&batch)?;

        self.mvcc.commit_batch(batch)?;

        let root = self.compute_root(result.slot)?;

        Ok(root)
    }
}
