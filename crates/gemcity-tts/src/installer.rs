use futures_util::StreamExt;
use reqwest::Client;
use serde::Deserialize;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use tokio::io::AsyncWriteExt;

use crate::catalog::InstallStatus;
use crate::error::{Result, TtsError};
use crate::uv_runtime;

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

/// Returns the platform-native ONNX Runtime dynamic library filename.
pub fn onnxruntime_lib_filename() -> &'static str {
    if cfg!(target_os = "windows") {
        "onnxruntime.dll"
    } else if cfg!(target_os = "macos") {
        "libonnxruntime.dylib"
    } else {
        "libonnxruntime.so"
    }
}

/// Returns the managed local path where `GemCity` stores ONNX Runtime for Kokoro-82M.
pub fn kokoro_ort_dylib_path(data_dir: &Path) -> PathBuf {
    engine_dir(data_dir, "kokoro-82m")
        .join("runtime")
        .join(onnxruntime_lib_filename())
}

/// Searches `GemCity`'s managed cache, `ORT_DYLIB_PATH`, and common OS library directories
/// for an already-available ONNX Runtime shared library.
pub fn find_existing_ort_dylib(data_dir: &Path) -> Option<PathBuf> {
    let managed = kokoro_ort_dylib_path(data_dir);
    if managed.is_file() {
        return Some(managed);
    }

    if let Ok(env_path) = std::env::var("ORT_DYLIB_PATH") {
        let p = PathBuf::from(env_path.trim());
        if p.is_file() {
            return Some(p);
        }
    }

    let name = onnxruntime_lib_filename();
    let system_dirs: &[&str] = if cfg!(target_os = "linux") {
        &[
            "/usr/lib",
            "/usr/local/lib",
            "/usr/lib/x86_64-linux-gnu",
            "/usr/lib/aarch64-linux-gnu",
            "/usr/lib64",
        ]
    } else if cfg!(target_os = "macos") {
        &["/opt/homebrew/lib", "/usr/local/lib"]
    } else {
        &[]
    };

    for dir in system_dirs {
        let candidate = Path::new(dir).join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    None
}

/// Ensures the ONNX Runtime CPU shared library (`libonnxruntime.so` / `onnxruntime.dll` /
/// `libonnxruntime.dylib`) is available locally for Kokoro-82M.
///
/// If not already present on the machine, automatically downloads the official Microsoft
/// `onnxruntime` CPU wheel from `PyPI` (or falls back to Microsoft's `NuGet` package) and
/// extracts the native shared library into `<data_dir>/models/kokoro-82m/runtime/`.
pub async fn ensure_onnxruntime_dylib<F>(data_dir: &Path, on_progress: F) -> Result<PathBuf>
where
    F: Fn(String, u8) + Send + Sync,
{
    if let Some(existing) = find_existing_ort_dylib(data_dir) {
        return Ok(existing);
    }

    let dest_dir = engine_dir(data_dir, "kokoro-82m").join("runtime");
    fs::create_dir_all(&dest_dir)
        .map_err(|e| TtsError::Install(format!("mkdir {} failed: {e}", dest_dir.display())))?;

    let client = build_http_client()?;

    on_progress("Fetching ONNX Runtime CPU shared library...".into(), 82);
    if let Ok(wheel_url) = resolve_pypi_onnxruntime_wheel_url(&client).await {
        match download_bytes_with_progress(&client, &wheel_url, |pct| {
            let overall = 82_u8.saturating_add((u16::from(pct) * 14 / 100) as u8);
            on_progress(
                format!("Downloading ONNX Runtime CPU library ({pct}%)"),
                overall.min(97),
            );
        })
        .await
        {
            Ok(bytes) => {
                if let Ok(extracted) = extract_ort_from_zip_archive(&bytes, &dest_dir) {
                    return Ok(extracted);
                }
            }
            Err(err) => {
                tracing::warn!("PyPI ONNX Runtime wheel download failed ({err}); trying NuGet fallback");
            }
        }
    }

    // Fallback: official Microsoft NuGet CPU package (contains Linux/Windows/macOS native libs)
    let nuget_url = "https://api.nuget.org/v3-flatcontainer/microsoft.ml.onnxruntime/1.22.0/microsoft.ml.onnxruntime.1.22.0.nupkg";
    on_progress("Downloading ONNX Runtime CPU package (NuGet)...".into(), 85);
    let nupkg_bytes = download_bytes_with_progress(&client, nuget_url, |pct| {
        let overall = 85_u8.saturating_add((u16::from(pct) * 12 / 100) as u8);
        on_progress(
            format!("Downloading ONNX Runtime CPU library ({pct}%)"),
            overall.min(98),
        );
    })
    .await?;

    extract_ort_from_zip_archive(&nupkg_bytes, &dest_dir)
}

#[derive(Debug, Deserialize)]
struct PyPiReleaseInfo {
    urls: Vec<PyPiUrlEntry>,
}

#[derive(Debug, Deserialize)]
struct PyPiUrlEntry {
    filename: String,
    url: String,
    packagetype: String,
}

async fn resolve_pypi_onnxruntime_wheel_url(client: &Client) -> Result<String> {
    let resp = client
        .get("https://pypi.org/pypi/onnxruntime/json")
        .send()
        .await
        .map_err(|e| TtsError::Install(format!("PyPI lookup failed: {e}")))?;

    if !resp.status().is_success() {
        return Err(TtsError::Install(format!(
            "PyPI onnxruntime lookup returned HTTP {}",
            resp.status()
        )));
    }

    let info: PyPiReleaseInfo = resp
        .json()
        .await
        .map_err(|e| TtsError::Install(format!("PyPI JSON parse failed: {e}")))?;

    let (os_tag, arch_tag) = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => ("manylinux", "x86_64"),
        ("linux", "aarch64") => ("manylinux", "aarch64"),
        ("windows", "x86_64") => ("win", "amd64"),
        ("windows", "aarch64") => ("win", "arm64"),
        ("macos", "aarch64") => ("macosx", "arm64"),
        ("macos", "x86_64") => ("macosx", "x86_64"),
        (os, arch) => {
            return Err(TtsError::Install(format!(
                "No ONNX Runtime wheel selector for {os}/{arch}"
            )));
        }
    };

    info.urls
        .into_iter()
        .find(|u| {
            u.packagetype == "bdist_wheel"
                && u.filename.contains(os_tag)
                && u.filename.contains(arch_tag)
        })
        .map(|u| u.url)
        .ok_or_else(|| {
            TtsError::Install(format!(
                "No matching ONNX Runtime CPU wheel found on PyPI for {os_tag}/{arch_tag}"
            ))
        })
}

fn nuget_rid_prefix() -> &'static str {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "runtimes/linux-x64/native/",
        ("linux", "aarch64") => "runtimes/linux-arm64/native/",
        ("windows", "x86_64") => "runtimes/win-x64/native/",
        ("windows", "aarch64") => "runtimes/win-arm64/native/",
        ("macos", "aarch64") => "runtimes/osx-arm64/native/",
        ("macos", "x86_64") => "runtimes/osx-x64/native/",
        _ => "runtimes/",
    }
}

fn extract_ort_from_zip_archive(bytes: &[u8], dest_dir: &Path) -> Result<PathBuf> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes))
        .map_err(|e| TtsError::Install(format!("corrupt ONNX Runtime archive: {e}")))?;

    let target_name = onnxruntime_lib_filename();
    let rid_prefix = nuget_rid_prefix();
    let mut primary_out: Option<PathBuf> = None;

    for idx in 0..archive.len() {
        let mut entry = archive
            .by_index(idx)
            .map_err(|e| TtsError::Install(format!("archive entry error: {e}")))?;
        let name = entry.name().replace('\\', "/");
        if entry.is_dir() {
            continue;
        }

        let in_pypi_capi = name.starts_with("onnxruntime/capi/");
        let in_nuget_native = name.starts_with(rid_prefix);
        if !in_pypi_capi && !in_nuget_native {
            continue;
        }

        let Some(base) = name.rsplit('/').next() else {
            continue;
        };

        let is_primary = match std::env::consts::OS {
            "windows" => base.eq_ignore_ascii_case("onnxruntime.dll"),
            "macos" => {
                base == "libonnxruntime.dylib"
                    || (base.starts_with("libonnxruntime.")
                        && Path::new(base)
                            .extension()
                            .is_some_and(|ext| ext.eq_ignore_ascii_case("dylib")))
            }
            _ => base == "libonnxruntime.so" || base.starts_with("libonnxruntime.so."),
        };

        let is_providers_helper = base.contains("onnxruntime_providers_shared");

        if !is_primary && !is_providers_helper {
            continue;
        }

        let out_filename = if is_primary { target_name } else { base };
        let out_path = dest_dir.join(out_filename);
        let tmp_path = out_path.with_extension("gemcity-part");

        let mut out_file = fs::File::create(&tmp_path)
            .map_err(|e| TtsError::Install(format!("cannot create {}: {e}", tmp_path.display())))?;
        std::io::copy(&mut entry, &mut out_file)
            .map_err(|e| TtsError::Install(format!("extract ORT lib failed: {e}")))?;
        drop(out_file);

        let _ = fs::remove_file(&out_path);
        fs::rename(&tmp_path, &out_path)
            .map_err(|e| TtsError::Install(format!("rename ORT lib failed: {e}")))?;

        // On Linux, also keep the versioned SONAME filename if it differed (e.g. libonnxruntime.so.1.22.0)
        if is_primary && base != target_name {
            let _ = fs::copy(&out_path, dest_dir.join(base));
        }

        if is_primary {
            primary_out = Some(out_path);
        }
    }

    primary_out.ok_or_else(|| {
        TtsError::Install(format!(
            "Downloaded ONNX Runtime archive did not contain `{target_name}`"
        ))
    })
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
        "pocket-tts" | "chatterbox-nano" => {
            dir.join(".venv-ready").is_file()
                && uv_runtime::venv_python_path(data_dir, engine_id).is_file()
        }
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

/// Returns the exact Hugging Face files required for a one-click CPU install of native engines.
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

/// Executes a one-click CPU-first installation for any of the 4 supported engines,
/// streaming progress into `on_progress(stage_label, overall_percent)`.
pub async fn install_engine_with_progress<F>(
    data_dir: &Path,
    engine_id: &str,
    hf_token: Option<&str>,
    on_progress: F,
) -> Result<()>
where
    F: Fn(String, u8) + Send + Sync,
{
    if matches!(engine_id, "pocket-tts" | "chatterbox-nano") {
        return uv_runtime::install_uv_engine(data_dir, engine_id, hf_token, &on_progress).await;
    }

    let files = required_files_for_engine(engine_id)?;
    let root = engine_dir(data_dir, engine_id);
    fs::create_dir_all(&root).map_err(|e| TtsError::Install(format!("mkdir failed: {e}")))?;

    let client = build_http_client()?;
    let total_files = files.len().max(1);
    let max_file_pct: usize = if engine_id == "kokoro-82m" { 80 } else { 99 };

    for (idx, spec) in files.iter().enumerate() {
        let dest = root.join(&spec.rel_dest);
        let base_pct = ((idx * max_file_pct) / total_files) as u8;
        let span_pct = (max_file_pct / total_files).max(1) as u8;

        if dest.is_file() {
            on_progress(
                format!("Verified {}", spec.label),
                (base_pct + span_pct).min(max_file_pct as u8),
            );
            continue;
        }

        on_progress(format!("Downloading {}...", spec.label), base_pct);
        let label = spec.label.clone();
        download_file_atomic(&client, &spec.url, &dest, hf_token, |file_pct| {
            let overall = base_pct
                .saturating_add(((u16::from(file_pct) * u16::from(span_pct)) / 100) as u8);
            on_progress(
                format!("Downloading {label} ({file_pct}%)"),
                overall.min(max_file_pct as u8),
            );
        })
        .await?;
    }

    if engine_id == "kokoro-82m" {
        ensure_onnxruntime_dylib(data_dir, &on_progress).await?;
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

async fn download_bytes_with_progress<F>(client: &Client, url: &str, on_pct: F) -> Result<Vec<u8>>
where
    F: Fn(u8),
{
    let resp = client
        .get(url)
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
    let mut out = Vec::with_capacity(total_bytes.unwrap_or(10 * 1024 * 1024) as usize);
    let mut stream = resp.bytes_stream();
    let mut downloaded: u64 = 0;
    let mut last_pct: u8 = 0;

    while let Some(chunk_res) = stream.next().await {
        let chunk = chunk_res
            .map_err(|e| TtsError::Install(format!("stream read error for {url}: {e}")))?;
        out.extend_from_slice(&chunk);
        downloaded = downloaded.saturating_add(chunk.len() as u64);

        if let Some(total) = total_bytes
            && total > 0
        {
            let pct = ((downloaded.saturating_mul(100)) / total).min(100) as u8;
            if pct >= last_pct.saturating_add(3) || pct == 100 {
                last_pct = pct;
                on_pct(pct);
            }
        }
    }

    Ok(out)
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

    let _ = tokio::fs::remove_file(dest).await;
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
