use dioxus::prelude::*;
use gemcity_core::{EditorViewMode, ThemeMode};

use crate::state::{AppState, SettingsTab};

#[component]
pub fn TopBar() -> Element {
    let mut state = use_context::<AppState>();
    let settings = state.settings.read().clone();
    let active_note = state.active_note_path.read().clone();
    let is_dirty = *state.editor_dirty.read();
    let cpu_threads = settings.effective_cpu_threads();
    let total_cores = std::thread::available_parallelism().map_or(4, std::num::NonZeroUsize::get);

    rsx! {
        header { class: "top-bar",
            // Left group: Sidebar toggle + Brand + Active Note breadcrumb
            div { class: "top-bar-group",
                button {
                    class: if settings.left_sidebar_open { "icon-btn active" } else { "icon-btn" },
                    title: "Toggle Vault Sidebar",
                    onclick: move |_| {
                        let next = !state.settings.read().left_sidebar_open;
                        state.settings.write().left_sidebar_open = next;
                        state.persist_settings();
                    },
                    "☰ Vault"
                }

                div { class: "brand-mark",
                    span { class: "brand-dot" }
                    span { "GemCity-TTS" }
                }

                div { class: "note-breadcrumb",
                    if let Some(ref note_path) = active_note {
                        span { "/" }
                        strong { "{note_path}" }
                        if is_dirty {
                            span { class: "dirty-dot", title: "Unsaved changes" }
                        }
                    } else {
                        span { "No note open" }
                    }
                }

                if is_dirty {
                    button {
                        class: "btn btn-sm",
                        onclick: move |_| state.save_active_note_now(),
                        "Save"
                    }
                }
            }

            // Center group: View mode switcher
            div { class: "segmented",
                button {
                    class: if settings.editor_view_mode == EditorViewMode::Edit { "active" } else { "" },
                    onclick: move |_| {
                        state.settings.write().editor_view_mode = EditorViewMode::Edit;
                        state.persist_settings();
                    },
                    "Edit"
                }
                button {
                    class: if settings.editor_view_mode == EditorViewMode::Split { "active" } else { "" },
                    onclick: move |_| {
                        state.settings.write().editor_view_mode = EditorViewMode::Split;
                        state.persist_settings();
                    },
                    "Split"
                }
                button {
                    class: if settings.editor_view_mode == EditorViewMode::Preview { "active" } else { "" },
                    onclick: move |_| {
                        state.settings.write().editor_view_mode = EditorViewMode::Preview;
                        state.persist_settings();
                    },
                    "Preview"
                }
            }

            // Right group: CPU badge + Theme toggle + Settings + Right TTS sidebar toggle
            div { class: "top-bar-group",
                button {
                    class: "pill pill-cpu",
                    title: "CPU-first mode active — click to adjust CPU threads",
                    onclick: move |_| {
                        state.settings_tab.set(SettingsTab::CpuPerformance);
                        state.settings_open.set(true);
                    },
                    "CPU · {settings.cpu_profile.label()} ({cpu_threads}/{total_cores}t)"
                }

                button {
                    class: "icon-btn",
                    title: "Switch Light / Dark theme",
                    onclick: move |_| {
                        let next = match state.settings.read().theme {
                            ThemeMode::Dark => ThemeMode::Light,
                            ThemeMode::Light => ThemeMode::Dark,
                        };
                        state.settings.write().theme = next;
                        state.persist_settings();
                    },
                    if settings.theme == ThemeMode::Dark { "☀ Light" } else { "☾ Dark" }
                }

                button {
                    class: "icon-btn",
                    title: "Settings & One-Click TTS Engine Installer",
                    onclick: move |_| {
                        state.settings_tab.set(SettingsTab::Engines);
                        state.settings_open.set(true);
                    },
                    "⚙ Settings"
                }

                button {
                    class: if settings.right_sidebar_open { "icon-btn active" } else { "icon-btn" },
                    title: "Toggle TTS Controls Sidebar",
                    onclick: move |_| {
                        let next = !state.settings.read().right_sidebar_open;
                        state.settings.write().right_sidebar_open = next;
                        state.persist_settings();
                    },
                    "🎙 TTS"
                }
            }
        }
    }
}
