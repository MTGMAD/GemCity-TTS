//! Audio processing, playback, MP3 encoding, and `ID3v2` metadata tagging for GemCity-TTS.
//!
//! Phase 1 establishes the shared MP3 metadata and PCM buffer models; Phase 2 wires in
//! `mp3lame-encoder`, `id3` (including `USLT` full-text transcript & `TXXX` TTS provenance),
//! and `rodio` playback controls.

pub mod error;
pub mod tags;

pub use error::{AudioError, Result};
pub use tags::{CoverArt, Mp3TagMetadata, PcmAudio};
