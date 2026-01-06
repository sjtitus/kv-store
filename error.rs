///!
///! Errors produced by the KV log system.
///!
use thiserror::Error;

#[derive(Debug, Error)]
pub enum KVLogError {
    #[error("I/O error")]
    Io(#[from] std::io::Error),

    #[error("corrupt log: {0}")]
    CorruptLog(String),

    #[error("index error: {0}")]
    IndexError(String),

    #[error("invalid store file: bad header")]
    BadHeader,
}

/// Crate-wide Result type.
pub type Result<T> = std::result::Result<T, KVLogError>;
