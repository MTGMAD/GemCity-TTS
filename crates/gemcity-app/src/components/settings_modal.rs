use dioxus::prelude::*;
use gemcity_core::CpuProfile;
use gemcity_tts::InstallStatus;

use crate::icons::{Icon, IconKind};
use crate::state::{AppState, SettingsTab};

#[component]
pub fn SettingsModal() -> Element {
    let mut state = use_context::<AppState>();
    if !*state.settings_open.read() {
        return rsx! {};
    }

    let tab = *state.settings_tab.read();
    let settings = state.settings.read().clone();
    let engines = state.engines.read().clone();
    let statuses = state.install_statuses.read().clone();
    let total_cores = std::thread::available_parallelism().map_or(4, std::num::NonZeroUsize::get);
    let effective_threads = settings.effective_cpu_threads();

    rsx! {
        div {
            class: "modal-overlay",
            onclick: move |_| state.settings_open.set(false),

            div {
                class: "modal-window",
                onclick: move |evt| evt.stop_propagation(),

                div { class: "modal-header",
                    div {
                        h2 { "Settings" }
                        div { style: "font-size: 11.5px; color: var(--text-muted); margin-top: 2px;",
                            "Local CPU-first TTS runtimes, model installer, and vault preferences"
                        }
                    }
                    button {
                        class: "ghost-icon-btn",
                        onclick: move |_| state.settings_open.set(false),
                        Icon { kind: IconKind::X, size: 15 }
                    }
                }

                div { class: "modal-tabs",
                    button {
                        class: if tab == SettingsTab::Engines { "modal-tab active" } else { "modal-tab" },
                        onclick: move |_| state.settings_tab.set(SettingsTab::Engines),
                        "TTS Engines & Models"
                    }
                    button {
                        class: if tab == SettingsTab::CpuPerformance { "modal-tab active" } else { "modal-tab" },
                        onclick: move |_| state.settings_tab.set(SettingsTab::CpuPerformance),
                        "CPU & Performance"
                    }
                    button {
                        class: if tab == SettingsTab::VaultExport { "modal-tab active" } else { "modal-tab" },
                        onclick: move |_| state.settings_tab.set(SettingsTab::VaultExport),
                        "Vault & MP3 Defaults"
                    }
                }

                div { class: "modal-body",
                    match tab {
                        SettingsTab::Engines => rsx! {
                            for engine in &engines {
                                {
                                    let status = statuses
                                        .get(&engine.id)
                                        .cloned()
                                        .unwrap_or(InstallStatus::NotInstalled);
                                    let used_mb = state
                                        .engine_disk_mb
                                        .read()
                                        .get(&engine.id)
                                        .copied()
                                        .unwrap_or(0);
                                    let engine_id_install = engine.id.clone();
                                    let engine_id_uninstall = engine.id.clone();
                                    let runtime_badge = engine.runtime_kind.badge_label();
                                    let model_size_sum: u32 = engine
                                        .models
                                        .first()
                                        .map_or(0, |m| m.approx_size_mb);
                                    rsx! {
                                        div { key: "{engine.id}", class: "engine-card",
                                            div { class: "engine-card-top",
                                                div {
                                                    div { style: "display: flex; align-items: center; gap: 7px; flex-wrap: wrap;",
                                                        strong { style: "font-size: 13.5px;", "{engine.name}" }
                                                        span { class: "badge", "{engine.parameter_count}" }
                                                        span { class: "badge badge-cpu", "{runtime_badge}" }
                                                    }
                                                    div { style: "font-size: 12px; color: var(--text-secondary); margin-top: 3px;",
                                                        "{engine.tagline}"
                                                    }
                                                }

                                                div { style: "display: flex; align-items: center; gap: 6px; flex-shrink: 0;",
                                                    match status {
                                                        InstallStatus::Installed => rsx! {
                                                            span { class: "badge badge-cpu",
                                                                Icon { kind: IconKind::Check, size: 12 }
                                                                if used_mb > 0 {
                                                                    "Installed · {used_mb} MB"
                                                                } else {
                                                                    "Installed"
                                                                }
                                                            }
                                                            button {
                                                                class: "btn btn-sm btn-ghost",
                                                                title: "Uninstall model files",
                                                                onclick: move |_| state.uninstall_engine_async(engine_id_uninstall.clone()),
                                                                Icon { kind: IconKind::Trash, size: 12 }
                                                            }
                                                        },
                                                        InstallStatus::Installing { progress_pct, .. } => rsx! {
                                                            button {
                                                                class: "btn btn-sm",
                                                                disabled: true,
                                                                "Installing {progress_pct}%..."
                                                            }
                                                        },
                                                        InstallStatus::NotInstalled => rsx! {
                                                            button {
                                                                class: "btn btn-primary",
                                                                onclick: move |_| state.install_engine_async(engine_id_install.clone()),
                                                                Icon { kind: IconKind::Download, size: 13 }
                                                                "Install"
                                                            }
                                                        },
                                                        InstallStatus::Error(_) => rsx! {
                                                            button {
                                                                class: "btn btn-primary",
                                                                onclick: move |_| state.install_engine_async(engine_id_install.clone()),
                                                                Icon { kind: IconKind::Download, size: 13 }
                                                                "Retry"
                                                            }
                                                        },
                                                    }
                                                }
                                            }

                                            if let InstallStatus::Installing { ref stage, progress_pct } = status {
                                                div { class: "install-progress-wrap",
                                                    div { class: "field-label",
                                                        span { "{stage}" }
                                                        span { "{progress_pct}%" }
                                                    }
                                                    div { class: "install-progress-track",
                                                        div {
                                                            class: "install-progress-fill",
                                                            style: "width: {progress_pct}%;",
                                                        }
                                                    }
                                                }
                                            }

                                            if let InstallStatus::Error(ref err_msg) = status {
                                                div { class: "install-error-note", "{err_msg}" }
                                            }

                                            div { class: "engine-meta-grid",
                                                span { class: "badge", "~{model_size_sum} MB" }
                                                span { class: "badge", "{engine.license_summary}" }
                                                if engine.capabilities.streaming {
                                                    span { class: "badge badge-accent", "Streaming" }
                                                }
                                                if engine.capabilities.zero_shot_voice_cloning {
                                                    span { class: "badge badge-accent", "Voice Cloning" }
                                                }
                                                if !engine.capabilities.paralinguistic_tags.is_empty() {
                                                    span { class: "badge badge-accent", "Emotion Tags" }
                                                }
                                            }

                                            div { style: "font-size: 11.5px; color: var(--text-muted);",
                                                "{engine.cpu_performance_summary}"
                                            }

                                            if let Some(ref caveat) = engine.caveats {
                                                div { class: "caveat-note", "{caveat}" }
                                            }
                                        }
                                    }
                                }
                            }

                            div { class: "studio-section",
                                div { class: "studio-label", "Hugging Face Token (Optional — For Gated Weights)" }
                                div { style: "font-size: 11.5px; color: var(--text-muted);",
                                    "Only required for consent-gated models like Kyutai Pocket TTS voice cloning or Phonon 40M multilingual."
                                }
                                input {
                                    class: "input",
                                    r#type: "password",
                                    placeholder: "hf_...",
                                    value: "{settings.huggingface_token.clone().unwrap_or_default()}",
                                    oninput: move |evt| {
                                        let val = evt.value();
                                        state.settings.write().huggingface_token =
                                            if val.trim().is_empty() { None } else { Some(val) };
                                        state.persist_settings();
                                    },
                                }
                            }

                            {
                                let models_dir = state.tts_manager.read().data_dir().join("models");
                                rsx! {
                                    div { style: "font-size: 11px; color: var(--text-muted); font-family: var(--font-mono); word-break: break-all;",
                                        "Local model cache: {models_dir.display()}"
                                    }
                                }
                            }
                        },

                        SettingsTab::CpuPerformance => rsx! {
                            div { class: "studio-section",
                                div { class: "studio-label",
                                    span { "CPU Thread Budget" }
                                    span { class: "badge badge-cpu", "{effective_threads} of {total_cores} logical cores" }
                                }
                                div { style: "font-size: 12px; color: var(--text-secondary); line-height: 1.5;",
                                    "All engines run cleanly on CPU-only hardware. Pick how aggressively background synthesis can use your CPU."
                                }
                                div { class: "segmented",
                                    for profile in [CpuProfile::Quiet, CpuProfile::Balanced, CpuProfile::Fast] {
                                        button {
                                            key: "{profile.label()}",
                                            class: if settings.cpu_profile == profile && settings.cpu_thread_override.is_none() { "active" } else { "" },
                                            onclick: move |_| {
                                                let mut s = state.settings.write();
                                                s.cpu_profile = profile;
                                                s.cpu_thread_override = None;
                                                drop(s);
                                                state.persist_settings();
                                            },
                                            "{profile.label()} ({profile.compute_threads(total_cores)}t)"
                                        }
                                    }
                                }

                                div { class: "field-group",
                                    label { class: "field-label", "Sidecar Idle Auto-Unload (minutes)" }
                                    input {
                                        class: "input",
                                        r#type: "number",
                                        min: "1",
                                        max: "120",
                                        value: "{settings.sidecar_idle_unload_mins}",
                                        oninput: move |evt| {
                                            if let Ok(mins) = evt.value().parse::<u32>() {
                                                state.settings.write().sidecar_idle_unload_mins = mins.clamp(1, 120);
                                                state.persist_settings();
                                            }
                                        },
                                    }
                                    div { style: "font-size: 11px; color: var(--text-muted);",
                                        "Automatically frees RAM by stopping idle Chatterbox-Nano / Pocket TTS CPU workers."
                                    }
                                }
                            }
                        },

                        SettingsTab::VaultExport => rsx! {
                            div { class: "studio-section",
                                div { class: "studio-label", "Default MP3 Export Behavior" }
                                div { class: "form-grid-2",
                                    div { class: "field-group",
                                        label { class: "field-label", "Default MP3 Bitrate (kbps)" }
                                        select {
                                            class: "select",
                                            value: "{settings.default_mp3_bitrate_kbps}",
                                            onchange: move |evt| {
                                                if let Ok(br) = evt.value().parse::<u16>() {
                                                    state.settings.write().default_mp3_bitrate_kbps = br;
                                                    state.persist_settings();
                                                }
                                            },
                                            for br in [128u16, 192, 256, 320] {
                                                option {
                                                    key: "{br}",
                                                    value: "{br}",
                                                    selected: settings.default_mp3_bitrate_kbps == br,
                                                    "{br} kbps"
                                                }
                                            }
                                        }
                                    }
                                    div { class: "field-group",
                                        label { class: "field-label", "Default Vault Audio Subfolder" }
                                        input {
                                            class: "input",
                                            value: "{settings.default_audio_subfolder}",
                                            oninput: move |evt| {
                                                state.settings.write().default_audio_subfolder = evt.value();
                                                state.persist_settings();
                                            },
                                        }
                                    }
                                }

                                label {
                                    style: "display: flex; align-items: center; gap: 8px; font-size: 12px; color: var(--text-secondary); cursor: pointer;",
                                    input {
                                        r#type: "checkbox",
                                        checked: settings.auto_insert_inline_player,
                                        onchange: move |evt| {
                                            state.settings.write().auto_insert_inline_player = evt.checked();
                                            state.persist_settings();
                                        },
                                    }
                                    "Automatically insert an inline audio player into Markdown after MP3 export"
                                }
                            }
                        },
                    }
                }

                div { class: "modal-footer",
                    span { style: "font-size: 11.5px; color: var(--text-muted);",
                        "Settings save automatically."
                    }
                    button {
                        class: "btn btn-primary",
                        onclick: move |_| state.settings_open.set(false),
                        "Done"
                    }
                }
            }
        }
    }
}
