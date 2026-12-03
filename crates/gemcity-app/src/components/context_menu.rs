use dioxus::prelude::*;

use crate::state::AppState;

const EMOTION_TAGS: &[&str] = &["[laugh]", "[sigh]", "[chuckle]", "[cough]"];

#[component]
pub fn EditorContextMenu() -> Element {
    let mut state = use_context::<AppState>();
    let Some(menu) = state.context_menu.read().clone() else {
        return rsx! {};
    };

    let has_selection = !menu.selected_text.trim().is_empty();
    let target_preview = if has_selection {
        let count = menu.selected_text.split_whitespace().count();
        format!("{count} words")
    } else {
        "full note".to_string()
    };

    let selected_for_read = menu.selected_text.clone();
    let selected_for_export = menu.selected_text.clone();

    rsx! {
        div {
            class: "context-backdrop",
            onclick: move |_| state.context_menu.set(None),
            oncontextmenu: move |evt| {
                evt.prevent_default();
                state.context_menu.set(None);
            },
        }
        div {
            class: "context-menu",
            style: "left: {menu.x}px; top: {menu.y}px;",

            div { class: "context-section-title", "Text-to-Speech ({target_preview})" }

            button {
                class: "context-item",
                onclick: move |_| {
                    state.context_menu.set(None);
                    let raw = if selected_for_read.trim().is_empty() {
                        state.editor_content.read().clone()
                    } else {
                        selected_for_read.clone()
                    };
                    let spoken = gemcity_core::markdown_to_tts_text(&raw);
                    let words = spoken.split_whitespace().count();
                    let engine_id = state.settings.read().active_engine_id.clone();
                    state.notify(format!(
                        "Queued {words} words for CPU Read Aloud ({engine_id}) — live synthesis connects in Phase 2–3."
                    ));
                },
                span {
                    if has_selection { "▶ Read Selection" } else { "▶ Read Full Story" }
                }
                span { class: "pill", "CPU" }
            }

            button {
                class: "context-item",
                onclick: move |_| {
                    state.context_menu.set(None);
                    let raw = if selected_for_export.trim().is_empty() {
                        state.editor_content.read().clone()
                    } else {
                        selected_for_export.clone()
                    };
                    state.open_mp3_export_dialog(&raw);
                },
                span {
                    if has_selection {
                        "🎵 Export Selection to MP3..."
                    } else {
                        "🎵 Export Document to MP3..."
                    }
                }
                span { class: "pill pill-accent", "ID3" }
            }

            if has_selection {
                button {
                    class: "context-item",
                    onclick: move |_| {
                        state.context_menu.set(None);
                        let full = state.editor_content.read().clone();
                        state.open_mp3_export_dialog(&full);
                    },
                    span { "💾 Export Entire Note to MP3..." }
                }
            }

            div { class: "context-divider" }
            div { class: "context-section-title", "Insert Emotion Tag (Chatterbox-Nano)" }

            div { class: "chip-row", style: "padding: 4px 8px 6px;",
                for &tag in EMOTION_TAGS {
                    button {
                        key: "{tag}",
                        class: "tag-chip",
                        onclick: move |_| {
                            state.context_menu.set(None);
                            let mut content = state.editor_content.write();
                            if !content.is_empty() && !content.ends_with([' ', '\n']) {
                                content.push(' ');
                            }
                            content.push_str(tag);
                            content.push(' ');
                            state.editor_dirty.set(true);
                        },
                        "{tag}"
                    }
                }
            }
        }
    }
}
