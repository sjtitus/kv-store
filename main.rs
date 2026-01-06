///!
///!  kv_store
///!  A key-value datastore implemented in Rust as a language learning exercise.
///!
mod error;
mod kv_log_datastore;
mod kv_log_memindex;
mod kv_log_store;
use log::{debug, error, info, warn};

fn main() -> crate::error::Result<()> {
    env_logger::init();
    debug!("main: opening KVLogDatastore 'test.log'");
    let mut ds = kv_log_datastore::KVLogDataStore::open("test.log")?;
    let k: &[u8] = b"this is the key";
    let v: &[u8] = b"this is the value";
    let dr = ds.put(k, v);
    debug!("main: PUT data record: {:?}", dr);
    Ok(())
}
