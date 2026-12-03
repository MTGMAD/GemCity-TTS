//! Local CPU-first TTS engine abstractions, engine/model/voice catalog,
//! one-click installer, native Rust CPU engines (`Phonon 31M` & `Kokoro-82M`),
//! CPU thread scheduler, and text chunking utilities.

pub mod catalog;
pub mod chunker;
pub mod engine;
pub mod engines;
pub mod error;
pub mod installer;
pub mod manager;

pub use catalog::{
    EngineCapabilities, EngineDescriptor, EngineRuntimeKind, InstallStatus, ModelDescriptor,
    VoiceDescriptor, builtin_engine_catalog, find_engine,
};
pub use chunker::split_for_cpu_streaming;
pub use engine::{CpuBudget, SynthesisRequest, TtsEngine};
pub use error::{Result, TtsError};
pub use installer::{detect_install_status, disk_usage_mb, engine_dir};
pub use manager::TtsManager;
