use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{CoreError, Result};

/// Visual theme preference for the application UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

/// Editor center-pane display mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EditorViewMode {
    /// Obsidian-style Live Preview: formatted Markdown with click-to-edit blocks & inline players.
    #[default]
    Live,
    /// Raw Markdown source editor with formatting toolbar.
    Edit,
    /// Side-by-side Markdown source editor and formatted preview.
    Split,
    /// Clean read-only formatted story view with inline audio players.
    Preview,
}

/// CPU resource budgeting profile so local TTS synthesis runs smoothly on CPU-only machines
/// without starving the desktop UI or overheating laptops.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CpuProfile {
    /// Uses ~25% of logical cores (minimum 1) — quiet fan profile.
    Quiet,
    /// Uses ~50–75% of logical cores (leaving headroom for UI) — default.
    #[default]
    Balanced,
    /// Uses all logical cores minus 1 (minimum 1) — fastest batch export.
    Fast,
}

impl CpuProfile {
    /// Computes the recommended worker thread count for the given total logical cores.
    pub fn compute_threads(self, total_cores: usize) -> usize {
        let cores = total_cores.max(1);
        match self {
            Self::Quiet => (cores / 4).max(1),
            Self::Balanced => {
                if cores <= 2 {
                    1
                } else {
                    (cores * 3 / 4).max(2).min(cores - 1)
                }
            }
            Self::Fast => cores.saturating_sub(1).max(1),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Quiet => "Quiet",
            Self::Balanced => "Balanced",
            Self::Fast => "Fast",
        }
    }
}

/// Persistent application settings stored in the OS user config directory.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub theme: ThemeMode,
    pub editor_view_mode: EditorViewMode,
    pub left_sidebar_open: bool,
    pub right_sidebar_open: bool,
    pub left_sidebar_width_px: f64,
    pub right_sidebar_width_px: f64,
    pub last_vault_path: Option<PathBuf>,
    pub cpu_profile: CpuProfile,
    /// Optional explicit CPU thread override (when `Some`, takes precedence over `cpu_profile`).
    pub cpu_thread_override: Option<usize>,
    /// Idle minutes before background Python/sidecar engines unload from RAM.
    pub sidecar_idle_unload_mins: u32,
    /// Selected default TTS engine ID (`phonon-31m`, `kokoro-82m`, `pocket-tts`, `chatterbox-nano`).
    pub active_engine_id: String,
    pub active_model_id: String,
    pub active_voice_id: String,
    pub default_speed: f32,
    pub default_exaggeration: f32,
    pub default_mp3_bitrate_kbps: u16,
    pub default_audio_subfolder: String,
    pub auto_insert_inline_player: bool,
    /// Optional Hugging Face access token for gated models (e.g., Pocket TTS voice cloning).
    pub huggingface_token: Option<String>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Dark,
            editor_view_mode: EditorViewMode::Live,
            left_sidebar_open: true,
            right_sidebar_open: true,
            left_sidebar_width_px: 256.0,
            right_sidebar_width_px: 300.0,
            last_vault_path: None,
            cpu_profile: CpuProfile::Balanced,
            cpu_thread_override: None,
            sidecar_idle_unload_mins: 10,
            active_engine_id: "phonon-31m".to_string(),
            active_model_id: "gradium/phonon-31m-en".to_string(),
            active_voice_id: "default".to_string(),
            default_speed: 1.0,
            default_exaggeration: 0.5,
            default_mp3_bitrate_kbps: 192,
            default_audio_subfolder: "audio".to_string(),
            auto_insert_inline_player: true,
            huggingface_token: None,
        }
    }
}

impl AppSettings {
    /// Returns the OS-appropriate config file path (`<config_dir>/gemcity-tts/settings.toml`).
    pub fn default_config_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("gemcity-tts")
            .join("settings.toml")
    }

    /// Returns the OS-appropriate app data directory for downloaded models, voices, and `uv` runtimes.
    pub fn default_data_dir() -> PathBuf {
        dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from(".gemcity-data"))
            .join("gemcity-tts")
    }

    /// Returns the default starter vault location (`~/Documents/GemCity-Vault`).
    pub fn default_vault_dir() -> PathBuf {
        dirs::document_dir()
            .or_else(dirs::home_dir)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("GemCity-Vault")
    }

    /// Computes effective CPU synthesis threads respecting user override and system core count.
    pub fn effective_cpu_threads(&self) -> usize {
        let total = std::thread::available_parallelism().map_or(4, std::num::NonZeroUsize::get);
        match self.cpu_thread_override {
            Some(n) => n.clamp(1, total),
            None => self.cpu_profile.compute_threads(total),
        }
    }

    pub fn load_from(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = fs::read_to_string(path).map_err(|source| CoreError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Ok(toml::from_str(&raw)?)
    }

    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|source| CoreError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
        let encoded = toml::to_string_pretty(self)?;
        let tmp = path.with_extension("toml.tmp");
        fs::write(&tmp, encoded).map_err(|source| CoreError::Io {
            path: tmp.clone(),
            source,
        })?;
        fs::rename(&tmp, path).map_err(|source| CoreError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Ok(())
    }

    pub fn load_default() -> Self {
        let path = Self::default_config_path();
        Self::load_from(&path).unwrap_or_default()
    }

    pub fn save_default(&self) -> Result<()> {
        self.save_to(&Self::default_config_path())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn cpu_profiles_scale_sensibly_for_cpu_machines() {
        assert_eq!(CpuProfile::Quiet.compute_threads(8), 2);
        assert_eq!(CpuProfile::Balanced.compute_threads(8), 6);
        assert_eq!(CpuProfile::Fast.compute_threads(8), 7);
        assert_eq!(CpuProfile::Quiet.compute_threads(1), 1);
        assert_eq!(CpuProfile::Balanced.compute_threads(2), 1);
    }

    #[test]
    fn settings_toml_round_trip() {
        let dir = tempdir().expect("tempdir");
        let path = dir.path().join("settings.toml");
        let settings = AppSettings {
            theme: ThemeMode::Light,
            cpu_profile: CpuProfile::Quiet,
            default_mp3_bitrate_kbps: 256,
            ..AppSettings::default()
        };
        settings.save_to(&path).expect("save settings");
        let loaded = AppSettings::load_from(&path).expect("load settings");
        assert_eq!(loaded, settings);
    }
}
