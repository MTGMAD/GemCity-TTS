use std::path::PathBuf;
use thiserror::Error;

/// Unified error type for `gemcity-audio`.
#[derive(Debug, Error)]
pub enum AudioError {
    #[error("I/O error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("audio encoding failed: {0}")]
    Encode(String),

    #[error("ID3 metadata error: {0}")]
    Metadata(String),

    #[error("audio playback error: {0}")]
    Playback(String),
}

pub type Result<T> = std::result::Result<T, AudioError>;
