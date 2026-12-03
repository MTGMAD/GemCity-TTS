use async_trait::async_trait;
use gemcity_audio::PcmAudio;
use gemcity_core::CpuProfile;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::catalog::{EngineDescriptor, InstallStatus, VoiceDescriptor};
use crate::error::Result;

/// Explicit CPU execution budget passed to every engine (native or sidecar).
///
/// Guarantees that ONNX Runtime, `ptts`, and `PyTorch` CPU workers obey the user's
/// CPU thread limits (`OMP_NUM_THREADS`, `MKL_NUM_THREADS`, `TORCH_NUM_THREADS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CpuBudget {
    pub worker_threads: usize,
    pub total_logical_cores: usize,
}

impl CpuBudget {
    pub fn from_profile(profile: CpuProfile, override_threads: Option<usize>) -> Self {
        let total = std::thread::available_parallelism().map_or(4, std::num::NonZeroUsize::get);
        let worker_threads = match override_threads {
            Some(n) => n.clamp(1, total),
            None => profile.compute_threads(total),
        };
        Self {
            worker_threads,
            total_logical_cores: total,
        }
    }
}

/// Request payload sent to any `TtsEngine` implementation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SynthesisRequest {
    pub text: String,
    pub model_id: String,
    pub voice_id: String,
    pub speed: f32,
    pub exaggeration: Option<f32>,
    pub reference_audio_path: Option<PathBuf>,
    pub language: Option<String>,
    pub cpu_budget: CpuBudget,
}

/// Unified asynchronous trait implemented by every local CPU TTS engine.
#[async_trait]
pub trait TtsEngine: Send + Sync {
    fn descriptor(&self) -> EngineDescriptor;

    async fn install_status(&self) -> InstallStatus;

    async fn available_voices(&self) -> Result<Vec<VoiceDescriptor>>;

    /// Synthesizes the request into PCM f32 audio on CPU.
    async fn synthesize(&self, request: SynthesisRequest) -> Result<PcmAudio>;
}
