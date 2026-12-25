use std::io;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ZapError {
    #[error("HTTP error: {0}")]
    HTTPError(#[from] reqwest::Error),

    #[error("Header tidak valid, formatnya Nama: Nilai. Yang tertulis: {0}")]
    InvalidHeader(String),

    #[error("Body response gagal dibaca: {0}")]
    ReadBody(reqwest::Error),

    #[error("{{{{{name}}}}} tidak ada di environment {environment}, request tidak dikirim")]
    UnknownVariable { name: String, environment: String },

    #[error("{{{{{0}}}}} butuh environment, request tidak dikirim")]
    EnvironmentNotSelected(String),

    #[error("{part} dengan nilai \"{value}\" belum punya nama, request tidak dikirim")]
    MissingName { part: &'static str, value: String },

    #[error("{0} di Auth masih kosong, request tidak dikirim")]
    EmptyAuth(&'static str),

    // Nilainya sengaja tidak disebut, karena ini rahasia.
    #[error("Token di Auth berisi karakter yang tidak boleh ada di header, request tidak dikirim")]
    InvalidToken,

    #[error("URL masih kosong, request tidak dikirim")]
    EmptyUrl,

    #[error("URL tidak valid, request tidak dikirim: {0}")]
    InvalidUrl(String),

    #[error("Method tidak dikenali: {0}")]
    UnknownMethod(String),

    #[error("Nama masih kosong")]
    EmptyName,

    #[error("Nama sudah dipakai")]
    NameTaken,

    #[error("Request {0} sudah tidak ada di file koleksi")]
    RequestNotFound(String),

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

    #[error("Pasang {0} dulu untuk menyalin")]
    ClipboardToolMissing(&'static str),

    #[error("Gagal menyalin, sesi ini tidak punya Wayland atau X11")]
    ClipboardUnavailable,

    #[error("Gagal menyalin lewat {tool}: {source}")]
    Clipboard {
        tool: &'static str,
        source: io::Error,
    },
}
