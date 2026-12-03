use dioxus::prelude::*;
use gemcity_tts::InstallStatus;

use crate::icons::{Icon, IconKind};
use crate::state::{AppState, SettingsTab};

#[component]
pub fn TtsSidebar() -> Element {
    let mut state = use_context::<AppState>();
    let settings = state.settings.read().clone();
    let engines = state.engines.read().clone();
    let statuses = state.install_statuses.read().clone();
    let ref_audio = state.reference_audio_path.read().clone();

    let active_engine = engines
        .iter()
        .find(|e| e.id == settings.active_engine_id)
        .or_else(|| engines.first())
        .cloned();

    let active_status = active_engine
        .as_ref()
        .and_then(|e| statuses.get(&e.id))
        .cloned()
        .unwrap_or(InstallStatus::NotInstalled);

    let cpu_threads = settings.effective_cpu_threads();
    let total_cores = std::thread::available_parallelism().map_or(4, std::num::NonZeroUsize::get);

    let right_width = settings.right_sidebar_width_px.clamp(240.0, 560.0);

    rsx! {
        aside { class: "right-sidebar", style: "width: {right_width:.0}px;",
            div { class: "sidebar-header",
                span { class: "sidebar-title", "TTS Studio" }
                button {
                    class: "btn btn-sm btn-ghost",
                    onclick: move |_| {
                        state.settings_tab.set(SettingsTab::Engines);
                        state.settings_open.set(true);
                    },
                    Icon { kind: IconKind::Download, size: 13 }
                    "Models"
                }
            }

            div { class: "tts-scroll",
                // Engine & Voice Selection
                div { class: "studio-section",
                    div { class: "studio-label",
                        span { "Engine" }
                        match active_status {
                            InstallStatus::Installed => rsx! { span { class: "badge badge-cpu", "Ready" } },
                            InstallStatus::Installing { progress_pct, .. } => rsx! {
                                span { class: "badge badge-accent", "Installing {progress_pct}%" }
                            },
                            InstallStatus::NotInstalled => rsx! { span { class: "badge badge-warn", "Not Installed" } },
                            InstallStatus::Error(_) => rsx! { span { class: "badge", "Error" } },
                        }
                    }

                    div { class: "field-group",
                        select {
                            class: "select",
                            value: "{settings.active_engine_id}",
                            onchange: move |evt| {
                                let new_id = evt.value();
                                if let Some(found) = state.engines.read().iter().find(|e| e.id == new_id).cloned() {
                                    let mut s = state.settings.write();
                                    s.active_engine_id = found.id;
                                    if let Some(m) = found.models.first() {
                                        s.active_model_id.clone_from(&m.id);
                                    }
                                    if let Some(v) = found.default_voices.first() {
                                        s.active_voice_id.clone_from(&v.id);
                                    }
                                }
                                state.persist_settings();
                            },
                            for engine in &engines {
                                option {
                                    key: "{engine.id}",
                                    value: "{engine.id}",
                                    selected: engine.id == settings.active_engine_id,
                                    "{engine.name} ({engine.parameter_count})"
                                }
                            }
                        }
                    }

                    if let Some(ref engine) = active_engine {
                        div { style: "display: flex; flex-wrap: wrap; gap: 5px;",
                            span { class: "badge badge-cpu", "{engine.runtime_kind.badge_label()}" }
                            if engine.capabilities.streaming {
                                span { class: "badge", "Streaming" }
                            }
                            if engine.capabilities.zero_shot_voice_cloning {
                                span { class: "badge", "Cloning" }
                            }
                        }

                        if matches!(active_status, InstallStatus::NotInstalled | InstallStatus::Error(_)) {
                            {
                                let engine_id_quick = engine.id.clone();
                                rsx! {
                                    button {
                                        class: "btn btn-sm btn-primary",
                                        style: "width: 100%;",
                                        onclick: move |_| state.install_engine_async(engine_id_quick.clone()),
                                        Icon { kind: IconKind::Download, size: 12 }
                                        "Install {engine.name} (One-Click)"
                                    }
                                }
                            }
                        } else if let InstallStatus::Installing { ref stage, progress_pct } = active_status {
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

                        div { style: "font-size: 11px; color: var(--text-muted); line-height: 1.45;",
                            "{engine.cpu_performance_summary}"
                        }

                        div { class: "field-group",
                            label { class: "field-label", "Model" }
                            select {
                                class: "select",
                                value: "{settings.active_model_id}",
                                onchange: move |evt| {
                                    state.settings.write().active_model_id = evt.value();
                                    state.persist_settings();
                                },
                                for model in &engine.models {
                                    option {
                                        key: "{model.id}",
                                        value: "{model.id}",
                                        selected: model.id == settings.active_model_id,
                                        "{model.display_name} (~{model.approx_size_mb} MB)"
                                    }
                                }
                            }
                        }

                        div { class: "field-group",
                            label { class: "field-label", "Voice" }
                            select {
                                class: "select",
                                value: "{settings.active_voice_id}",
                                onchange: move |evt| {
                                    state.settings.write().active_voice_id = evt.value();
                                    state.persist_settings();
                                },
                                for voice in &engine.default_voices {
                                    option {
                                        key: "{voice.id}",
                                        value: "{voice.id}",
                                        selected: voice.id == settings.active_voice_id,
                                        "{voice.display_name} · {voice.style}"
                                    }
                                }
                            }
                        }
                    }
                }

                // Voice Parameters & Cloning
                if let Some(ref engine) = active_engine {
                    div { class: "studio-section",
                        div { class: "studio-label",
                            span { "Delivery" }
                            Icon { kind: IconKind::Sliders, size: 12 }
                        }

                        div { class: "field-group",
                            div { class: "field-label",
                                span { "Speed" }
                                strong { "{settings.default_speed:.2}x" }
                            }
                            input {
                                r#type: "range",
                                min: "0.5",
                                max: "2.0",
                                step: "0.05",
                                value: "{settings.default_speed}",
                                oninput: move |evt| {
                                    if let Ok(v) = evt.value().parse::<f32>() {
                                        state.settings.write().default_speed = v;
                                        state.persist_settings();
                                    }
                                },
                            }
                        }

                        if engine.capabilities.supports_exaggeration {
                            div { class: "field-group",
                                div { class: "field-label",
                                    span { "Expressiveness" }
                                    strong { "{settings.default_exaggeration:.2}" }
                                }
                                input {
                                    r#type: "range",
                                    min: "0.1",
                                    max: "1.5",
                                    step: "0.05",
                                    value: "{settings.default_exaggeration}",
                                    oninput: move |evt| {
                                        if let Ok(v) = evt.value().parse::<f32>() {
                                            state.settings.write().default_exaggeration = v;
                                            state.persist_settings();
                                        }
                                    },
                                }
                            }
                        }

                        if !engine.capabilities.paralinguistic_tags.is_empty() {
                            div { class: "field-group",
                                div { class: "field-label", "Emotion Tags" }
                                div { class: "chip-row",
                                    for tag in engine.capabilities.paralinguistic_tags.clone() {
                                        button {
                                            key: "{tag}",
                                            class: "tag-chip",
                                            onclick: move |_| {
                                                let mut content = state.editor_content.write();
                                                if !content.is_empty() && !content.ends_with([' ', '\n']) {
                                                    content.push(' ');
                                                }
                                                content.push_str(&tag);
                                                content.push(' ');
                                                state.editor_dirty.set(true);
                                            },
                                            "{tag}"
                                        }
                                    }
                                }
                            }
                        }

                        if engine.capabilities.zero_shot_voice_cloning {
                            div { class: "field-group",
                                div { class: "field-label", "Reference Voice (5s WAV)" }
                                div { style: "display: flex; gap: 6px; align-items: center;",
                                    button {
                                        class: "btn btn-sm",
                                        onclick: move |_| {
                                            if let Some(file) = rfd::FileDialog::new()
                                                .set_title("Select Reference Voice WAV (~5 seconds)")
                                                .add_filter("Audio", &["wav", "flac", "mp3"])
                                                .pick_file()
                                            {
                                                state.reference_audio_path.set(Some(file));
                                            }
                                        },
                                        Icon { kind: IconKind::Upload, size: 12 }
                                        "Choose Clip"
                                    }
                                    if ref_audio.is_some() {
                                        button {
                                            class: "btn btn-sm btn-ghost",
                                            onclick: move |_| state.reference_audio_path.set(None),
                                            "Clear"
                                        }
                                    }
                                }
                                if let Some(ref path) = ref_audio {
                                    div {
                                        style: "font-size: 11px; color: var(--text-muted); font-family: var(--font-mono); overflow: hidden; text-overflow: ellipsis;",
                                        "{path.display()}"
                                    }
                                }
                            }
                        }

                        if let Some(ref caveat) = engine.caveats {
                            div { class: "caveat-note", "{caveat}" }
                        }
                    }
                }

                // Synthesize / Export Actions
                div { class: "studio-section",
                    div { class: "studio-label", "Output" }
                    if let Some(ref synth_msg) = *state.synthesizing_message.read() {
                        div { class: "synth-busy-banner",
                            Icon { kind: IconKind::Cpu, size: 13 }
                            span { "{synth_msg}" }
                        }
                    }
                    {
                        let is_active = {
                            let p = state.playback.read();
                            p.is_playing || p.is_paused
                        };
                        let is_busy = state.synthesizing_message.read().is_some();
                        rsx! {
                            div { style: "display: flex; gap: 6px;",
                                button {
                                    class: "btn btn-primary",
                                    style: "flex: 1; padding: 8px 12px;",
                                    disabled: is_busy,
                                    onclick: move |_| {
                                        let selected = state.selected_text.read().clone();
                                        let raw = if selected.trim().is_empty() {
                                            state.editor_content.read().clone()
                                        } else {
                                            selected
                                        };
                                        state.read_aloud(&raw);
                                    },
                                    Icon { kind: IconKind::Play, size: 13 }
                                    if is_busy { "Synthesizing..." } else { "Read Aloud" }
                                }
                                if is_active {
                                    button {
                                        class: "btn",
                                        style: "padding: 8px 10px;",
                                        title: "Stop playback",
                                        onclick: move |_| state.stop_playback(),
                                        Icon { kind: IconKind::Square, size: 12 }
                                    }
                                }
                            }
                        }
                    }
                    button {
                        class: "btn",
                        style: "width: 100%; padding: 8px 12px;",
                        disabled: state.synthesizing_message.read().is_some(),
                        onclick: move |_| {
                            let selected = state.selected_text.read().clone();
                            let raw = if selected.trim().is_empty() {
                                state.editor_content.read().clone()
                            } else {
                                selected
                            };
                            state.open_mp3_export_dialog(&raw);
                        },
                        Icon { kind: IconKind::Tag, size: 13 }
                        "Export MP3 & ID3 Tags..."
                    }
                }

                // CPU Thread Budget Info
                div { class: "studio-section",
                    div { class: "studio-label",
                        span { "CPU Execution" }
                        span { class: "badge badge-cpu", "{cpu_threads}/{total_cores} threads" }
                    }
                    div { style: "font-size: 11px; color: var(--text-muted); line-height: 1.45;",
                        "Runs strictly on CPU with sentence chunking so the editor remains responsive."
                    }
                }
            }
        }
    }
}
