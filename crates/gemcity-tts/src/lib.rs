pub mod catalog;
pub mod chunker;
pub mod engine;
pub mod engines;
pub mod error;
pub mod installer;
pub mod manager;
pub mod sidecar;
pub mod uv_runtime;

pub use catalog::{
    EngineCapabilities, EngineDescriptor, EngineRuntimeKind, InstallStatus, ModelDescriptor,
    VoiceDescriptor, builtin_engine_catalog, find_engine,
};
pub use chunker::split_for_cpu_streaming;
pub use engine::{CpuBudget, SynthesisRequest, TtsEngine};
pub use engines::{ChatterboxNanoEngine, KokoroEngine, PhononEngine, PocketTtsEngine};
pub use error::{Result, TtsError};
pub use installer::{
    DownloadFileSpec, detect_install_status, disk_usage_mb, engine_dir, ensure_onnxruntime_dylib,
    find_existing_ort_dylib, install_engine_with_progress, required_files_for_engine,
    uninstall_engine,
};
pub use manager::TtsManager;
