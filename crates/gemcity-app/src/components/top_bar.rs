use dioxus::prelude::*;
use gemcity_core::{EditorViewMode, ThemeMode};

use crate::icons::{Icon, IconKind};
use crate::state::{AppState, SettingsTab, display_note_title};

#[component]
pub fn TopBar() -> Element {
    let mut state = use_context::<AppState>();
    let settings = state.settings.read().clone();
    let active_note = state.active_note_path.read().clone();
    let is_dirty = *state.editor_dirty.read();

    rsx! {
        header { class: "top-bar",
            // Left: Sidebar toggle + Brand + Note Breadcrumb
            div { class: "top-bar-group",
                button {
                    class: if settings.left_sidebar_open { "ghost-icon-btn active" } else { "ghost-icon-btn" },
                    title: "Toggle Vault Sidebar",
                    onclick: move |_| {
                        let next = !state.settings.read().left_sidebar_open;
                        state.settings.write().left_sidebar_open = next;
                        state.persist_settings();
                    },
                    Icon { kind: IconKind::PanelLeft, size: 16 }
                }

                div { class: "brand-mark",
                    span { class: "brand-dot" }
                    span { "GemCity" }
                }

                span { class: "topbar-sep" }

                div { class: "note-breadcrumb",
                    if let Some(ref note_path) = active_note {
                        if let Some((folder, _)) = note_path.rsplit_once('/') {
                            span { "{folder}" }
                            span { "/" }
                        }
                        strong { "{display_note_title(note_path)}" }
                        if is_dirty {
                            span { class: "dirty-dot", title: "Unsaved changes (Ctrl+S to save)" }
                        }
                    } else {
                        span { "No note open" }
                    }
                }

                if is_dirty {
                    button {
                        class: "btn btn-sm btn-ghost",
                        title: "Save note (Ctrl+S)",
                        onclick: move |_| state.save_active_note_now(),
                        Icon { kind: IconKind::Save, size: 13 }
                        "Save"
                    }
                }
            }

            // Center: Minimal Editor View Switcher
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
                    "Reading"
                }
            }

            // Right: Theme + Settings + TTS Panel toggle
            div { class: "top-bar-group",
                button {
                    class: "ghost-icon-btn",
                    title: if settings.theme == ThemeMode::Dark {
                        "Switch to Light Theme"
                    } else {
                        "Switch to Dark Theme"
                    },
                    onclick: move |_| {
                        let next = match state.settings.read().theme {
                            ThemeMode::Dark => ThemeMode::Light,
                            ThemeMode::Light => ThemeMode::Dark,
                        };
                        state.settings.write().theme = next;
                        state.persist_settings();
                    },
                    if settings.theme == ThemeMode::Dark {
                        Icon { kind: IconKind::Sun, size: 15 }
                    } else {
                        Icon { kind: IconKind::Moon, size: 15 }
                    }
                }

                button {
                    class: "ghost-icon-btn",
                    title: "Settings & Local TTS Engine Installer",
                    onclick: move |_| {
                        state.settings_tab.set(SettingsTab::Engines);
                        state.settings_open.set(true);
                    },
                    Icon { kind: IconKind::Settings, size: 15 }
                }

                button {
                    class: if settings.right_sidebar_open { "ghost-icon-btn active" } else { "ghost-icon-btn" },
                    title: "Toggle TTS Controls Sidebar",
                    onclick: move |_| {
                        let next = !state.settings.read().right_sidebar_open;
                        state.settings.write().right_sidebar_open = next;
                        state.persist_settings();
                    },
                    Icon { kind: IconKind::PanelRight, size: 16 }
                }
            }
        }
    }
}
