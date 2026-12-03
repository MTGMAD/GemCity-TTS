use async_trait::async_trait;
use gemcity_audio::PcmAudio;
use ptts::checkpoint::{Checkpoint, ResolveOptions};
use ptts::preprocess::Lang;
use ptts::synth::{DeviceKind, Quant, SpeechOptions, Synth};
use ptts::voice_catalog::{DEFAULT_VOICE_CATALOG, VoiceCatalog};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::catalog::{EngineDescriptor, InstallStatus, VoiceDescriptor, find_engine};
use crate::chunker::split_for_cpu_streaming;
use crate::engine::{SynthesisRequest, TtsEngine};
use crate::error::{Result, TtsError};
use crate::installer::{detect_install_status, engine_dir};

/// Native Rust CPU implementation of **Phonon 31M (Gradium)** using the official `ptts` crate.
///
/// Always uses `DeviceKind::Cpu` + `Quant::Q80` (`model.q8.gguf`, ~64 MB) so it runs at ~5x
/// real-time on a single CPU core with zero `PyTorch` or GPU dependencies.
pub struct PhononEngine {
    data_dir: PathBuf,
    synth_cache: Arc<Mutex<Option<Synth>>>,
}

impl std::fmt::Debug for PhononEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PhononEngine")
            .field("data_dir", &self.data_dir)
            .finish_non_exhaustive()
    }
}

impl PhononEngine {
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            data_dir,
            synth_cache: Arc::new(Mutex::new(None)),
        }
    }

    /// Unloads the cached model from memory (e.g. after uninstalling).
    pub async fn unload(&self) {
        let mut guard = self.synth_cache.lock().await;
        *guard = None;
    }

    fn load_synth_blocking(model_dir: &std::path::Path) -> Result<Synth> {
        let checkpoint = Checkpoint::resolve(
            model_dir,
            ResolveOptions {
                quant: Quant::Q80,
                ..ResolveOptions::default()
            },
        )
        .map_err(|e| TtsError::Runtime(format!("Phonon checkpoint load failed: {e}")))?;

        let mut synth = checkpoint
            .builder(Lang::En)
            .device(DeviceKind::Cpu)
            .quant(Quant::Q80)
            .build()
            .map_err(|e| TtsError::Runtime(format!("Phonon CPU engine init failed: {e}")))?;

        checkpoint.register_voices(&mut synth);
        Ok(synth)
    }
}

#[async_trait]
impl TtsEngine for PhononEngine {
    fn descriptor(&self) -> EngineDescriptor {
        find_engine("phonon-31m").expect("phonon-31m in builtin catalog")
    }

    async fn install_status(&self) -> InstallStatus {
        detect_install_status(&self.data_dir, "phonon-31m")
    }

    async fn available_voices(&self) -> Result<Vec<VoiceDescriptor>> {
        Ok(self.descriptor().default_voices)
    }

    async fn synthesize(&self, request: SynthesisRequest) -> Result<PcmAudio> {
        if detect_install_status(&self.data_dir, "phonon-31m") != InstallStatus::Installed {
            return Err(TtsError::EngineNotInstalled("phonon-31m".into()));
        }

        let chunks = split_for_cpu_streaming(&request.text, 360);
        if chunks.is_empty() {
            return Err(TtsError::InvalidRequest("empty text".into()));
        }

        let model_dir = engine_dir(&self.data_dir, "phonon-31m");
        let cache = Arc::clone(&self.synth_cache);
        let voice_id = request.voice_id.clone();

        tokio::task::spawn_blocking(move || {
            let mut guard = cache.blocking_lock();
            if guard.is_none() {
                tracing::info!("Loading Phonon 31M (q8 CPU) from {}", model_dir.display());
                *guard = Some(Self::load_synth_blocking(&model_dir)?);
            }
            let synth = guard
                .as_mut()
                .ok_or_else(|| TtsError::Runtime("Phonon synth missing".into()))?;

            // Register non-default voices on demand from Gradium's public voice catalog
            let effective_voice = if voice_id.is_empty() || voice_id == "default" {
                "default".to_string()
            } else {
                let loaded_voices: Vec<String> = synth
                    .voices()
                    .iter()
                    .map(|v| v.to_lowercase())
                    .collect();
                if loaded_voices.iter().any(|v| v == &voice_id.to_lowercase()) {
                    voice_id.clone()
                } else {
                    match VoiceCatalog::new(DEFAULT_VOICE_CATALOG)
                        .and_then(|cat| cat.register(synth, &voice_id))
                    {
                        Ok(registered) => registered,
                        Err(err) => {
                            tracing::warn!(
                                "Could not fetch Phonon voice `{voice_id}` ({err}); falling back to default"
                            );
                            "default".to_string()
                        }
                    }
                }
            };

            let sample_rate = synth.sample_rate();
            let pause_samples = (sample_rate as f32 * 0.16) as usize;
            let mut all_pcm = Vec::new();
            let opts = SpeechOptions::default().voice(effective_voice);

            for (idx, chunk) in chunks.iter().enumerate() {
                let segment = synth
                    .say_with(chunk, &opts)
                    .map_err(|e| TtsError::Runtime(format!("Phonon synthesis failed: {e}")))?;
                all_pcm.extend_from_slice(&segment);
                if idx + 1 < chunks.len() {
                    all_pcm.resize(all_pcm.len() + pause_samples, 0.0);
                }
            }

            if all_pcm.is_empty() {
                return Err(TtsError::Runtime("Phonon produced empty audio".into()));
            }

            Ok(PcmAudio {
                samples: all_pcm,
                sample_rate,
                channels: 1,
            })
        })
        .await
        .map_err(|e| TtsError::Runtime(format!("Phonon worker join error: {e}")))?
    }
}
