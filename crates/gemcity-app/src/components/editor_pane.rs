use dioxus::prelude::*;
use gemcity_core::{DocumentStats, EditorViewMode, MarkdownBlock, split_markdown_blocks};

use crate::icons::{Icon, IconKind};
use crate::state::{AppState, ContextMenuState, SettingsTab};

#[component]
pub fn EditorPane() -> Element {
    let mut state = use_context::<AppState>();
    let view_mode = state.settings.read().editor_view_mode;
    let active_note = state.active_note_path.read().clone();
    let title_draft = state.active_note_title_draft.read().clone();
    let content = state.editor_content.read().clone();
    let manifest = state.vault_manifest.read().clone();

    let show_editor = matches!(view_mode, EditorViewMode::Edit | EditorViewMode::Split);
    let show_preview = matches!(view_mode, EditorViewMode::Split | EditorViewMode::Preview);

    let preview_blocks = if show_preview {
        split_markdown_blocks(&content)
    } else {
        Vec::new()
    };

    if active_note.is_none() {
        return rsx! {
            section { class: "editor-workspace",
                div { class: "empty-editor-state",
                    Icon { kind: IconKind::FileText, size: 32 }
                    div { style: "font-size: 14px; font-weight: 500; color: var(--text-secondary);",
                        "No note is open"
                    }
                    div { style: "font-size: 12px; color: var(--text-muted);",
                        "Select a note from the vault sidebar or create a new one."
                    }
                    button {
                        class: "btn btn-primary",
                        onclick: move |_| {
                            let folder = state.selected_folder.read().clone();
                            state.create_note_in(folder.as_deref());
                        },
                        Icon { kind: IconKind::FilePlus, size: 14 }
                        "New Note"
                    }
                }
            }
        };
    }

    rsx! {
        section { class: "editor-workspace",
            div { class: "editor-panes",
                if show_editor {
                    div {
                        class: if show_preview { "editor-column with-divider" } else { "editor-column" },
                        div { class: "editor-inner",
                            // Obsidian-style Inline Editable Note Title (renames file on Enter/blur)
                            input {
                                id: "note-title-input",
                                class: "note-title-input",
                                placeholder: "Untitled",
                                value: "{title_draft}",
                                oninput: move |evt| state.active_note_title_draft.set(evt.value()),
                                onblur: move |_| state.commit_active_note_title(),
                                onkeydown: move |evt| {
                                    if evt.key() == Key::Enter {
                                        evt.prevent_default();
                                        state.commit_active_note_title();
                                        spawn(async move {
                                            let _ = document::eval(
                                                "const el = document.getElementById('story-editor'); if (el) el.focus();"
                                            ).await;
                                        });
                                    }
                                },
                            }

                            textarea {
                                id: "story-editor",
                                class: "markdown-textarea",
                                placeholder: "Start writing your story in Markdown...\n\nRight-click anywhere to Read Selection, Export to MP3 with ID3 tags, or insert emotion tags.",
                                value: "{content}",
                                oninput: move |evt| {
                                    state.editor_content.set(evt.value());
                                    state.editor_dirty.set(true);
                                },
                                onkeydown: move |evt| {
                                    if evt.modifiers().ctrl() || evt.modifiers().meta() {
                                        if evt.key() == Key::Character("s".to_string()) {
                                            evt.prevent_default();
                                            state.save_active_note_now();
                                        } else if evt.key() == Key::Character("n".to_string()) {
                                            evt.prevent_default();
                                            let folder = state.selected_folder.read().clone();
                                            state.create_note_in(folder.as_deref());
                                        }
                                    }
                                },
                                oncontextmenu: move |evt| {
                                    evt.prevent_default();
                                    let coords = evt.client_coordinates();
                                    spawn(async move {
                                        let selected = read_editor_selection().await;
                                        state.selected_text.set(selected.clone());
                                        state.context_menu.set(Some(ContextMenuState {
                                            x: coords.x,
                                            y: coords.y,
                                            selected_text: selected,
                                        }));
                                    });
                                },
                                onmouseup: move |_| {
                                    spawn(async move {
                                        let selected = read_editor_selection().await;
                                        state.selected_text.set(selected);
                                    });
                                },
                            }
                        }
                    }
                }

                if show_preview {
                    div {
                        class: "preview-column",
                        oncontextmenu: move |evt| {
                            evt.prevent_default();
                            let coords = evt.client_coordinates();
                            spawn(async move {
                                let selected = read_window_selection().await;
                                state.selected_text.set(selected.clone());
                                state.context_menu.set(Some(ContextMenuState {
                                    x: coords.x,
                                    y: coords.y,
                                    selected_text: selected,
                                }));
                            });
                        },
                        if preview_blocks.is_empty() {
                            div {
                                class: "markdown-prose",
                                style: "color: var(--text-muted); padding-top: 24px;",
                                "Start writing in the editor to see your formatted story and inline audio players here."
                            }
                        } else {
                            for (idx, block) in preview_blocks.into_iter().enumerate() {
                                match block {
                                    MarkdownBlock::Html(html) => rsx! {
                                        div {
                                            key: "html-{idx}",
                                            class: "markdown-prose",
                                            dangerous_inner_html: "{html}",
                                        }
                                    },
                                    MarkdownBlock::AudioPlayer(embed) => {
                                        let record = manifest.get_export(&embed.path).cloned();
                                        rsx! {
                                            InlineAudioCard {
                                                key: "audio-{idx}-{embed.path}",
                                                embed,
                                                record,
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn StatusBar() -> Element {
    let mut state = use_context::<AppState>();
    let settings = state.settings.read().clone();
    let content = state.editor_content.read().clone();
    let stats = DocumentStats::from_text(&content);
    let selected_words = state.selected_text.read().split_whitespace().count();
    let cpu_threads = settings.effective_cpu_threads();
    let total_cores = std::thread::available_parallelism().map_or(4, std::num::NonZeroUsize::get);

    let active_engine_name = state
        .engines
        .read()
        .iter()
        .find(|e| e.id == settings.active_engine_id)
        .map_or_else(|| settings.active_engine_id.clone(), |e| e.name.clone());

    rsx! {
        footer { class: "status-bar",
            div { class: "status-group",
                button {
                    class: "status-btn",
                    title: "CPU-first thread budget — click to adjust",
                    onclick: move |_| {
                        state.settings_tab.set(SettingsTab::CpuPerformance);
                        state.settings_open.set(true);
                    },
                    Icon { kind: IconKind::Cpu, size: 12 }
                    "CPU {settings.cpu_profile.label()} ({cpu_threads}/{total_cores}t)"
                }
                button {
                    class: "status-btn",
                    title: "Active TTS Engine & Voice",
                    onclick: move |_| {
                        state.settings_tab.set(SettingsTab::Engines);
                        state.settings_open.set(true);
                    },
                    Icon { kind: IconKind::Mic, size: 12 }
                    "{active_engine_name} · {settings.active_voice_id}"
                }
            }

            div { class: "status-group",
                if selected_words > 0 {
                    span { style: "color: var(--accent-hover);", "{selected_words} words selected" }
                }
                span { "{stats.words} words" }
                span { "{stats.chars} chars" }
                span { "~{stats.formatted_duration()} audio" }
            }
        }
    }
}

#[component]
fn InlineAudioCard(
    embed: gemcity_core::AudioEmbed,
    record: Option<gemcity_core::AudioExportRecord>,
) -> Element {
    let mut state = use_context::<AppState>();
    let mut show_transcript = use_signal(|| false);
    let embed_path = embed.path.clone();

    rsx! {
        div { class: "inline-player-card",
            div { class: "inline-player-top",
                div {
                    div { class: "inline-player-title",
                        Icon { kind: IconKind::AudioLines, size: 15 }
                        span { "{embed.label}" }
                    }
                    div { class: "inline-player-path", "{embed.path}" }
                }
                div { style: "display: flex; gap: 6px; align-items: center;",
                    if let Some(ref rec) = record {
                        span { class: "badge badge-accent",
                            "{rec.provenance.engine_name} · {rec.provenance.voice_name}"
                        }
                    }
                    button {
                        class: "btn btn-sm btn-primary",
                        onclick: move |_| {
                            state.notify(format!(
                                "Inline playback for `{embed_path}` activates in Phase 2."
                            ));
                        },
                        Icon { kind: IconKind::Play, size: 12 }
                        "Play"
                    }
                    if record.is_some() {
                        button {
                            class: "btn btn-sm",
                            onclick: move |_| {
                                let cur = *show_transcript.read();
                                show_transcript.set(!cur);
                            },
                            if *show_transcript.read() { "Hide Text" } else { "Transcript" }
                        }
                    }
                }
            }
            div { class: "inline-player-wave",
                "Waveform scrubber & embedded ID3 USLT transcript viewer"
            }
            if *show_transcript.read() {
                if let Some(ref rec) = record {
                    div {
                        style: "font-size: 12px; line-height: 1.6; color: var(--text-secondary); background: var(--bg-input); border: 1px solid var(--border); border-radius: 5px; padding: 10px 12px; white-space: pre-wrap;",
                        "{rec.full_text}"
                    }
                }
            }
        }
    }
}

async fn read_editor_selection() -> String {
    let js = r"
        const el = document.getElementById('story-editor');
        if (!el) return '';
        return el.value.substring(el.selectionStart, el.selectionEnd) || '';
    ";
    match document::eval(js).await {
        Ok(val) => val.as_str().unwrap_or_default().to_string(),
        Err(_) => String::new(),
    }
}

async fn read_window_selection() -> String {
    let js = r"
        const sel = window.getSelection();
        return sel ? sel.toString() : '';
    ";
    match document::eval(js).await {
        Ok(val) => val.as_str().unwrap_or_default().to_string(),
        Err(_) => String::new(),
    }
}
