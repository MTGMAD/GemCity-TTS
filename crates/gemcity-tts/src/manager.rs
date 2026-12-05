use gemcity_audio::PcmAudio;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::catalog::{InstallStatus, builtin_engine_catalog};
use crate::engine::{SynthesisRequest, TtsEngine};
use crate::engines::{ChatterboxNanoEngine, KokoroEngine, PhononEngine, PocketTtsEngine};
use crate::error::{Result, TtsError};
use crate::installer::{
    detect_install_status, disk_usage_mb, install_engine_with_progress, uninstall_engine,
};

/// Central thread-safe manager coordinating one-click engine installation, caching,
/// unloading, and CPU synthesis across all 4 supported local TTS engines.
#[derive(Clone, Debug)]
pub struct TtsManager {
    data_dir: PathBuf,
    phonon: Arc<PhononEngine>,
    kokoro: Arc<KokoroEngine>,
    pocket: Arc<PocketTtsEngine>,
    chatterbox: Arc<ChatterboxNanoEngine>,
}

impl TtsManager {
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            phonon: Arc::new(PhononEngine::new(data_dir.clone())),
            kokoro: Arc::new(KokoroEngine::new(data_dir.clone())),
            pocket: Arc::new(PocketTtsEngine::new(data_dir.clone())),
            chatterbox: Arc::new(ChatterboxNanoEngine::new(data_dir.clone())),
            data_dir,
        }
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    /// Scans local disk to detect installation status of all 4 catalog engines.
    pub fn detect_all_statuses(&self) -> BTreeMap<String, InstallStatus> {
        let mut out = BTreeMap::new();
        for engine in builtin_engine_catalog() {
            out.insert(
                engine.id.clone(),
                detect_install_status(&self.data_dir, &engine.id),
            );
        }
        out
    }

    /// Returns installed disk usage in MB for each engine.
    pub fn detect_all_disk_usage_mb(&self) -> BTreeMap<String, u64> {
        let mut out = BTreeMap::new();
        for engine in builtin_engine_catalog() {
            out.insert(engine.id.clone(), disk_usage_mb(&self.data_dir, &engine.id));
        }
        out
    }

    pub fn is_installed(&self, engine_id: &str) -> bool {
        detect_install_status(&self.data_dir, engine_id) == InstallStatus::Installed
    }

    /// Runs a one-click CPU-first installation with streaming progress updates.
    pub async fn install_engine<F>(
        &self,
        engine_id: &str,
        hf_token: Option<&str>,
        on_progress: F,
    ) -> Result<()>
    where
        F: Fn(String, u8) + Send + Sync,
    {
        install_engine_with_progress(&self.data_dir, engine_id, hf_token, on_progress).await
    }

    /// Unloads any cached model weights or sidecar processes and removes downloaded files.
    pub async fn uninstall_engine(&self, engine_id: &str) -> Result<()> {
        match engine_id {
            "phonon-31m" => self.phonon.unload().await,
            "kokoro-82m" => self.kokoro.unload().await,
            "pocket-tts" => self.pocket.unload().await,
            "chatterbox-nano" => self.chatterbox.unload().await,
            _ => {}
        }
        uninstall_engine(&self.data_dir, engine_id)
    }

    /// Synthesizes text on CPU using the requested installed engine.
    pub async fn synthesize(
        &self,
        engine_id: &str,
        request: SynthesisRequest,
        hf_token: Option<String>,
        idle_unload_mins: u32,
    ) -> Result<PcmAudio> {
        match engine_id {
            "phonon-31m" => self.phonon.synthesize(request).await,
            "kokoro-82m" => self.kokoro.synthesize(request).await,
            "pocket-tts" => {
                self.pocket
                    .synthesize_with_options(request, hf_token, idle_unload_mins)
                    .await
            }
            "chatterbox-nano" => {
                self.chatterbox
                    .synthesize_with_options(request, hf_token, idle_unload_mins)
                    .await
            }
            other => Err(TtsError::UnknownEngine(other.to_string())),
        }
    }
}
