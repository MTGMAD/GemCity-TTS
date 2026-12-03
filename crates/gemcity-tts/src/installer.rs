use futures_util::StreamExt;
use reqwest::Client;
use std::fs;
use std::path::{Path, PathBuf};
use tokio::io::AsyncWriteExt;

use crate::catalog::InstallStatus;
use crate::error::{Result, TtsError};

/// Hugging Face download spec for a single model or voice file.
#[derive(Debug, Clone)]
pub struct DownloadFileSpec {
    pub url: String,
    pub rel_dest: String,
    pub label: String,
}

/// Returns the local directory where an engine's weights/runtime live inside `data_dir`.
pub fn engine_dir(data_dir: &Path, engine_id: &str) -> PathBuf {
    data_dir.join("models").join(engine_id)
}

/// Inspects local disk to determine whether an engine's required CPU model files are installed.
pub fn detect_install_status(data_dir: &Path, engine_id: &str) -> InstallStatus {
    let dir = engine_dir(data_dir, engine_id);
    let ready = match engine_id {
        "phonon-31m" => {
            dir.join("config.json").is_file()
                && dir.join("tokenizer.json").is_file()
                && dir.join("model.q8.gguf").is_file()
                && dir.join("default-voice.safetensors").is_file()
        }
        "kokoro-82m" => {
            dir.join("model_quantized.onnx").is_file()
                && dir.join("tokenizer.json").is_file()
                && dir.join("voices").join("af_heart.bin").is_file()
        }
        "pocket-tts" | "chatterbox-nano" => dir.join(".venv-ready").is_file(),
        _ => false,
    };

    if ready {
        InstallStatus::Installed
    } else {
        InstallStatus::NotInstalled
    }
}

/// Returns total disk usage in megabytes for an installed engine folder.
pub fn disk_usage_mb(data_dir: &Path, engine_id: &str) -> u64 {
    let dir = engine_dir(data_dir, engine_id);
    let bytes = dir_size_bytes(&dir);
    bytes.div_ceil(1_048_576)
}

fn dir_size_bytes(path: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    let mut total = 0_u64;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            total = total.saturating_add(dir_size_bytes(&p));
        } else if let Ok(meta) = entry.metadata() {
            total = total.saturating_add(meta.len());
        }
    }
    total
}

/// Returns the exact Hugging Face files required for a one-click CPU install of `engine_id`.
pub fn required_files_for_engine(engine_id: &str) -> Result<Vec<DownloadFileSpec>> {
    match engine_id {
        "phonon-31m" => {
            let base = "https://huggingface.co/gradium/phonon-31m-en/resolve/main";
            Ok(vec![
                DownloadFileSpec {
                    url: format!("{base}/config.json"),
                    rel_dest: "config.json".into(),
                    label: "Phonon config.json".into(),
                },
                DownloadFileSpec {
                    url: format!("{base}/tokenizer.json"),
                    rel_dest: "tokenizer.json".into(),
                    label: "Phonon tokenizer.json".into(),
                },
                DownloadFileSpec {
                    url: format!("{base}/default-voice.safetensors"),
                    rel_dest: "default-voice.safetensors".into(),
                    label: "Phonon default voice".into(),
                },
                DownloadFileSpec {
                    url: format!("{base}/model.q8.gguf"),
                    rel_dest: "model.q8.gguf".into(),
                    label: "Phonon 31M q8 CPU model (~64 MB)".into(),
                },
            ])
        }
        "kokoro-82m" => {
            let base = "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/main";
            Ok(vec![
                DownloadFileSpec {
                    url: format!("{base}/tokenizer.json"),
                    rel_dest: "tokenizer.json".into(),
                    label: "Kokoro tokenizer.json".into(),
                },
                DownloadFileSpec {
                    url: format!("{base}/voices/af_heart.bin"),
                    rel_dest: "voices/af_heart.bin".into(),
                    label: "Voice: Heart (US Female)".into(),
                },
                DownloadFileSpec {
                    url: format!("{base}/voices/af_bella.bin"),
                    rel_dest: "voices/af_bella.bin".into(),
                    label: "Voice: Bella (US Female)".into(),
                },
                DownloadFileSpec {
                    url: format!("{base}/voices/am_michael.bin"),
                    rel_dest: "voices/am_michael.bin".into(),
                    label: "Voice: Michael (US Male)".into(),
                },
                DownloadFileSpec {
                    url: format!("{base}/voices/bf_emma.bin"),
                    rel_dest: "voices/bf_emma.bin".into(),
                    label: "Voice: Emma (UK Female)".into(),
                },
                DownloadFileSpec {
                    url: format!("{base}/voices/bm_george.bin"),
                    rel_dest: "voices/bm_george.bin".into(),
                    label: "Voice: George (UK Male)".into(),
                },
                DownloadFileSpec {
                    url: format!("{base}/onnx/model_quantized.onnx"),
                    rel_dest: "model_quantized.onnx".into(),
                    label: "Kokoro-82M ONNX CPU model (~92 MB)".into(),
                },
            ])
        }
        "pocket-tts" | "chatterbox-nano" => Err(TtsError::Install(
            "Managed `uv` CPU PyTorch sidecar installation for Pocket TTS & Chatterbox-Nano arrives in Phase 4."
                .into(),
        )),
        other => Err(TtsError::UnknownEngine(other.to_string())),
    }
}

/// Downloads a single Kokoro preset voice `.bin` on demand if not already cached locally.
pub async fn ensure_kokoro_voice(
    data_dir: &Path,
    voice_id: &str,
    hf_token: Option<&str>,
) -> Result<PathBuf> {
    let dest = engine_dir(data_dir, "kokoro-82m")
        .join("voices")
        .join(format!("{voice_id}.bin"));
    if dest.is_file() {
        return Ok(dest);
    }
    let url = format!(
        "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/main/voices/{voice_id}.bin"
    );
    let client = build_http_client()?;
    download_file_atomic(&client, &url, &dest, hf_token, |_| {}).await?;
    Ok(dest)
}

/// Executes a one-click CPU-first installation for `engine_id`, streaming download progress
/// into `on_progress(stage_label, overall_percent)`.
pub async fn install_engine_with_progress<F>(
    data_dir: &Path,
    engine_id: &str,
    hf_token: Option<&str>,
    on_progress: F,
) -> Result<()>
where
    F: Fn(String, u8) + Send + Sync,
{
    let files = required_files_for_engine(engine_id)?;
    let root = engine_dir(data_dir, engine_id);
    fs::create_dir_all(&root).map_err(|e| TtsError::Install(format!("mkdir failed: {e}")))?;

    let client = build_http_client()?;
    let total_files = files.len().max(1);

    for (idx, spec) in files.iter().enumerate() {
        let dest = root.join(&spec.rel_dest);
        let base_pct = ((idx * 100) / total_files) as u8;
        let span_pct = (100 / total_files).max(1) as u8;

        if dest.is_file() {
            on_progress(format!("Verified {}", spec.label), (base_pct + span_pct).min(99));
            continue;
        }

        on_progress(format!("Downloading {}...", spec.label), base_pct);
        let label = spec.label.clone();
        download_file_atomic(&client, &spec.url, &dest, hf_token, |file_pct| {
            let overall = base_pct.saturating_add(
                ((u16::from(file_pct) * u16::from(span_pct)) / 100) as u8,
            );
            on_progress(format!("Downloading {label} ({file_pct}%)"), overall.min(99));
        })
        .await?;
    }

    on_progress("Installed & ready on CPU".into(), 100);
    Ok(())
}

/// Removes an engine's downloaded model directory to reclaim disk space.
pub fn uninstall_engine(data_dir: &Path, engine_id: &str) -> Result<()> {
    let dir = engine_dir(data_dir, engine_id);
    if dir.exists() {
        fs::remove_dir_all(&dir)
            .map_err(|e| TtsError::Install(format!("failed to remove {}: {e}", dir.display())))?;
    }
    Ok(())
}

fn build_http_client() -> Result<Client> {
    Client::builder()
        .user_agent("GemCity-TTS/0.1 (local-cpu-tts)")
        .build()
        .map_err(|e| TtsError::Install(format!("HTTP client error: {e}")))
}

async fn download_file_atomic<F>(
    client: &Client,
    url: &str,
    dest: &Path,
    hf_token: Option<&str>,
    on_pct: F,
) -> Result<()>
where
    F: Fn(u8),
{
    if let Some(parent) = dest.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| TtsError::Install(format!("mkdir failed: {e}")))?;
    }

    let mut req = client.get(url);
    if let Some(token) = hf_token.map(str::trim).filter(|t| !t.is_empty()) {
        req = req.bearer_auth(token);
    }

    let resp = req
        .send()
        .await
        .map_err(|e| TtsError::Install(format!("download request failed for {url}: {e}")))?;

    if !resp.status().is_success() {
        return Err(TtsError::Install(format!(
            "HTTP {} while downloading {url}",
            resp.status()
        )));
    }

    let total_bytes = resp.content_length();
    let part_path = dest.with_extension("gemcity-part");
    let mut file = tokio::fs::File::create(&part_path)
        .await
        .map_err(|e| TtsError::Install(format!("cannot create {}: {e}", part_path.display())))?;

    let mut stream = resp.bytes_stream();
    let mut downloaded: u64 = 0;
    let mut last_pct: u8 = 0;

    while let Some(chunk_res) = stream.next().await {
        let chunk = chunk_res
            .map_err(|e| TtsError::Install(format!("stream read error for {url}: {e}")))?;
        file.write_all(&chunk)
            .await
            .map_err(|e| TtsError::Install(format!("disk write error: {e}")))?;
        downloaded = downloaded.saturating_add(chunk.len() as u64);

        if let Some(total) = total_bytes
            && total > 0
        {
            let pct = ((downloaded.saturating_mul(100)) / total).min(100) as u8;
            if pct >= last_pct.saturating_add(2) || pct == 100 {
                last_pct = pct;
                on_pct(pct);
            }
        }
    }

    file.flush()
        .await
        .map_err(|e| TtsError::Install(format!("disk flush error: {e}")))?;
    drop(file);

    tokio::fs::rename(&part_path, dest)
        .await
        .map_err(|e| TtsError::Install(format!("rename failed: {e}")))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn detect_install_status_tracks_phonon_and_kokoro_files() {
        let dir = tempdir().expect("tempdir");
        assert_eq!(
            detect_install_status(dir.path(), "phonon-31m"),
            InstallStatus::NotInstalled
        );
        let p_dir = engine_dir(dir.path(), "phonon-31m");
        fs::create_dir_all(&p_dir).expect("mkdir");
        for name in [
            "config.json",
            "tokenizer.json",
            "model.q8.gguf",
            "default-voice.safetensors",
        ] {
            fs::write(p_dir.join(name), b"stub").expect("write");
        }
        assert_eq!(
            detect_install_status(dir.path(), "phonon-31m"),
            InstallStatus::Installed
        );

        uninstall_engine(dir.path(), "phonon-31m").expect("uninstall");
        assert_eq!(
            detect_install_status(dir.path(), "phonon-31m"),
            InstallStatus::NotInstalled
        );
    }

    #[test]
    fn required_files_list_is_valid_for_native_engines() {
        let phonon = required_files_for_engine("phonon-31m").expect("phonon files");
        assert_eq!(phonon.len(), 4);
        assert!(phonon.iter().any(|f| f.rel_dest == "model.q8.gguf"));

        let kokoro = required_files_for_engine("kokoro-82m").expect("kokoro files");
        assert!(kokoro.iter().any(|f| f.rel_dest == "model_quantized.onnx"));
        assert!(kokoro.iter().any(|f| f.rel_dest == "voices/af_heart.bin"));
    }
}
