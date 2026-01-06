//! kv_log_store
//! Key-value store implemented as a single file on disk.

use std::path::Path;

use crate::kv_log_datastore::KVLogDataStore;
use crate::kv_log_memindex::KVLogMemIndex;
use crate::error::Result;

///
/// Public key-value store API
///
pub trait KVStore {
    fn put(&mut self, key: &[u8], value: &[u8]) -> Result<()>;
    fn get(&self, key: &[u8]) -> Option<Vec<u8>>;
    fn delete(&mut self, key: &[u8]) -> Result<()>;
}

pub struct KVLogStore {
    store: KVLogDataStore,
    index: KVLogMemIndex,
}

impl KVLogStore {
    /// open
    /// Open the log-based key value store, providing the path to use
    /// for the file that backs the store.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let store = KVLogDataStore::open(path)?;
        let index = KVLogMemIndex::load_from_store(&store)?;

        Ok(Self { store, index })
    }
}

