use mp3lame_encoder::{Bitrate, Builder, FlushNoGap, InterleavedPcm, MonoPcm, Quality};
use std::fs;
use std::path::Path;

use crate::error::{AudioError, Result};
use crate::id3_tags::write_id3_tags;
use crate::tags::{Mp3TagMetadata, PcmAudio};
use crate::waveform::compute_waveform_peaks;

/// MP3 encoding configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mp3EncodeOptions {
    pub bitrate_kbps: u16,
    pub normalize_peak: bool,
}

impl Default for Mp3EncodeOptions {
    fn default() -> Self {
        Self {
            bitrate_kbps: 192,
            normalize_peak: true,
        }
    }
}

/// Summary returned after exporting and tagging an MP3 file.
#[derive(Debug, Clone)]
pub struct ExportedMp3Info {
    pub duration_secs: f32,
    pub file_size_bytes: u64,
    pub waveform_peaks: Vec<f32>,
}

/// Applies gentle peak normalization to -1 dBFS (~0.891) so exported clips have clean,
/// consistent loudness without clipping.
pub fn normalize_pcm(samples: &mut [f32]) {
    let peak = samples
        .iter()
        .fold(0.0_f32, |acc, &s| acc.max(s.abs()));
    if peak > 1e-5 {
        let target = 0.891_f32;
        let gain = target / peak;
        for sample in samples.iter_mut() {
            *sample = (*sample * gain).clamp(-1.0, 1.0);
        }
    }
}

/// Encodes f32 PCM audio (mono or stereo) into raw MP3 bytes using LAME (`mp3lame-encoder`).
/// 100% safe Rust (`encode_to_vec` + `flush_to_vec`).
pub fn encode_pcm_to_mp3(audio: &PcmAudio, opts: Mp3EncodeOptions) -> Result<Vec<u8>> {
    if audio.samples.is_empty() {
        return Err(AudioError::Encode("cannot encode empty PCM buffer".into()));
    }
    if audio.channels != 1 && audio.channels != 2 {
        return Err(AudioError::Encode(format!(
            "unsupported channel count: {} (expected 1 or 2)",
            audio.channels
        )));
    }

    let mut samples = audio.samples.clone();
    if opts.normalize_peak {
        normalize_pcm(&mut samples);
    }

    let pcm_i16: Vec<i16> = samples
        .iter()
        .map(|&s| (s.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16)
        .collect();

    let mut builder = Builder::new()
        .ok_or_else(|| AudioError::Encode("failed to initialize LAME builder".into()))?;
    builder
        .set_num_channels(audio.channels as u8)
        .map_err(|e| AudioError::Encode(format!("set_num_channels: {e:?}")))?;
    builder
        .set_sample_rate(audio.sample_rate)
        .map_err(|e| AudioError::Encode(format!("set_sample_rate: {e:?}")))?;
    builder
        .set_brate(map_bitrate(opts.bitrate_kbps))
        .map_err(|e| AudioError::Encode(format!("set_brate: {e:?}")))?;
    builder
        .set_quality(Quality::Best)
        .map_err(|e| AudioError::Encode(format!("set_quality: {e:?}")))?;

    let mut encoder = builder
        .build()
        .map_err(|e| AudioError::Encode(format!("failed to build LAME encoder: {e:?}")))?;

    let frames_per_channel = pcm_i16.len() / usize::from(audio.channels);
    let mut mp3_out =
        Vec::with_capacity(mp3lame_encoder::max_required_buffer_size(frames_per_channel));

    if audio.channels == 1 {
        let input = MonoPcm(&pcm_i16);
        encoder
            .encode_to_vec(input, &mut mp3_out)
            .map_err(|e| AudioError::Encode(format!("LAME mono encode failed: {e:?}")))?;
    } else {
        let input = InterleavedPcm(&pcm_i16);
        encoder
            .encode_to_vec(input, &mut mp3_out)
            .map_err(|e| AudioError::Encode(format!("LAME stereo encode failed: {e:?}")))?;
    }

    mp3_out.reserve(7200);
    encoder
        .flush_to_vec::<FlushNoGap>(&mut mp3_out)
        .map_err(|e| AudioError::Encode(format!("LAME flush failed: {e:?}")))?;

    Ok(mp3_out)
}

/// Encodes PCM audio to MP3, atomically writes it to `output_path`, and writes full `ID3v2`
/// metadata tags (including full spoken transcript `USLT` & TTS Engine/Model/Voice `TXXX`).
pub fn export_mp3_with_tags(
    audio: &PcmAudio,
    output_path: &Path,
    metadata: &Mp3TagMetadata,
    opts: Mp3EncodeOptions,
) -> Result<ExportedMp3Info> {
    if let Some(parent) = output_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|source| AudioError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }

    let mp3_bytes = encode_pcm_to_mp3(audio, opts)?;

    // Atomic write via sibling temp file, then embed ID3v2 tags cleanly
    let tmp_path = output_path.with_extension("mp3.gemcity-tmp");
    fs::write(&tmp_path, &mp3_bytes).map_err(|source| AudioError::Io {
        path: tmp_path.clone(),
        source,
    })?;
    write_id3_tags(&tmp_path, metadata)?;
    fs::rename(&tmp_path, output_path).map_err(|source| AudioError::Io {
        path: output_path.to_path_buf(),
        source,
    })?;

    let file_size_bytes = fs::metadata(output_path)
        .map_or(mp3_bytes.len() as u64, |m| m.len());
    let waveform_peaks = compute_waveform_peaks(&audio.samples, 64);

    Ok(ExportedMp3Info {
        duration_secs: audio.duration_secs(),
        file_size_bytes,
        waveform_peaks,
    })
}

/// Generates a soft, cadence-shaped preview tone buffer proportional to word count so users
/// can test the full Read Aloud, MP3 export, `ID3v2` tagging, and inline waveform player workflow
/// before downloading neural TTS models in Phases 3–4.
pub fn synthesize_preview_pcm(text: &str, speed: f32) -> PcmAudio {
    let sample_rate = 24_000_u32;
    let clamped_speed = speed.clamp(0.5, 2.0);
    let words: Vec<&str> = text.split_whitespace().collect();
    let word_count = words.len().clamp(1, 24);

    // Gentle pentatonic tones with smooth Hann envelopes per word
    let pentatonic_hz: [f32; 5] = [261.63, 293.66, 329.63, 392.00, 440.00];
    let note_secs = 0.20 / clamped_speed;
    let gap_secs = 0.05 / clamped_speed;
    let note_samples = (sample_rate as f32 * note_secs) as usize;
    let gap_samples = (sample_rate as f32 * gap_secs) as usize;

    let mut samples = Vec::with_capacity(word_count * (note_samples + gap_samples));
    for (idx, word) in words.iter().take(word_count).enumerate() {
        let hash = word.bytes().fold(idx, |acc, b| acc.wrapping_add(usize::from(b)));
        let freq = pentatonic_hz[hash % pentatonic_hz.len()];
        for n in 0..note_samples {
            let t = n as f32 / sample_rate as f32;
            let phase = n as f32 / note_samples as f32;
            // Smooth Hann window to eliminate clicks
            let env = 0.5 * (1.0 - (std::f32::consts::TAU * phase).cos());
            let wave = (std::f32::consts::TAU * freq * t).sin() * 0.35
                + (std::f32::consts::TAU * freq * 2.0 * t).sin() * 0.08;
            samples.push(wave * env);
        }
        samples.resize(samples.len() + gap_samples, 0.0);
    }

    PcmAudio {
        samples,
        sample_rate,
        channels: 1,
    }
}

fn map_bitrate(kbps: u16) -> Bitrate {
    match kbps {
        0..=96 => Bitrate::Kbps96,
        97..=128 => Bitrate::Kbps128,
        129..=160 => Bitrate::Kbps160,
        161..=192 => Bitrate::Kbps192,
        193..=256 => Bitrate::Kbps256,
        _ => Bitrate::Kbps320,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::id3_tags::read_id3_tags;
    use crate::tags::CoverArt;
    use crate::waveform::inspect_audio_file;
    use chrono::Utc;
    use gemcity_core::TtsProvenance;
    use tempfile::tempdir;

    #[test]
    fn mp3_export_and_id3_full_round_trip() {
        let dir = tempdir().expect("tempdir");
        let mp3_path = dir.path().join("audio/chapter-1.mp3");

        let pcm = synthesize_preview_pcm("Once upon a time [sigh] the fog rolled in.", 1.0);
        let mut meta = Mp3TagMetadata {
            title: "Chapter 1: Fog".to_string(),
            artist: "Ada Storyteller".to_string(),
            album: "GemCity Tales".to_string(),
            album_artist: "Ada Storyteller".to_string(),
            track_number: Some(1),
            total_tracks: Some(12),
            year: Some(2026),
            genre: "Audiobook".to_string(),
            comment: "Exported on CPU".to_string(),
            composer: "GemCity Studio".to_string(),
            publisher: "Indie Press".to_string(),
            copyright: "2026 Ada".to_string(),
            language: "eng".to_string(),
            full_text: "Once upon a time [sigh] the fog rolled in over the valley.".to_string(),
            provenance: Some(TtsProvenance {
                engine_id: "chatterbox-nano".to_string(),
                engine_name: "Chatterbox-Nano".to_string(),
                model_id: "ResembleAI/chatterbox-nano".to_string(),
                voice_id: "custom-clone".to_string(),
                voice_name: "Narrator Clone".to_string(),
                speed: 1.05,
                reference_audio: Some("voices/narrator.wav".to_string()),
                generated_at: Utc::now(),
            }),
            custom_tags: std::collections::BTreeMap::new(),
            cover_art: Some(CoverArt {
                mime_type: "image/png".to_string(),
                data: vec![0x89, 0x50, 0x4E, 0x47],
            }),
        };
        meta.custom_tags.insert("SERIES".to_string(), "Valley Chronicles".to_string());
        meta.custom_tags.insert("MOOD".to_string(), "Atmospheric".to_string());

        let exported = export_mp3_with_tags(&pcm, &mp3_path, &meta, Mp3EncodeOptions::default())
            .expect("export mp3");
        assert!(exported.file_size_bytes > 500);
        assert!(exported.duration_secs > 1.0);
        assert_eq!(exported.waveform_peaks.len(), 64);

        // Read every ID3v2 tag back from the binary MP3
        let read_back = read_id3_tags(&mp3_path).expect("read id3 back");
        assert_eq!(read_back.title, "Chapter 1: Fog");
        assert_eq!(read_back.artist, "Ada Storyteller");
        assert_eq!(read_back.album, "GemCity Tales");
        assert_eq!(read_back.track_number, Some(1));
        assert_eq!(read_back.total_tracks, Some(12));
        assert_eq!(read_back.year, Some(2026));
        assert_eq!(read_back.genre, "Audiobook");
        assert_eq!(read_back.publisher, "Indie Press");
        assert_eq!(read_back.full_text, meta.full_text);
        assert_eq!(
            read_back.custom_tags.get("SERIES").map(String::as_str),
            Some("Valley Chronicles")
        );
        assert_eq!(
            read_back.custom_tags.get("MOOD").map(String::as_str),
            Some("Atmospheric")
        );

        let prov = read_back.provenance.expect("provenance preserved");
        assert_eq!(prov.engine_id, "chatterbox-nano");
        assert_eq!(prov.model_id, "ResembleAI/chatterbox-nano");
        assert_eq!(prov.voice_name, "Narrator Clone");
        assert_eq!(prov.reference_audio.as_deref(), Some("voices/narrator.wav"));

        let cover = read_back.cover_art.expect("cover art preserved");
        assert_eq!(cover.mime_type, "image/png");
        assert_eq!(cover.data, vec![0x89, 0x50, 0x4E, 0x47]);

        // Verify symphonia/rodio decodes the exported MP3 cleanly and computes waveform peaks
        let inspected = inspect_audio_file(&mp3_path, 48).expect("inspect mp3");
        assert!(inspected.duration_secs > 1.0);
        assert_eq!(inspected.peaks.len(), 48);
        assert!(inspected.peaks.iter().any(|&p| p > 0.2));
    }
}
