use crate::error::{KVLogError, Result};
use std::fs::File;
use std::io::{Read, Seek, Write};

/// DataRecordType
///   Put: add/update a key/value pair
///   Delete: remove an existing key/value pair
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum DataRecordType {
    #[default]
    Put,
    Delete,
}

///
/// DataRecord
/// Record used to delineate store file entries. Store file layout is a
/// series of (DataRecord, key bytes, val bytes), ...
///
///     -----------------------------
///     |  DataRecord 1 (e.g. Put)  |
///     -----------------------------
///     |         KEY BYTES         |
///     -----------------------------
///     |  VAL BYTES (can be empty) |
///     -----------------------------
///     |  DataRecord 2 (e.g. Put)  |
///     -----------------------------
///     |         KEY BYTES         |
///     -----------------------------
///     |  VAL BYTES (can be empty) |
///     -----------------------------
///     |  DataRecord 3 (e.g. Del)  |
///     -----------------------------
///     |           ...             |
///     -----------------------------
///
/// Note: key is never empty, but for a Delete record, value will
/// be empty.
///
/// Note: updates will append and invalidate earlier entries, which
/// will be garbage collected appropriately on load (compaction).
///
#[derive(Debug, Clone, Copy, Default)]
pub struct DataRecord {
    pub rec_type: DataRecordType,
    pub key_size: u64,
    pub val_size: u64,
    pub offset: Option<u64>,
}

impl DataRecord {
    /// Constructor for PUT
    pub fn new_put(key: &[u8], value: &[u8]) -> Self {
        Self {
            rec_type: DataRecordType::Put,
            key_size: key.len() as u64,
            val_size: value.len() as u64,
            offset: None,
        }
    }

    /// Constructor for DELETE
    pub fn new_delete(key: &[u8]) -> Self {
        Self {
            rec_type: DataRecordType::Delete,
            key_size: key.len() as u64,
            val_size: 0,
            offset: None,
        }
    }

    /// write (append) a datarecord to an open file
    pub fn write_to_file(&mut self, f: &mut File) -> Result<()> {
        // note: keep track of record offset
        self.offset = Some(f.stream_position()?);
        f.write_all(&[self.rec_type as u8])?;
        f.write_all(&self.key_size.to_le_bytes())?;
        f.write_all(&self.val_size.to_le_bytes())?;
        f.flush()?;
        Ok(())
    }
    /// read a datarecord from an open file
    pub fn read_from_file(f: &mut File) -> Result<DataRecord> {
        // Capture current file offset
        let offset = f.stream_position()?;

        // Read record type (1 byte)
        let mut rec_type_buf = [0u8; 1];
        f.read_exact(&mut rec_type_buf)?;
        let rec_type = match rec_type_buf[0] {
            0 => DataRecordType::Put,
            1 => DataRecordType::Delete,
            _ => {
                return Err(KVLogError::CorruptLog(format!(
                    "Invalid record type at offset {}",
                    offset
                )));
            }
        };
        // Read key_size (8 bytes)
        let mut buf = [0u8; 8];
        f.read_exact(&mut buf)?;
        let key_size = u64::from_le_bytes(buf);

        // Read val_size (8 bytes)
        f.read_exact(&mut buf)?;
        let val_size = u64::from_le_bytes(buf);

        Ok(DataRecord {
            rec_type,
            key_size,
            val_size,
            offset: Some(offset),
        })
    }
}
