use std::path::PathBuf;
use thiserror::Error;

/// Unified error type for `gemcity-core` operations.
#[derive(Debug, Error)]
pub enum CoreError {
    #[error("I/O error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("path escapes vault root: {0}")]
    PathOutsideVault(PathBuf),

    #[error("entry already exists: {0}")]
    AlreadyExists(PathBuf),

    #[error("entry not found: {0}")]
    NotFound(PathBuf),

    #[error("invalid name: {0}")]
    InvalidName(String),

    #[error("failed to serialize or parse JSON: {0}")]
    Json(#[from] serde_json::Error),

    #[error("failed to serialize TOML settings: {0}")]
    TomlSerialize(#[from] toml::ser::Error),

    #[error("failed to parse TOML settings: {0}")]
    TomlDeserialize(#[from] toml::de::Error),
}

pub type Result<T> = std::result::Result<T, CoreError>;
