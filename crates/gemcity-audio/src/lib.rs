//! Audio processing, local playback, MP3 encoding, waveform analysis, and `ID3v2` metadata tagging
//! for GemCity-TTS.

pub mod encoder;
pub mod error;
pub mod id3_tags;
pub mod player;
pub mod tags;
pub mod waveform;

pub use encoder::{
    ExportedMp3Info, Mp3EncodeOptions, encode_pcm_to_mp3, export_mp3_with_tags, normalize_pcm,
    synthesize_preview_pcm,
};
pub use error::{AudioError, Result};
pub use id3_tags::{read_id3_tags, write_id3_tags};
pub use player::{AudioPlayerHandle, PlaybackSnapshot};
pub use tags::{CoverArt, Mp3TagMetadata, PcmAudio};
pub use waveform::{AudioInspection, compute_waveform_peaks, inspect_audio_file};
