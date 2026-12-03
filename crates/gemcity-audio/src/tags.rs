use gemcity_core::TtsProvenance;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Raw mono or stereo f32 PCM buffer emitted by a TTS engine.
#[derive(Debug, Clone)]
pub struct PcmAudio {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
    pub channels: u16,
}

impl PcmAudio {
    pub fn duration_secs(&self) -> f32 {
        if self.sample_rate == 0 || self.channels == 0 {
            return 0.0;
        }
        self.samples.len() as f32 / (self.sample_rate as f32 * f32::from(self.channels))
    }
}

/// Optional embedded cover image for an exported MP3 (`APIC` `ID3v2` frame).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoverArt {
    pub mime_type: String,
    pub data: Vec<u8>,
}

/// Complete `ID3v2` metadata payload populated in the MP3 Export Tag Editor modal.
///
/// Includes all standard ID3 tags, additional user-defined `TXXX` tags,
/// the complete spoken source text (written to `USLT` so audio players can display it),
/// and structured TTS Engine/Model/Voice provenance (`TXXX:TTS_*` + `TSSE`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mp3TagMetadata {
    // Common ID3v2 tags
    pub title: String,
    pub artist: String,
    pub album: String,
    pub album_artist: String,
    pub track_number: Option<u32>,
    pub total_tracks: Option<u32>,
    pub year: Option<i32>,
    pub genre: String,
    pub comment: String,
    pub composer: String,
    pub publisher: String,
    pub copyright: String,
    pub language: String,

    /// Complete text synthesized into this MP3 (stored in ID3 `USLT` frame).
    pub full_text: String,

    /// Structured provenance of the TTS engine, model, and voice used.
    pub provenance: Option<TtsProvenance>,

    /// Arbitrary additional `TXXX` user-defined key-value tags.
    pub custom_tags: BTreeMap<String, String>,

    /// Optional embedded cover art (`APIC`).
    pub cover_art: Option<CoverArt>,
}

impl Default for Mp3TagMetadata {
    fn default() -> Self {
        Self {
            title: String::new(),
            artist: String::new(),
            album: String::new(),
            album_artist: String::new(),
            track_number: None,
            total_tracks: None,
            year: Some(chrono::Utc::now().format("%Y").to_string().parse().unwrap_or(2026)),
            genre: "Audiobook".to_string(),
            comment: "Generated locally with GemCity-TTS".to_string(),
            composer: String::new(),
            publisher: String::new(),
            copyright: String::new(),
            language: "eng".to_string(),
            full_text: String::new(),
            provenance: None,
            custom_tags: BTreeMap::new(),
            cover_art: None,
        }
    }
}
