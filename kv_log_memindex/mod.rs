use crate::error::Result;
///!
///! KVLogMemIndex
///! In memory index that stores the location of key-value store entries
///  inside a KVLogStore for efficient retrieval.
///!
use crate::kv_log_datastore::KVLogDataStore;

pub struct KVLogMemIndex {}

impl KVLogMemIndex {
    pub fn load_from_store(store: &KVLogDataStore) -> Result<Self> {
        Ok(Self {})
    }
}
