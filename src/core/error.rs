use std::io;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ZapError {
    #[error("HTTP error: {0}")]
    HTTPError(#[from] reqwest::Error),

    #[error("Invalid header format (expected Key: Value): {0}")]
    InvalidHeader(String),

    #[error("Method tidak dikenali: {0}")]
    UnknownMethod(String),

    #[error("Folder home tidak ditemukan. Isi ZAP_HOME dengan folder data Zap.")]
    HomeNotFound,

    #[error("File {path} tidak bisa dibaca: {source}")]
    ReadFile { path: PathBuf, source: io::Error },

    #[error("File {path} rusak, isinya tidak diubah: {source}")]
    CorruptFile {
        path: PathBuf,
        source: serde_json::Error,
    },

    #[error("File {path} gagal ditulis: {source}")]
    WriteFile { path: PathBuf, source: io::Error },
}
