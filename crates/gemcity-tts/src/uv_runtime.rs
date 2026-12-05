use flate2::read::GzDecoder;
use futures_util::StreamExt;
use reqwest::Client;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use tokio::process::Command;

use crate::error::{Result, TtsError};
use crate::installer::engine_dir;

const POCKET_WORKER_PY: &str = include_str!("workers/pocket_worker.py");
const CHATTERBOX_WORKER_PY: &str = include_str!("workers/chatterbox_worker.py");

/// Returns the path to the isolated Python executable inside `<engine_dir>/.venv`.
pub fn venv_python_path(data_dir: &Path, engine_id: &str) -> PathBuf {
    let venv = engine_dir(data_dir, engine_id).join(".venv");
    if cfg!(target_os = "windows") {
        venv.join("Scripts").join("python.exe")
    } else {
        venv.join("bin").join("python")
    }
}

/// Returns the path to the embedded worker script written during one-click installation.
pub fn worker_script_path(data_dir: &Path, engine_id: &str) -> PathBuf {
    engine_dir(data_dir, engine_id).join("worker.py")
}

/// Ensures the latest embedded `worker.py` script is present on disk (safe to re-sync on launch).
pub fn sync_worker_script(data_dir: &Path, engine_id: &str) -> Result<PathBuf> {
    let script = match engine_id {
        "pocket-tts" => POCKET_WORKER_PY,
        "chatterbox-nano" => CHATTERBOX_WORKER_PY,
        other => return Err(TtsError::UnknownEngine(other.to_string())),
    };
    let dest = worker_script_path(data_dir, engine_id);
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| TtsError::Install(format!("mkdir failed: {e}")))?;
    }
    fs::write(&dest, script)
        .map_err(|e| TtsError::Install(format!("failed to write worker.py: {e}")))?;
    Ok(dest)
}

/// Locates an existing `uv` binary on `PATH` or inside `<data_dir>/bin/`, or downloads
/// Astral's standalone `uv` release automatically (zero system Python required).
pub async fn ensure_uv_binary<F>(data_dir: &Path, on_progress: &F) -> Result<PathBuf>
where
    F: Fn(String, u8) + Send + Sync,
{
    let bin_name = if cfg!(target_os = "windows") {
        "uv.exe"
    } else {
        "uv"
    };
    let local_bin = data_dir.join("bin").join(bin_name);
    if local_bin.is_file() {
        return Ok(local_bin);
    }

    if let Some(sys_uv) = find_on_path(bin_name) {
        return Ok(sys_uv);
    }

    on_progress("Downloading standalone uv runtime manager...".into(), 5);
    let (url, is_zip) = uv_release_url()?;
    let client = Client::builder()
        .user_agent("GemCity-TTS/0.1 (local-cpu-tts)")
        .build()
        .map_err(|e| TtsError::Install(format!("HTTP client error: {e}")))?;

    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| TtsError::Install(format!("failed to download uv from {url}: {e}")))?;

    if !resp.status().is_success() {
        return Err(TtsError::Install(format!(
            "HTTP {} while downloading uv from {url}",
            resp.status()
        )));
    }

    let total = resp.content_length();
    let mut bytes = Vec::with_capacity(total.unwrap_or(16 * 1024 * 1024) as usize);
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| TtsError::Install(format!("uv stream error: {e}")))?;
        bytes.extend_from_slice(&chunk);
    }

    let bin_dir = data_dir.join("bin");
    fs::create_dir_all(&bin_dir)
        .map_err(|e| TtsError::Install(format!("mkdir {} failed: {e}", bin_dir.display())))?;

    if is_zip {
        extract_uv_from_zip(&bytes, bin_name, &local_bin)?;
    } else {
        extract_uv_from_tar_gz(&bytes, bin_name, &local_bin)?;
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perms = fs::Permissions::from_mode(0o755);
        fs::set_permissions(&local_bin, perms)
            .map_err(|e| TtsError::Install(format!("chmod +x uv failed: {e}")))?;
    }

    Ok(local_bin)
}

/// Runs a complete one-click CPU-only installation for `pocket-tts` or `chatterbox-nano`:
/// 1. Ensures standalone `uv` binary
/// 2. Creates isolated Python 3.11 virtualenv (`<engine_dir>/.venv`)
/// 3. Installs CPU-only `PyTorch` wheels (`--index-url https://download.pytorch.org/whl/cpu`)
/// 4. Installs the engine package + embedded `worker.py`
/// 5. Writes `.venv-ready` marker
pub async fn install_uv_engine<F>(
    data_dir: &Path,
    engine_id: &str,
    hf_token: Option<&str>,
    on_progress: &F,
) -> Result<()>
where
    F: Fn(String, u8) + Send + Sync,
{
    let uv = ensure_uv_binary(data_dir, on_progress).await?;
    let root = engine_dir(data_dir, engine_id);
    fs::create_dir_all(&root).map_err(|e| TtsError::Install(format!("mkdir failed: {e}")))?;

    let venv_dir = root.join(".venv");
    on_progress("Provisioning isolated Python 3.11 environment (via uv)...".into(), 15);
    run_uv_command(
        &uv,
        &[
            "venv",
            "--python",
            "3.11",
            "--clear",
            &venv_dir.to_string_lossy(),
        ],
        hf_token,
    )
    .await?;

    let py = venv_python_path(data_dir, engine_id);
    let py_str = py.to_string_lossy().into_owned();
    let cpu_torch_index = "https://download.pytorch.org/whl/cpu";

    match engine_id {
        "pocket-tts" => {
            on_progress(
                "Installing CPU-only PyTorch wheels (zero GPU/CUDA bloat)...".into(),
                35,
            );
            run_uv_command(
                &uv,
                &[
                    "pip",
                    "install",
                    "--python",
                    &py_str,
                    "torch",
                    "torchaudio",
                    "--index-url",
                    cpu_torch_index,
                ],
                hf_token,
            )
            .await?;

            on_progress("Installing Kyutai Pocket TTS (100M CPU)...".into(), 70);
            run_uv_command(
                &uv,
                &[
                    "pip",
                    "install",
                    "--python",
                    &py_str,
                    "--extra-index-url",
                    cpu_torch_index,
                    "--index-strategy",
                    "unsafe-best-match",
                    "pocket-tts",
                    "numpy",
                    "scipy",
                ],
                hf_token,
            )
            .await?;
        }
        "chatterbox-nano" => {
            on_progress(
                "Installing CPU-only PyTorch 2.6 wheels (zero GPU/CUDA bloat)...".into(),
                32,
            );
            run_uv_command(
                &uv,
                &[
                    "pip",
                    "install",
                    "--python",
                    &py_str,
                    "torch==2.6.0",
                    "torchaudio==2.6.0",
                    "--index-url",
                    cpu_torch_index,
                ],
                hf_token,
            )
            .await?;

            on_progress(
                "Installing Chatterbox-Nano (110M CPU + emotion tags)...".into(),
                66,
            );
            let source_zip = "https://github.com/resemble-ai/chatterbox/archive/refs/heads/master.zip";
            let source_res = run_uv_command(
                &uv,
                &[
                    "pip",
                    "install",
                    "--python",
                    &py_str,
                    "--extra-index-url",
                    cpu_torch_index,
                    "--index-strategy",
                    "unsafe-best-match",
                    source_zip,
                    "numpy",
                    "scipy",
                ],
                hf_token,
            )
            .await;

            if let Err(first_err) = source_res {
                tracing::warn!(
                    "Chatterbox GitHub source zip install failed ({first_err}); retrying via PyPI `chatterbox-tts`"
                );
                on_progress("Retrying Chatterbox install via PyPI...".into(), 75);
                run_uv_command(
                    &uv,
                    &[
                        "pip",
                        "install",
                        "--python",
                        &py_str,
                        "--extra-index-url",
                        cpu_torch_index,
                        "--index-strategy",
                        "unsafe-best-match",
                        "chatterbox-tts",
                        "numpy",
                        "scipy",
                    ],
                    hf_token,
                )
                .await?;
            }
        }
        other => return Err(TtsError::UnknownEngine(other.to_string())),
    }

    on_progress("Writing local CPU worker & verifying Python runtime...".into(), 92);
    sync_worker_script(data_dir, engine_id)?;

    // Quick import check to confirm the venv is healthy before marking ready
    let check_import = match engine_id {
        "pocket-tts" => "import torch, pocket_tts; print('ok')",
        "chatterbox-nano" => "import torch, chatterbox; print('ok')",
        _ => "print('ok')",
    };
    let verify_out = Command::new(&py)
        .args(["-c", check_import])
        .output()
        .await
        .map_err(|e| TtsError::Install(format!("failed to verify venv python: {e}")))?;

    if !verify_out.status.success() {
        let stderr = String::from_utf8_lossy(&verify_out.stderr);
        return Err(TtsError::Install(format!(
            "Environment import verification failed: {}",
            trim_error_tail(&stderr)
        )));
    }

    fs::write(root.join(".venv-ready"), b"ready\n")
        .map_err(|e| TtsError::Install(format!("failed to write .venv-ready: {e}")))?;
    on_progress("Installed & ready on CPU".into(), 100);
    Ok(())
}

async fn run_uv_command(uv: &Path, args: &[&str], hf_token: Option<&str>) -> Result<()> {
    let mut cmd = Command::new(uv);
    cmd.args(args);
    cmd.env("UV_LINK_MODE", "copy");
    if let Some(tok) = hf_token.map(str::trim).filter(|t| !t.is_empty()) {
        cmd.env("HF_TOKEN", tok);
        cmd.env("HUGGING_FACE_HUB_TOKEN", tok);
    }

    let output = cmd
        .output()
        .await
        .map_err(|e| TtsError::Install(format!("failed to execute `{}`: {e}", uv.display())))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let combined = if stderr.trim().is_empty() {
            stdout.as_ref()
        } else {
            stderr.as_ref()
        };
        return Err(TtsError::Install(format!(
            "uv {} failed: {}",
            args.first().copied().unwrap_or_default(),
            trim_error_tail(combined)
        )));
    }
    Ok(())
}

fn trim_error_tail(text: &str) -> String {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let tail_start = lines.len().saturating_sub(6);
    lines[tail_start..].join(" | ")
}

fn find_on_path(bin_name: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(bin_name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn uv_release_url() -> Result<(String, bool)> {
    let base = "https://github.com/astral-sh/uv/releases/latest/download";
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => Ok((format!("{base}/uv-x86_64-unknown-linux-gnu.tar.gz"), false)),
        ("linux", "aarch64") => Ok((format!("{base}/uv-aarch64-unknown-linux-gnu.tar.gz"), false)),
        ("macos", "aarch64") => Ok((format!("{base}/uv-aarch64-apple-darwin.tar.gz"), false)),
        ("macos", "x86_64") => Ok((format!("{base}/uv-x86_64-apple-darwin.tar.gz"), false)),
        ("windows", "x86_64") => Ok((format!("{base}/uv-x86_64-pc-windows-msvc.zip"), true)),
        ("windows", "aarch64") => Ok((format!("{base}/uv-aarch64-pc-windows-msvc.zip"), true)),
        (os, arch) => Err(TtsError::Install(format!(
            "Unsupported platform for automatic uv download: {os}/{arch}. Install `uv` manually and retry."
        ))),
    }
}

fn extract_uv_from_tar_gz(archive_bytes: &[u8], bin_name: &str, dest: &Path) -> Result<()> {
    let gz = GzDecoder::new(Cursor::new(archive_bytes));
    let mut archive = tar::Archive::new(gz);
    let entries = archive
        .entries()
        .map_err(|e| TtsError::Install(format!("corrupt uv tar.gz: {e}")))?;

    for entry_res in entries {
        let mut entry =
            entry_res.map_err(|e| TtsError::Install(format!("tar entry error: {e}")))?;
        let path = entry
            .path()
            .map_err(|e| TtsError::Install(format!("tar path error: {e}")))?;
        if path.file_name().and_then(|n| n.to_str()) == Some(bin_name) {
            let tmp = dest.with_extension("gemcity-part");
            let mut out = fs::File::create(&tmp)
                .map_err(|e| TtsError::Install(format!("create uv failed: {e}")))?;
            std::io::copy(&mut entry, &mut out)
                .map_err(|e| TtsError::Install(format!("extract uv failed: {e}")))?;
            drop(out);
            fs::rename(&tmp, dest)
                .map_err(|e| TtsError::Install(format!("rename uv failed: {e}")))?;
            return Ok(());
        }
    }
    Err(TtsError::Install(format!(
        "Could not locate `{bin_name}` inside downloaded uv archive"
    )))
}

fn extract_uv_from_zip(archive_bytes: &[u8], bin_name: &str, dest: &Path) -> Result<()> {
    let mut archive = zip::ZipArchive::new(Cursor::new(archive_bytes))
        .map_err(|e| TtsError::Install(format!("corrupt uv zip: {e}")))?;

    for idx in 0..archive.len() {
        let mut file = archive
            .by_index(idx)
            .map_err(|e| TtsError::Install(format!("zip entry error: {e}")))?;
        let name = file.name().to_string();
        if Path::new(&name).file_name().and_then(|n| n.to_str()) == Some(bin_name) {
            let tmp = dest.with_extension("gemcity-part");
            let mut out = fs::File::create(&tmp)
                .map_err(|e| TtsError::Install(format!("create uv.exe failed: {e}")))?;
            std::io::copy(&mut file, &mut out)
                .map_err(|e| TtsError::Install(format!("extract uv.exe failed: {e}")))?;
            drop(out);
            let _ = fs::remove_file(dest);
            fs::rename(&tmp, dest)
                .map_err(|e| TtsError::Install(format!("rename uv.exe failed: {e}")))?;
            return Ok(());
        }
    }
    Err(TtsError::Install(format!(
        "Could not locate `{bin_name}` inside downloaded uv zip"
    )))
}
