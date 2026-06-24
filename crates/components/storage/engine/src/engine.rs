use anyhow::Result;
use rocksdb::checkpoint::Checkpoint;
use rocksdb::{ColumnFamilyDescriptor, DB, Options};
use crate::constants::{CF_ACCOUNTS, CF_BLOCKS};

pub struct StorageEngine {
    pub db: DB,
}

impl StorageEngine {
    
    pub fn open(path: &str) -> Result<Self> {
        let mut opts = Options::default();

        opts.create_if_missing(true);

        opts.create_missing_column_families(true);

        let cfs = vec![
            ColumnFamilyDescriptor::new(CF_ACCOUNTS, Options::default()),
            ColumnFamilyDescriptor::new(CF_BLOCKS, Options::default()),
            ColumnFamilyDescriptor::new("transactions", Options::default()),
        ];

        let db = DB::open_cf_descriptors(&opts, path, cfs)?;

        Ok(Self { db })
    }

    pub fn create_checkpoint(&self, slot: u64) -> Result<()> {
        let checkpoint = Checkpoint::new(&self.db)?;
        
        checkpoint.create_checkpoint(format!("./snapshot/{}", slot))?;

        Ok(())
    }
}
