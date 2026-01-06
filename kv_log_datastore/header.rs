use crate::error::{KVLogError, Result};

use crc32fast::Hasher;
use std::fmt;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAGIC: &[u8; 6] = b"KVLOG\0";
pub const CURRENT_VERSION: u16 = 1;
pub const ENDIAN_MARKER: u32 = 0x0102_0304;
const HEADER_LEN: usize = 64;
const CRC_POS: usize = HEADER_LEN - 4;

/// Datastore header
#[derive(Clone, Copy)]
pub struct StoreHeader {
    pub version: u16,
    pub flags: u32,
    pub endian: u32,
    pub created_at: u64,
}

impl fmt::Display for StoreHeader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "StoreHeader(version={}, created_at={})",
            self.version, self.created_at
        )
    }
}

impl fmt::Debug for StoreHeader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StoreHeader")
            .field("version", &self.version)
            .field("flags", &self.flags)
            .field("endian", &format_args!("{:#010x}", self.endian))
            .field("created_at", &self.created_at)
            .finish()
    }
}

impl StoreHeader {
    pub fn new() -> Self {
        let created_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        Self {
            version: CURRENT_VERSION,
            flags: 0,
            endian: ENDIAN_MARKER,
            created_at,
        }
    }

    /// Write the header to start of file
    pub fn write_to_file(&self, f: &mut File) -> Result<()> {
        f.seek(SeekFrom::Start(0))?;
        let mut buf = [0u8; HEADER_LEN];
        // Layout:
        // [0..6)   : MAGIC
        // [6..8)   : version (u16, LE)
        // [8..12)  : flags   (u32, LE)
        // [12..16) : endian  (u32, LE)
        // [16..24) : created (u64, LE)
        // [24..60) : reserved/padding (zeros)
        // [60..64) : crc32 over [0..60)
        // Magic
        buf[0..MAGIC.len()].copy_from_slice(MAGIC);
        // version
        buf[6..8].copy_from_slice(&self.version.to_le_bytes());
        // flags
        buf[8..12].copy_from_slice(&self.flags.to_le_bytes());
        // endian marker
        buf[12..16].copy_from_slice(&self.endian.to_le_bytes());
        // created_at
        buf[16..24].copy_from_slice(&self.created_at.to_le_bytes());
        // reserved bytes [24..60) already zeroed by array init
        // CRC32 over [0..60)
        let crc = crc32(&buf[..CRC_POS]);
        buf[CRC_POS..HEADER_LEN].copy_from_slice(&crc.to_le_bytes());
        // write everything
        f.write_all(&buf)?;
        Ok(())
    }

    /// Read and validate a header from offset 0.
    pub fn read_from_file(f: &mut File) -> Result<Self> {
        f.seek(SeekFrom::Start(0))?;
        // Read in entire header
        let mut buf = [0u8; HEADER_LEN];
        f.read_exact(&mut buf)?;
        // Magic
        if &buf[0..MAGIC.len()] != MAGIC {
            return Err(KVLogError::BadHeader);
        }
        // CRC
        let stored_crc = u32::from_le_bytes(
            buf[CRC_POS..HEADER_LEN]
                .try_into()
                .map_err(|_| KVLogError::BadHeader)?,
        );
        let calc_crc = crc32(&buf[..CRC_POS]);
        if stored_crc != calc_crc {
            return Err(KVLogError::BadHeader);
        }
        // Decode fields
        let version = u16::from_le_bytes(buf[6..8].try_into().map_err(|_| KVLogError::BadHeader)?);
        let flags = u32::from_le_bytes(buf[8..12].try_into().map_err(|_| KVLogError::BadHeader)?);
        let endian = u32::from_le_bytes(buf[12..16].try_into().map_err(|_| KVLogError::BadHeader)?);
        let created =
            u64::from_le_bytes(buf[16..24].try_into().map_err(|_| KVLogError::BadHeader)?);
        // Endian check
        if endian != ENDIAN_MARKER {
            return Err(KVLogError::BadHeader);
        }
        // Version: allow older/equal, reject newer
        if version > CURRENT_VERSION {
            return Err(KVLogError::BadHeader);
        }
        // Return the header we successfully read
        Ok(Self {
            version,
            flags,
            endian,
            created_at: created,
        })
    }
}

#[inline]
fn crc32(bytes: &[u8]) -> u32 {
    let mut hasher = Hasher::new();
    hasher.update(bytes);
    hasher.finalize()
}
