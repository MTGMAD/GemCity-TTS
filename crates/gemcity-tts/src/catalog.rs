use serde::{Deserialize, Serialize};

/// How a TTS engine runs on CPU inside GemCity-TTS.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EngineRuntimeKind {
    /// Compiled directly into Rust (e.g. Gradium `ptts` crate for Phonon 31M).
    NativeRust,
    /// Native Rust ONNX Runtime CPU execution provider (e.g. Kokoro-82M ONNX).
    NativeOnnxCpu,
    /// Auto-managed isolated `uv` virtualenv with CPU-only `PyTorch` wheel.
    ManagedUvCpuSidecar,
}

impl EngineRuntimeKind {
    pub fn badge_label(self) -> &'static str {
        match self {
            Self::NativeRust => "Native Rust · CPU",
            Self::NativeOnnxCpu => "ONNX Runtime · CPU",
            Self::ManagedUvCpuSidecar => "Auto-Managed uv · CPU PyTorch",
        }
    }
}

/// Capabilities exposed by a TTS engine so the UI adapts controls dynamically.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineCapabilities {
    pub streaming: bool,
    pub zero_shot_voice_cloning: bool,
    pub paralinguistic_tags: Vec<String>,
    pub supports_speed: bool,
    pub supports_exaggeration: bool,
    pub requires_hf_consent_for_cloning: bool,
    pub languages: Vec<String>,
}

/// Downloadable model variant belonging to an engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelDescriptor {
    pub id: String,
    pub display_name: String,
    pub hf_repo: String,
    pub approx_size_mb: u32,
    pub license: String,
    pub commercial_friendly: bool,
    pub gated: bool,
}

/// Preset or bundled voice entry for a TTS engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceDescriptor {
    pub id: String,
    pub display_name: String,
    pub language: String,
    pub style: String,
    pub downloadable: bool,
}

/// Installation state tracked in Settings and the TTS Studio sidebar.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum InstallStatus {
    #[default]
    NotInstalled,
    Installing {
        stage: String,
        progress_pct: u8,
    },
    Installed,
    Error(String),
}

/// Full descriptor for one of the local CPU-first TTS engines supported by GemCity-TTS.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineDescriptor {
    pub id: String,
    pub name: String,
    pub tagline: String,
    pub creator: String,
    pub parameter_count: String,
    pub cpu_performance_summary: String,
    pub runtime_kind: EngineRuntimeKind,
    pub license_summary: String,
    pub caveats: Option<String>,
    pub capabilities: EngineCapabilities,
    pub models: Vec<ModelDescriptor>,
    pub default_voices: Vec<VoiceDescriptor>,
}

/// Returns the built-in catalog of the 4 CPU-first local TTS engines.
pub fn builtin_engine_catalog() -> Vec<EngineDescriptor> {
    vec![
        EngineDescriptor {
            id: "phonon-31m".to_string(),
            name: "Phonon 31M".to_string(),
            tagline: "Ultra-lightweight embedded Rust SDK & sub-100ms CPU streaming".to_string(),
            creator: "Gradium".to_string(),
            parameter_count: "31M".to_string(),
            cpu_performance_summary: "~5x real-time on 1 CPU core · 30–100ms streaming · ~64 MB q8"
                .to_string(),
            runtime_kind: EngineRuntimeKind::NativeRust,
            license_summary: "Apache 2.0 (31M English); CC BY-NC 4.0 (40M multilingual)".to_string(),
            caveats: Some(
                "31M English weights are commercial-friendly (Apache 2.0). Optional 40M multilingual checkpoints are gated & non-commercial."
                    .to_string(),
            ),
            capabilities: EngineCapabilities {
                streaming: true,
                zero_shot_voice_cloning: false,
                paralinguistic_tags: Vec::new(),
                supports_speed: true,
                supports_exaggeration: false,
                requires_hf_consent_for_cloning: false,
                languages: vec!["English".to_string()],
            },
            models: vec![
                ModelDescriptor {
                    id: "gradium/phonon-31m-en".to_string(),
                    display_name: "Phonon 31M English (q8 GGUF)".to_string(),
                    hf_repo: "gradium/phonon-31m-en".to_string(),
                    approx_size_mb: 64,
                    license: "Apache 2.0".to_string(),
                    commercial_friendly: true,
                    gated: false,
                },
                ModelDescriptor {
                    id: "gradium/phonon-40m-multilingual".to_string(),
                    display_name: "Phonon 40M Multilingual (Gated · Non-Commercial)".to_string(),
                    hf_repo: "gradium/phonon-40m-multilingual".to_string(),
                    approx_size_mb: 88,
                    license: "CC BY-NC 4.0".to_string(),
                    commercial_friendly: false,
                    gated: true,
                },
            ],
            default_voices: vec![
                VoiceDescriptor {
                    id: "default".to_string(),
                    display_name: "Default (Bundled)".to_string(),
                    language: "en".to_string(),
                    style: "Natural Narrator".to_string(),
                    downloadable: false,
                },
                VoiceDescriptor {
                    id: "Freya".to_string(),
                    display_name: "Freya".to_string(),
                    language: "en".to_string(),
                    style: "Warm Storytelling".to_string(),
                    downloadable: true,
                },
                VoiceDescriptor {
                    id: "Arthur".to_string(),
                    display_name: "Arthur".to_string(),
                    language: "en".to_string(),
                    style: "Calm Documentary".to_string(),
                    downloadable: true,
                },
                VoiceDescriptor {
                    id: "Clara".to_string(),
                    display_name: "Clara".to_string(),
                    language: "en".to_string(),
                    style: "Clear Assistant".to_string(),
                    downloadable: true,
                },
            ],
        },
        EngineDescriptor {
            id: "kokoro-82m".to_string(),
            name: "Kokoro-82M".to_string(),
            tagline: "All-around natural narration workhorse via ONNX CPU".to_string(),
            creator: "hexgrad / ONNX Community".to_string(),
            parameter_count: "82M".to_string(),
            cpu_performance_summary: "Fast CPU inference via ONNX Runtime · ideal for long stories"
                .to_string(),
            runtime_kind: EngineRuntimeKind::NativeOnnxCpu,
            license_summary: "Apache 2.0 (fully commercial-friendly)".to_string(),
            caveats: Some(
                "Uses high-quality preset voices rather than zero-shot cloning or inline emotion tags."
                    .to_string(),
            ),
            capabilities: EngineCapabilities {
                streaming: false,
                zero_shot_voice_cloning: false,
                paralinguistic_tags: Vec::new(),
                supports_speed: true,
                supports_exaggeration: false,
                requires_hf_consent_for_cloning: false,
                languages: vec![
                    "English (US)".to_string(),
                    "English (UK)".to_string(),
                    "Spanish".to_string(),
                    "French".to_string(),
                    "Italian".to_string(),
                    "Japanese".to_string(),
                ],
            },
            models: vec![ModelDescriptor {
                id: "onnx-community/Kokoro-82M-v1.0-ONNX".to_string(),
                display_name: "Kokoro-82M v1.0 (ONNX q8/fp32)".to_string(),
                hf_repo: "onnx-community/Kokoro-82M-v1.0-ONNX".to_string(),
                approx_size_mb: 92,
                license: "Apache 2.0".to_string(),
                commercial_friendly: true,
                gated: false,
            }],
            default_voices: vec![
                VoiceDescriptor {
                    id: "af_heart".to_string(),
                    display_name: "Heart (US Female)".to_string(),
                    language: "en-US".to_string(),
                    style: "Warm & Expressive".to_string(),
                    downloadable: true,
                },
                VoiceDescriptor {
                    id: "af_bella".to_string(),
                    display_name: "Bella (US Female)".to_string(),
                    language: "en-US".to_string(),
                    style: "Clear Narration".to_string(),
                    downloadable: true,
                },
                VoiceDescriptor {
                    id: "am_michael".to_string(),
                    display_name: "Michael (US Male)".to_string(),
                    language: "en-US".to_string(),
                    style: "Deep Audiobook".to_string(),
                    downloadable: true,
                },
                VoiceDescriptor {
                    id: "bf_emma".to_string(),
                    display_name: "Emma (UK Female)".to_string(),
                    language: "en-GB".to_string(),
                    style: "Crisp British".to_string(),
                    downloadable: true,
                },
                VoiceDescriptor {
                    id: "bm_george".to_string(),
                    display_name: "George (UK Male)".to_string(),
                    language: "en-GB".to_string(),
                    style: "Classic Fiction".to_string(),
                    downloadable: true,
                },
            ],
        },
        EngineDescriptor {
            id: "pocket-tts".to_string(),
            name: "Kyutai Pocket TTS".to_string(),
            tagline: "Real-time CPU streaming & zero-shot voice cloning across European languages"
                .to_string(),
            creator: "Kyutai Labs".to_string(),
            parameter_count: "100M".to_string(),
            cpu_performance_summary: "~200ms time-to-first-audio on 2 CPU cores · CPU PyTorch"
                .to_string(),
            runtime_kind: EngineRuntimeKind::ManagedUvCpuSidecar,
            license_summary: "MIT code / CC BY 4.0 weights".to_string(),
            caveats: Some(
                "Zero-shot cloning weights (`kyutai/pocket-tts`) require accepting Hugging Face consent terms & adding an HF token in Settings; preset voices work without consent."
                    .to_string(),
            ),
            capabilities: EngineCapabilities {
                streaming: true,
                zero_shot_voice_cloning: true,
                paralinguistic_tags: Vec::new(),
                supports_speed: true,
                supports_exaggeration: false,
                requires_hf_consent_for_cloning: true,
                languages: vec![
                    "English".to_string(),
                    "French".to_string(),
                    "German".to_string(),
                    "Spanish".to_string(),
                    "Italian".to_string(),
                    "Portuguese".to_string(),
                    "Dutch".to_string(),
                ],
            },
            models: vec![
                ModelDescriptor {
                    id: "kyutai/pocket-tts-without-voice-cloning".to_string(),
                    display_name: "Pocket TTS 100M (Preset Voices · Open)".to_string(),
                    hf_repo: "kyutai/pocket-tts-without-voice-cloning".to_string(),
                    approx_size_mb: 230,
                    license: "CC BY 4.0".to_string(),
                    commercial_friendly: true,
                    gated: false,
                },
                ModelDescriptor {
                    id: "kyutai/pocket-tts".to_string(),
                    display_name: "Pocket TTS 100M (With Voice Cloning · Consent Gated)"
                        .to_string(),
                    hf_repo: "kyutai/pocket-tts".to_string(),
                    approx_size_mb: 230,
                    license: "CC BY 4.0".to_string(),
                    commercial_friendly: true,
                    gated: true,
                },
            ],
            default_voices: vec![
                VoiceDescriptor {
                    id: "alba".to_string(),
                    display_name: "Alba".to_string(),
                    language: "en".to_string(),
                    style: "Conversational".to_string(),
                    downloadable: true,
                },
                VoiceDescriptor {
                    id: "marius".to_string(),
                    display_name: "Marius".to_string(),
                    language: "en".to_string(),
                    style: "Warm Narrator".to_string(),
                    downloadable: true,
                },
                VoiceDescriptor {
                    id: "javert".to_string(),
                    display_name: "Javert".to_string(),
                    language: "en".to_string(),
                    style: "Dramatic Story".to_string(),
                    downloadable: true,
                },
                VoiceDescriptor {
                    id: "cosette".to_string(),
                    display_name: "Cosette".to_string(),
                    language: "en".to_string(),
                    style: "Gentle".to_string(),
                    downloadable: true,
                },
            ],
        },
        EngineDescriptor {
            id: "chatterbox-nano".to_string(),
            name: "Chatterbox-Nano".to_string(),
            tagline: "Expressive CPU speech with native emotion tags & 5s zero-shot voice cloning"
                .to_string(),
            creator: "Resemble AI".to_string(),
            parameter_count: "110M".to_string(),
            cpu_performance_summary: "~3x real-time on an 8-core CPU · CPU PyTorch".to_string(),
            runtime_kind: EngineRuntimeKind::ManagedUvCpuSidecar,
            license_summary: "MIT (commercial-friendly)".to_string(),
            caveats: Some(
                "Upstream repo archived by Resemble AI in August 2026 (open-source weights remain available). Generated audio embeds an imperceptible PerTh neural watermark."
                    .to_string(),
            ),
            capabilities: EngineCapabilities {
                streaming: false,
                zero_shot_voice_cloning: true,
                paralinguistic_tags: vec![
                    "[laugh]".to_string(),
                    "[sigh]".to_string(),
                    "[chuckle]".to_string(),
                    "[cough]".to_string(),
                ],
                supports_speed: true,
                supports_exaggeration: true,
                requires_hf_consent_for_cloning: false,
                languages: vec!["English".to_string()],
            },
            models: vec![ModelDescriptor {
                id: "ResembleAI/chatterbox-nano".to_string(),
                display_name: "Chatterbox-Nano 110M (CPU)".to_string(),
                hf_repo: "ResembleAI/chatterbox-nano".to_string(),
                approx_size_mb: 320,
                license: "MIT".to_string(),
                commercial_friendly: true,
                gated: false,
            }],
            default_voices: vec![
                VoiceDescriptor {
                    id: "default".to_string(),
                    display_name: "Default Studio Voice".to_string(),
                    language: "en".to_string(),
                    style: "Expressive".to_string(),
                    downloadable: false,
                },
                VoiceDescriptor {
                    id: "custom-clone".to_string(),
                    display_name: "Custom Cloned Voice (5s WAV)".to_string(),
                    language: "en".to_string(),
                    style: "Zero-Shot Clone".to_string(),
                    downloadable: false,
                },
            ],
        },
    ]
}

/// Looks up an engine descriptor by ID.
pub fn find_engine(id: &str) -> Option<EngineDescriptor> {
    builtin_engine_catalog().into_iter().find(|e| e.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_contains_all_four_cpu_engines() {
        let catalog = builtin_engine_catalog();
        let ids: Vec<&str> = catalog.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(
            ids,
            vec!["phonon-31m", "kokoro-82m", "pocket-tts", "chatterbox-nano"]
        );
        for engine in &catalog {
            assert_ne!(engine.models.len(), 0);
            assert_ne!(engine.default_voices.len(), 0);
        }
    }

    #[test]
    fn chatterbox_exposes_expected_paralinguistic_tags() {
        let cb = find_engine("chatterbox-nano").expect("chatterbox engine");
        assert!(cb.capabilities.zero_shot_voice_cloning);
        assert!(cb.capabilities.paralinguistic_tags.contains(&"[laugh]".to_string()));
        assert!(cb.capabilities.paralinguistic_tags.contains(&"[sigh]".to_string()));
    }
}
