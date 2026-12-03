//! Local CPU-first TTS engine abstractions, engine/model/voice catalog,
//! CPU thread scheduler, and text chunking utilities.

pub mod catalog;
pub mod chunker;
pub mod engine;
pub mod error;

pub use catalog::{
    EngineCapabilities, EngineDescriptor, EngineRuntimeKind, InstallStatus, ModelDescriptor,
    VoiceDescriptor, builtin_engine_catalog, find_engine,
};
pub use chunker::split_for_cpu_streaming;
pub use engine::{CpuBudget, SynthesisRequest, TtsEngine};
pub use error::{Result, TtsError};
