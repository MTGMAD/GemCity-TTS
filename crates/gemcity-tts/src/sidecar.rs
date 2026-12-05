use gemcity_audio::PcmAudio;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::sync::Mutex;

use crate::error::{Result, TtsError};
use crate::uv_runtime::{sync_worker_script, venv_python_path};

static WAV_SEQ: AtomicU64 = AtomicU64::new(1);

struct RunningSidecar {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    last_used: Instant,
}

/// Manages a persistent CPU-only Python sidecar worker process with automatic idle unload.
pub struct SidecarWorker {
    data_dir: PathBuf,
    engine_id: String,
    state: Arc<Mutex<Option<RunningSidecar>>>,
}

impl std::fmt::Debug for SidecarWorker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SidecarWorker")
            .field("engine_id", &self.engine_id)
            .field("data_dir", &self.data_dir)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Serialize)]
struct WorkerRequest {
    cmd: &'static str,
    text: String,
    voice_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    reference_audio_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    exaggeration: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hf_token: Option<String>,
    threads: usize,
    out_wav: String,
}

#[derive(Debug, Deserialize)]
struct WorkerResponse {
    ok: bool,
    wav_path: Option<String>,
    error: Option<String>,
}

/// Parameters for a single CPU sidecar synthesis request.
#[derive(Debug, Clone)]
pub struct SidecarSynthParams {
    pub text: String,
    pub voice_id: String,
    pub reference_audio_path: Option<PathBuf>,
    pub language: Option<String>,
    pub exaggeration: Option<f32>,
    pub hf_token: Option<String>,
    pub threads: usize,
    pub idle_unload_mins: u32,
}

impl SidecarWorker {
    pub fn new(data_dir: PathBuf, engine_id: impl Into<String>) -> Self {
        Self {
            data_dir,
            engine_id: engine_id.into(),
            state: Arc::new(Mutex::new(None)),
        }
    }

    /// Gracefully stops the running Python worker process to free RAM.
    pub async fn unload(&self) {
        let mut guard = self.state.lock().await;
        if let Some(mut running) = guard.take() {
            let _ = running.stdin.write_all(b"{\"cmd\":\"shutdown\"}\n").await;
            let _ = running.stdin.flush().await;
            let _ = running.child.kill().await;
            let _ = running.child.wait().await;
        }
    }

    /// Synthesizes text via the persistent CPU Python sidecar and returns decoded mono PCM audio.
    pub async fn synthesize(&self, params: SidecarSynthParams) -> Result<PcmAudio> {
        let mut guard = self.state.lock().await;
        if guard.is_none() {
            let spawned = self.spawn_worker(params.threads, params.hf_token.as_deref())?;
            *guard = Some(spawned);
        }

        let seq = WAV_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp_wav = std::env::temp_dir().join(format!(
            "gemcity-{}-{}-{seq}.wav",
            self.engine_id,
            std::process::id()
        ));

        let req = WorkerRequest {
            cmd: "synthesize",
            text: params.text,
            voice_id: params.voice_id,
            reference_audio_path: params
                .reference_audio_path
                .map(|p| p.to_string_lossy().into_owned()),
            language: params.language,
            exaggeration: params.exaggeration,
            hf_token: params.hf_token,
            threads: params.threads.max(1),
            out_wav: tmp_wav.to_string_lossy().into_owned(),
        };

        let mut payload = serde_json::to_string(&req)
            .map_err(|e| TtsError::Runtime(format!("serialize sidecar request failed: {e}")))?;
        payload.push('\n');

        let running = guard
            .as_mut()
            .ok_or_else(|| TtsError::Runtime("sidecar handle missing".into()))?;

        if let Err(err) = running.stdin.write_all(payload.as_bytes()).await {
            *guard = None;
            return Err(TtsError::Runtime(format!(
                "{} worker stdin write failed: {err}",
                self.engine_id
            )));
        }
        let _ = running.stdin.flush().await;

        let mut line = String::new();
        let read_res = running.stdout.read_line(&mut line).await;
        match read_res {
            Ok(0) => {
                *guard = None;
                return Err(TtsError::Runtime(format!(
                    "{} CPU worker exited unexpectedly while synthesizing.",
                    self.engine_id
                )));
            }
            Err(err) => {
                *guard = None;
                return Err(TtsError::Runtime(format!(
                    "{} worker stdout read failed: {err}",
                    self.engine_id
                )));
            }
            Ok(_) => {}
        }

        running.last_used = Instant::now();
        let resp: WorkerResponse = serde_json::from_str(line.trim()).map_err(|e| {
            TtsError::Runtime(format!(
                "Invalid JSON response from {} worker: {e} (raw: {})",
                self.engine_id,
                line.trim()
            ))
        })?;

        if !resp.ok {
            let _ = std::fs::remove_file(&tmp_wav);
            return Err(TtsError::Runtime(resp.error.unwrap_or_else(|| {
                format!("{} synthesis failed", self.engine_id)
            })));
        }

        let wav_path = resp.wav_path.map_or(tmp_wav, PathBuf::from);
        let pcm_res = read_pcm_wav(&wav_path);
        let _ = std::fs::remove_file(&wav_path);

        // Schedule idle auto-unload watcher so Python memory is reclaimed after inactivity
        let idle_mins = params.idle_unload_mins.max(1);
        let state_ref = Arc::clone(&self.state);
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(u64::from(idle_mins) * 60)).await;
            let mut lock = state_ref.lock().await;
            if let Some(ref running) = *lock
                && running.last_used.elapsed() >= Duration::from_secs(u64::from(idle_mins) * 60)
                && let Some(mut stale) = lock.take()
            {
                let _ = stale.stdin.write_all(b"{\"cmd\":\"shutdown\"}\n").await;
                let _ = stale.stdin.flush().await;
                let _ = stale.child.kill().await;
                let _ = stale.child.wait().await;
            }
        });

        pcm_res
    }

    fn spawn_worker(
        &self,
        threads: usize,
        hf_token: Option<&str>,
    ) -> Result<RunningSidecar> {
        let py = venv_python_path(&self.data_dir, &self.engine_id);
        if !py.is_file() {
            return Err(TtsError::EngineNotInstalled(self.engine_id.clone()));
        }
        let worker_py = sync_worker_script(&self.data_dir, &self.engine_id)?;
        let threads_str = threads.max(1).to_string();

        let mut cmd = Command::new(&py);
        cmd.arg("-u")
            .arg(&worker_py)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .env("OMP_NUM_THREADS", &threads_str)
            .env("MKL_NUM_THREADS", &threads_str)
            .env("OPENBLAS_NUM_THREADS", &threads_str)
            .env("CUDA_VISIBLE_DEVICES", "");

        if let Some(tok) = hf_token.map(str::trim).filter(|t| !t.is_empty()) {
            cmd.env("HF_TOKEN", tok);
            cmd.env("HUGGING_FACE_HUB_TOKEN", tok);
        }

        let mut child = cmd.spawn().map_err(|e| {
            TtsError::Runtime(format!("failed to start {} worker: {e}", self.engine_id))
        })?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| TtsError::Runtime("sidecar stdin unavailable".into()))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| TtsError::Runtime("sidecar stdout unavailable".into()))?;

        Ok(RunningSidecar {
            child,
            stdin,
            stdout: BufReader::new(stdout),
            last_used: Instant::now(),
        })
    }
}

/// Pure-Rust RIFF/WAVE reader supporting 16-bit PCM and 32-bit IEEE float WAV files.
pub fn read_pcm_wav(path: &Path) -> Result<PcmAudio> {
    let data = std::fs::read(path)
        .map_err(|e| TtsError::Runtime(format!("failed to read WAV {}: {e}", path.display())))?;
    parse_wav_bytes(&data)
}

fn parse_wav_bytes(data: &[u8]) -> Result<PcmAudio> {
    if data.len() < 44 || &data[0..4] != b"RIFF" || &data[8..12] != b"WAVE" {
        return Err(TtsError::Runtime("invalid WAV header from sidecar".into()));
    }

    let mut pos = 12usize;
    let mut audio_format = 1u16;
    let mut channels = 1u16;
    let mut sample_rate = 24_000u32;
    let mut bits_per_sample = 16u16;
    let mut pcm_slice: Option<&[u8]> = None;

    while pos + 8 <= data.len() {
        let chunk_id = &data[pos..pos + 4];
        let chunk_size = u32::from_le_bytes([
            data[pos + 4],
            data[pos + 5],
            data[pos + 6],
            data[pos + 7],
        ]) as usize;
        pos += 8;
        let end = pos.saturating_add(chunk_size).min(data.len());
        let payload = &data[pos..end];

        if chunk_id == b"fmt " && payload.len() >= 16 {
            audio_format = u16::from_le_bytes([payload[0], payload[1]]);
            channels = u16::from_le_bytes([payload[2], payload[3]]).max(1);
            sample_rate =
                u32::from_le_bytes([payload[4], payload[5], payload[6], payload[7]]).max(8_000);
            bits_per_sample = u16::from_le_bytes([payload[14], payload[15]]);
        } else if chunk_id == b"data" {
            pcm_slice = Some(payload);
            break;
        }

        // RIFF chunks are word-aligned
        pos = end + (chunk_size % 2);
    }

    let raw = pcm_slice.ok_or_else(|| TtsError::Runtime("WAV missing data chunk".into()))?;
    let interleaved: Vec<f32> = match (audio_format, bits_per_sample) {
        (1, 16) => raw
            .chunks_exact(2)
            .map(|c| f32::from(i16::from_le_bytes([c[0], c[1]])) / 32768.0)
            .collect(),
        (3, 32) => raw
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect(),
        (fmt, bits) => {
            return Err(TtsError::Runtime(format!(
                "unsupported WAV format {fmt} ({bits}-bit)"
            )));
        }
    };

    let ch = usize::from(channels);
    let mono: Vec<f32> = if ch == 1 {
        interleaved
    } else {
        interleaved
            .chunks_exact(ch)
            .map(|frame| frame.iter().sum::<f32>() / ch as f32)
            .collect()
    };

    if mono.is_empty() {
        return Err(TtsError::Runtime("sidecar produced empty WAV audio".into()));
    }

    Ok(PcmAudio {
        samples: mono,
        sample_rate,
        channels: 1,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_wav_bytes_decodes_mono_pcm16() {
        let mut wav = Vec::new();
        let samples: [i16; 4] = [0, 16384, -16384, 32767];
        let data_len = (samples.len() * 2) as u32;
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&(36 + data_len).to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
        wav.extend_from_slice(&1u16.to_le_bytes()); // mono
        wav.extend_from_slice(&24_000u32.to_le_bytes());
        wav.extend_from_slice(&(24_000u32 * 2).to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&data_len.to_le_bytes());
        for s in samples {
            wav.extend_from_slice(&s.to_le_bytes());
        }

        let pcm = parse_wav_bytes(&wav).expect("valid pcm16 wav");
        assert_eq!(pcm.sample_rate, 24_000);
        assert_eq!(pcm.channels, 1);
        assert_eq!(pcm.samples.len(), 4);
        assert!((pcm.samples[1] - 0.5).abs() < 0.01);
    }
}
