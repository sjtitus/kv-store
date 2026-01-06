mod datarecord;
mod header;

use self::datarecord::{DataRecord, DataRecordType};
use self::header::StoreHeader;

use crate::error::{KVLogError, Result};
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

use log::{debug, error, info, warn};

///!_______________________________________________________________________________________________
///! KVLogDataStore
///! Key-value data store implemented as an append-only file on-disk.
///!_______________________________________________________________________________________________

pub struct KVLogDataStore {
    file: File,
}

impl KVLogDataStore {
    /// open the data store file, creating if necessary
    /// Returns the initialized store
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();

        let file = match File::open(path) {
            Ok(mut ro) => {
                // File exists: validate header, then open append
                debug!(
                    "KVLogDataStore: store {} exists, validating header",
                    path.to_string_lossy()
                );
                ro.seek(SeekFrom::Start(0))?;
                let header = StoreHeader::read_from_file(&mut ro)?;
                debug!("KVLogDataStore: store header: {:?}", header);
                drop(ro);
                OpenOptions::new().append(true).read(true).open(path)?
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                // File DNE: create it + write header
                debug!(
                    "KVLogDataStore: store {} not present, writing header",
                    path.to_string_lossy()
                );
                let mut f = OpenOptions::new()
                    .create_new(true)
                    .append(true)
                    .read(true)
                    .open(path)?;
                let header = StoreHeader::new();
                header.write_to_file(&mut f)?;
                debug!("KVLogDataStore: open: header = {:?}", header);
                // guarantee header written to disk
                f.sync_all()?;
                f
            }
            // File exists but could not be opened: bail
            Err(e) => return Err(e.into()),
        };
        Ok(Self { file })
    }

    /// put (append) a key/value pair into the store
    /// return: the DataRecord that encapsulates the completed operation
    pub fn put(&mut self, key: &[u8], value: &[u8]) -> Result<DataRecord> {
        debug!(
            "KVLogDataStore: put: key={}, val={}",
            String::from_utf8_lossy(key),
            String::from_utf8_lossy(value)
        );
        let mut dr = DataRecord::new_put(key, value);
        dr.write_to_file(&mut self.file)?;
        self.file.write_all(key)?;
        self.file.write_all(value)?;
        self.file.sync_all()?;
        Ok(dr)
    }

    /// delete a key/value pair from the store
    /// (appends a deletion record for the key)
    /// return: the DataRecord that encapsulates the completed operation
    pub fn delete(&mut self, key: &[u8]) -> Result<DataRecord> {
        let mut dr = DataRecord::new_delete(key);
        debug!("KVLogDataStore: delete: record={:?}", dr);
        dr.write_to_file(&mut self.file)?;
        Ok(dr)
    }

    // get the DataRecord at a specified file offset
    pub fn get_datarecord(&mut self, offset: u64) -> Result<DataRecord> {
        self.file.seek(SeekFrom::Start(offset))?;
        let dr = DataRecord::read_from_file(&mut self.file)?;
        debug!("KVLogDataStore: get: record={:?}", dr);
        Ok(dr)
    }

    /// get the value pair corresponding to a specific offset
    pub fn get_value(&mut self, offset: u64) -> Result<Vec<u8>> {
        self.file.seek(SeekFrom::Start(offset))?;
        let dr = DataRecord::read_from_file(&mut self.file)?;
        debug!("KVLogDataStore: get_value: record={:?}", dr);
        // if we have DELETE type, it's a logical error to get the value
        debug_assert_ne!(dr.rec_type, DataRecordType::Put);
        // make it a run-time error as well (could happen if memindex is corrupted on disk)
        if dr.rec_type != DataRecordType::Put {
            return Err(KVLogError::IndexError(format!(
                "get_value called on non-PUT record at offset {}",
                offset
            )));
        }
        // after data record read, file ptr is at start of key
        // --> | KEY | VAL |
        // so to get val, we need to jump over key
        //
        // TODO: enforce key and value size limits: make them crate constants
        // TODO: remove this key dumping, it's only for debug
        let mut kv = vec![0u8; dr.key_size as usize];
        self.file.read_exact(&mut kv)?;
        debug!(
            "KVLogDataStore: get_value: key={}",
            String::from_utf8_lossy(&kv)
        );
        // TODO: uncomment after removing debugging read/dump of key
        // self.file.seek(SeekFrom::Current(dr.key_size as i64))?;
        let mut v = vec![0u8; dr.val_size as usize];
        self.file.read_exact(&mut v)?;
        Ok(v)
    }
}
