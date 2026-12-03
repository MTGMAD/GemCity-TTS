use thiserror::Error;

/// Unified error type for `gemcity-tts`.
#[derive(Debug, Error)]
pub enum TtsError {
    #[error("engine `{0}` is not installed yet")]
    EngineNotInstalled(String),

    #[error("unknown engine `{0}`")]
    UnknownEngine(String),

    #[error("invalid synthesis request: {0}")]
    InvalidRequest(String),

    #[error("engine runtime error: {0}")]
    Runtime(String),

    #[error("installation failed: {0}")]
    Install(String),

    #[error("synthesis canceled")]
    Canceled,
}

pub type Result<T> = std::result::Result<T, TtsError>;
