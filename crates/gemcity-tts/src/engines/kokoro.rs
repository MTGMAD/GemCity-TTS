use async_trait::async_trait;
use gemcity_audio::PcmAudio;
use sayd_kokoro::{Kokoro, SAMPLE_RATE};
use sayd_misaki_en::G2p;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::catalog::{EngineDescriptor, InstallStatus, VoiceDescriptor, find_engine};
use crate::chunker::split_for_cpu_streaming;
use crate::engine::{SynthesisRequest, TtsEngine};
use crate::error::{Result, TtsError};
use crate::installer::{
    detect_install_status, engine_dir, ensure_kokoro_voice, ensure_onnxruntime_dylib,
};

static ORT_INITIALIZED: std::sync::OnceLock<()> = std::sync::OnceLock::new();

struct CachedKokoro {
    engine: Kokoro,
    threads: usize,
}

/// Native Rust ONNX CPU implementation of **Kokoro-82M** using `sayd-kokoro` (`ort` CPU)
/// and pure-Rust `sayd-misaki-en` English G2P (zero external `espeak-ng` dependency).
pub struct KokoroEngine {
    data_dir: PathBuf,
    cache: Arc<Mutex<Option<CachedKokoro>>>,
}

impl std::fmt::Debug for KokoroEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KokoroEngine")
            .field("data_dir", &self.data_dir)
            .finish_non_exhaustive()
    }
}

impl KokoroEngine {
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            data_dir,
            cache: Arc::new(Mutex::new(None)),
        }
    }

    pub async fn unload(&self) {
        let mut guard = self.cache.lock().await;
        *guard = None;
    }
}

#[async_trait]
impl TtsEngine for KokoroEngine {
    fn descriptor(&self) -> EngineDescriptor {
        find_engine("kokoro-82m").expect("kokoro-82m in builtin catalog")
    }

    async fn install_status(&self) -> InstallStatus {
        detect_install_status(&self.data_dir, "kokoro-82m")
    }

    async fn available_voices(&self) -> Result<Vec<VoiceDescriptor>> {
        Ok(self.descriptor().default_voices)
    }

    async fn synthesize(&self, request: SynthesisRequest) -> Result<PcmAudio> {
        if detect_install_status(&self.data_dir, "kokoro-82m") != InstallStatus::Installed {
            return Err(TtsError::EngineNotInstalled("kokoro-82m".into()));
        }

        // Ensure ONNX Runtime shared library exists locally (auto-repairs pre-existing installs)
        let ort_dylib = ensure_onnxruntime_dylib(&self.data_dir, |_, _| {}).await?;

        let voice_id = if request.voice_id.trim().is_empty() {
            "af_heart".to_string()
        } else {
            request.voice_id.clone()
        };

        // Ensure the requested voice .bin is cached locally before entering the CPU thread
        ensure_kokoro_voice(&self.data_dir, &voice_id, None).await?;

        // Keep chunks comfortably under Kokoro's 509-phoneme style-row limit
        let chunks = split_for_cpu_streaming(&request.text, 240);
        if chunks.is_empty() {
            return Err(TtsError::InvalidRequest("empty text".into()));
        }

        let model_dir = engine_dir(&self.data_dir, "kokoro-82m");
        let cache = Arc::clone(&self.cache);
        let threads = request.cpu_budget.worker_threads.max(1);
        let speed = request.speed.clamp(0.5, 2.0);
        let british = voice_id.starts_with("bf_") || voice_id.starts_with("bm_");

        tokio::task::spawn_blocking(move || {
            if ORT_INITIALIZED.get().is_none() {
                let builder = ort::init_from(&ort_dylib).map_err(|e| {
                    TtsError::Runtime(format!(
                        "Failed to load ONNX Runtime library at {}: {e}",
                        ort_dylib.display()
                    ))
                })?;
                let _ = builder.commit();
                let _ = ORT_INITIALIZED.set(());
            }

            let mut guard = cache.blocking_lock();
            let needs_reload = guard.as_ref().is_none_or(|c| c.threads != threads);
            if needs_reload {
                tracing::info!(
                    "Loading Kokoro-82M ONNX CPU ({threads} threads) from {}",
                    model_dir.display()
                );
                let kokoro = Kokoro::new(&model_dir, "model_quantized.onnx", threads)
                    .map_err(|e| TtsError::Runtime(format!("Kokoro ONNX init failed: {e}")))?;
                *guard = Some(CachedKokoro {
                    engine: kokoro,
                    threads,
                });
            }

            let cached = guard
                .as_mut()
                .ok_or_else(|| TtsError::Runtime("Kokoro session missing".into()))?;
            cached
                .engine
                .load_voice(&voice_id)
                .map_err(|e| TtsError::Runtime(format!("Kokoro voice load failed: {e}")))?;

            let g2p = G2p::with_fallback(british, Box::new(naive_grapheme_fallback));
            let pause_samples = (SAMPLE_RATE as f32 * 0.15) as usize;
            let mut all_pcm = Vec::new();

            for (idx, chunk) in chunks.iter().enumerate() {
                let phonemes = g2p.phonemize(chunk);
                let trimmed = phonemes.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let segment = cached
                    .engine
                    .synth(trimmed, &voice_id, speed)
                    .map_err(|e| TtsError::Runtime(format!("Kokoro synthesis failed: {e}")))?;
                all_pcm.extend_from_slice(&segment);
                if idx + 1 < chunks.len() {
                    all_pcm.resize(all_pcm.len() + pause_samples, 0.0);
                }
            }

            if all_pcm.is_empty() {
                return Err(TtsError::Runtime("Kokoro produced empty audio".into()));
            }

            Ok(PcmAudio {
                samples: all_pcm,
                sample_rate: SAMPLE_RATE,
                channels: 1,
            })
        })
        .await
        .map_err(|e| TtsError::Runtime(format!("Kokoro worker join error: {e}")))?
    }
}

/// Pure-Rust letter-to-IPA fallback for out-of-lexicon story/character names (e.g. fantasy names)
/// so Kokoro never drops unknown words and requires zero external `espeak-ng` C libraries.
fn naive_grapheme_fallback(word: &str) -> Option<String> {
    let lower = word.to_lowercase();
    let chars: Vec<char> = lower.chars().filter(char::is_ascii_alphabetic).collect();
    if chars.is_empty() {
        return None;
    }

    let mut out = String::with_capacity(chars.len() * 2);
    let mut i = 0;
    while i < chars.len() {
        let pair = if i + 1 < chars.len() {
            Some((chars[i], chars[i + 1]))
        } else {
            None
        };
        match pair {
            Some(('s', 'h')) => {
                out.push('ʃ');
                i += 2;
                continue;
            }
            Some(('c', 'h')) => {
                out.push('ʧ');
                i += 2;
                continue;
            }
            Some(('t', 'h')) => {
                out.push('θ');
                i += 2;
                continue;
            }
            Some(('p', 'h')) => {
                out.push('f');
                i += 2;
                continue;
            }
            Some(('n', 'g')) => {
                out.push('ŋ');
                i += 2;
                continue;
            }
            Some(('e', 'e' | 'a')) => {
                out.push('i');
                i += 2;
                continue;
            }
            Some(('o', 'o')) => {
                out.push('u');
                i += 2;
                continue;
            }
            Some(('a', 'i' | 'y')) => {
                out.push('A');
                i += 2;
                continue;
            }
            Some(('o', 'u' | 'w')) => {
                out.push('W');
                i += 2;
                continue;
            }
            _ => {}
        }

        let ipa = match chars[i] {
            'a' => "æ",
            'b' => "b",
            'c' | 'k' | 'q' => "k",
            'd' => "d",
            'e' => "ɛ",
            'f' => "f",
            'g' => "ɡ",
            'h' => "h",
            'i' => "ɪ",
            'j' => "ʤ",
            'l' => "l",
            'm' => "m",
            'n' => "n",
            'o' => "ɑ",
            'p' => "p",
            'r' => "ɹ",
            's' => "s",
            't' => "t",
            'u' => "ʌ",
            'v' => "v",
            'w' => "w",
            'x' => "ks",
            'y' => "i",
            'z' => "z",
            _ => "",
        };
        out.push_str(ipa);
        i += 1;
    }

    if out.is_empty() { None } else { Some(out) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_phonemizes_fantasy_names_without_dropping() {
        let ipa = naive_grapheme_fallback("Aelindor").expect("non-empty ipa");
        assert_ne!(ipa, "");
        assert!(ipa.contains('l'));
        assert!(ipa.contains('d'));
    }
}
