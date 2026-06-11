use anyhow::Result;

pub trait KvEngine: Send + Sync {

    fn get(&self, cf: &str, key: &[u8]) -> Result<Option<Vec<u8>>>;

    fn put(
        &self,
        cf: &str,
        key: &[u8],
        value: &[u8],
    ) -> Result<()>;

    fn delete(
        &self,
        cf: &str,
        key: &[u8],
    ) -> Result<()>;
}