use rodio::{Decoder, Source};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use crate::error::{AudioError, Result};

/// Decoded duration, audio format, and normalized waveform bar peaks for an audio file.
#[derive(Debug, Clone, PartialEq)]
pub struct AudioInspection {
    pub duration_secs: f32,
    pub sample_rate: u32,
    pub channels: u16,
    /// Normalized amplitudes in `[0.06, 1.0]` ready to render as waveform bars.
    pub peaks: Vec<f32>,
}

/// Downsamples a slice of PCM f32 samples into `bar_count` normalized waveform bar heights.
pub fn compute_waveform_peaks(samples: &[f32], bar_count: usize) -> Vec<f32> {
    let bars = bar_count.max(1);
    if samples.is_empty() {
        return vec![0.08; bars];
    }

    let bucket_len = (samples.len() / bars).max(1);
    let mut raw = Vec::with_capacity(bars);
    let mut max_val = 0.0_f32;

    for i in 0..bars {
        let start = (i * samples.len()) / bars;
        let end = (((i + 1) * samples.len()) / bars).max(start + 1).min(samples.len());
        let step = (bucket_len / 64).max(1);
        let mut peak = 0.0_f32;
        let mut idx = start;
        while idx < end {
            peak = peak.max(samples[idx].abs());
            idx += step;
        }
        max_val = max_val.max(peak);
        raw.push(peak);
    }

    if max_val <= 1e-6 {
        return vec![0.08; bars];
    }

    raw.into_iter()
        .map(|v| (v / max_val).clamp(0.06, 1.0))
        .collect()
}

/// Decodes a local MP3/WAV/OGG/FLAC file via `rodio` (`symphonia`) to compute exact duration
/// and waveform bars for the inline Markdown audio player.
pub fn inspect_audio_file(path: &Path, bar_count: usize) -> Result<AudioInspection> {
    let file = File::open(path).map_err(|source| AudioError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let decoder = Decoder::try_from(BufReader::new(file))
        .map_err(|err| AudioError::Playback(format!("failed to decode {}: {err}", path.display())))?;

    let sample_rate = decoder.sample_rate().get();
    let channels = decoder.channels().get();
    let samples: Vec<f32> = decoder.collect();

    let duration_secs = if sample_rate == 0 || channels == 0 {
        0.0
    } else {
        samples.len() as f32 / (sample_rate as f32 * f32::from(channels))
    };

    let peaks = compute_waveform_peaks(&samples, bar_count);

    Ok(AudioInspection {
        duration_secs,
        sample_rate,
        channels,
        peaks,
    })
}
