use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{CoreError, Result};

/// Tracks exactly which TTS engine, model, and voice produced an audio clip.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TtsProvenance {
    pub engine_id: String,
    pub engine_name: String,
    pub model_id: String,
    pub voice_id: String,
    pub voice_name: String,
    pub speed: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference_audio: Option<String>,
    pub generated_at: DateTime<Utc>,
}

/// Record stored in `<vault>/.gemcity/manifest.json` for every exported MP3.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioExportRecord {
    /// Vault-relative path to the exported MP3 (e.g. `audio/chapter-1.mp3`).
    pub audio_rel_path: String,
    /// Vault-relative path to the source Markdown note, if exported from a note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_note_rel_path: Option<String>,
    /// Track title stored in ID3 `TIT2`.
    pub title: String,
    /// Full source text that was synthesized (mirrored in ID3 `USLT`).
    pub full_text: String,
    /// Duration in seconds (when known).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_secs: Option<f32>,
    /// TTS engine, model, and voice provenance.
    pub provenance: TtsProvenance,
}

/// Vault-level manifest tracking exported audio files and their TTS provenance.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VaultManifest {
    pub schema_version: u32,
    /// Map keyed by normalized vault-relative audio path (`audio/foo.mp3`).
    pub exports: BTreeMap<String, AudioExportRecord>,
}

impl VaultManifest {
    pub const CURRENT_SCHEMA: u32 = 1;

    pub fn new() -> Self {
        Self {
            schema_version: Self::CURRENT_SCHEMA,
            exports: BTreeMap::new(),
        }
    }

    pub fn manifest_path(vault_root: &Path) -> PathBuf {
        vault_root.join(".gemcity").join("manifest.json")
    }

    /// Loads `<vault>/.gemcity/manifest.json`, returning an empty manifest if absent.
    pub fn load(vault_root: &Path) -> Result<Self> {
        let path = Self::manifest_path(vault_root);
        if !path.exists() {
            return Ok(Self::new());
        }
        let raw = fs::read_to_string(&path).map_err(|source| CoreError::Io {
            path: path.clone(),
            source,
        })?;
        let manifest: Self = serde_json::from_str(&raw)?;
        Ok(manifest)
    }

    /// Atomically persists the manifest to `<vault>/.gemcity/manifest.json`.
    pub fn save(&self, vault_root: &Path) -> Result<()> {
        let path = Self::manifest_path(vault_root);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|source| CoreError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
        let json = serde_json::to_string_pretty(self)?;
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, json).map_err(|source| CoreError::Io {
            path: tmp.clone(),
            source,
        })?;
        fs::rename(&tmp, &path).map_err(|source| CoreError::Io { path, source })?;
        Ok(())
    }

    pub fn record_export(&mut self, record: AudioExportRecord) {
        let key = normalize_rel_key(&record.audio_rel_path);
        self.exports.insert(key, record);
    }

    pub fn get_export(&self, audio_rel_path: &str) -> Option<&AudioExportRecord> {
        let key = normalize_rel_key(audio_rel_path);
        self.exports.get(&key)
    }
}

fn normalize_rel_key(rel: &str) -> String {
    rel.trim_start_matches("./").replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn manifest_round_trip_preserves_provenance_and_full_text() {
        let dir = tempdir().expect("tempdir");
        let mut manifest = VaultManifest::new();
        manifest.record_export(AudioExportRecord {
            audio_rel_path: "./audio/chapter-01.mp3".to_string(),
            source_note_rel_path: Some("stories/chapter-01.md".to_string()),
            title: "Chapter 1".to_string(),
            full_text: "Once upon a time [sigh] the fog rolled in.".to_string(),
            duration_secs: Some(4.2),
            provenance: TtsProvenance {
                engine_id: "chatterbox-nano".to_string(),
                engine_name: "Chatterbox-Nano (110M)".to_string(),
                model_id: "ResembleAI/chatterbox-nano".to_string(),
                voice_id: "default".to_string(),
                voice_name: "Default".to_string(),
                speed: 1.0,
                reference_audio: Some("voices/narrator.wav".to_string()),
                generated_at: Utc::now(),
            },
        });

        manifest.save(dir.path()).expect("save manifest");
        let loaded = VaultManifest::load(dir.path()).expect("load manifest");
        let rec = loaded
            .get_export("audio/chapter-01.mp3")
            .expect("export record present");
        assert_eq!(rec.title, "Chapter 1");
        assert_eq!(rec.provenance.engine_id, "chatterbox-nano");
        assert!(rec.full_text.contains("[sigh]"));
    }
}
