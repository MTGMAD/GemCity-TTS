use async_trait::async_trait;
use gemcity_audio::PcmAudio;
use std::path::PathBuf;

use crate::catalog::{EngineDescriptor, InstallStatus, VoiceDescriptor, find_engine};
use crate::chunker::split_for_cpu_streaming;
use crate::engine::{SynthesisRequest, TtsEngine};
use crate::error::{Result, TtsError};
use crate::installer::detect_install_status;
use crate::sidecar::{SidecarSynthParams, SidecarWorker};

/// Managed `uv` CPU `PyTorch` sidecar implementation of **Kyutai Pocket TTS (100M)**.
///
/// Runs strictly on CPU with zero GPU/CUDA requirements, supports preset voices without
/// Hugging Face consent, and supports zero-shot WAV voice cloning when a reference clip
/// (and optional HF token) is provided.
#[derive(Debug)]
pub struct PocketTtsEngine {
    data_dir: PathBuf,
    worker: SidecarWorker,
}

impl PocketTtsEngine {
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            worker: SidecarWorker::new(data_dir.clone(), "pocket-tts"),
            data_dir,
        }
    }

    pub async fn unload(&self) {
        self.worker.unload().await;
    }

    pub async fn synthesize_with_options(
        &self,
        request: SynthesisRequest,
        hf_token: Option<String>,
        idle_unload_mins: u32,
    ) -> Result<PcmAudio> {
        if detect_install_status(&self.data_dir, "pocket-tts") != InstallStatus::Installed {
            return Err(TtsError::EngineNotInstalled("pocket-tts".into()));
        }

        let chunks = split_for_cpu_streaming(&request.text, 340);
        if chunks.is_empty() {
            return Err(TtsError::InvalidRequest("empty text".into()));
        }

        let mut all_samples = Vec::new();
        let mut sample_rate = 24_000u32;

        for (idx, chunk) in chunks.iter().enumerate() {
            let pcm = self
                .worker
                .synthesize(SidecarSynthParams {
                    text: chunk.clone(),
                    voice_id: request.voice_id.clone(),
                    reference_audio_path: request.reference_audio_path.clone(),
                    language: request.language.clone(),
                    exaggeration: None,
                    hf_token: hf_token.clone(),
                    threads: request.cpu_budget.worker_threads.max(1),
                    idle_unload_mins,
                })
                .await?;

            sample_rate = pcm.sample_rate;
            all_samples.extend_from_slice(&pcm.samples);
            if idx + 1 < chunks.len() {
                let pause = (sample_rate as f32 * 0.14) as usize;
                all_samples.resize(all_samples.len() + pause, 0.0);
            }
        }

        Ok(PcmAudio {
            samples: all_samples,
            sample_rate,
            channels: 1,
        })
    }
}

#[async_trait]
impl TtsEngine for PocketTtsEngine {
    fn descriptor(&self) -> EngineDescriptor {
        find_engine("pocket-tts").expect("pocket-tts in builtin catalog")
    }

    async fn install_status(&self) -> InstallStatus {
        detect_install_status(&self.data_dir, "pocket-tts")
    }

    async fn available_voices(&self) -> Result<Vec<VoiceDescriptor>> {
        Ok(self.descriptor().default_voices)
    }

    async fn synthesize(&self, request: SynthesisRequest) -> Result<PcmAudio> {
        self.synthesize_with_options(request, None, 10).await
    }
}
