use dioxus::prelude::*;
use gemcity_core::{DocumentStats, EditorViewMode, MarkdownBlock, split_markdown_blocks};

use crate::state::{AppState, ContextMenuState};

#[component]
pub fn EditorPane() -> Element {
    let mut state = use_context::<AppState>();
    let view_mode = state.settings.read().editor_view_mode;
    let content = state.editor_content.read().clone();
    let stats = DocumentStats::from_text(&content);
    let selected_len = state.selected_text.read().chars().count();
    let manifest = state.vault_manifest.read().clone();

    let show_editor = matches!(view_mode, EditorViewMode::Edit | EditorViewMode::Split);
    let show_preview = matches!(view_mode, EditorViewMode::Split | EditorViewMode::Preview);

    let preview_blocks = if show_preview {
        split_markdown_blocks(&content)
    } else {
        Vec::new()
    };

    rsx! {
        section { class: "editor-workspace",
            div { class: "editor-panes",
                if show_editor {
                    div {
                        class: if show_preview { "editor-column with-divider" } else { "editor-column" },
                        textarea {
                            id: "story-editor",
                            class: "markdown-textarea",
                            placeholder: "Write or paste your Markdown story here...\n\nTip: Highlight any passage and right-click to Read Selection or Export to MP3 with full ID3 tags.",
                            value: "{content}",
                            oninput: move |evt| {
                                state.editor_content.set(evt.value());
                                state.editor_dirty.set(true);
                            },
                            onkeydown: move |evt| {
                                if (evt.modifiers().ctrl() || evt.modifiers().meta())
                                    && evt.key() == Key::Character("s".to_string())
                                {
                                    evt.prevent_default();
                                    state.save_active_note_now();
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
                                "Start writing in the Markdown editor to see a live preview and inline audio players here."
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

            footer { class: "editor-footer",
                div { class: "footer-group",
                    span { "{stats.words} words" }
                    span { "{stats.chars} chars" }
                    span { "Est. audio: {stats.formatted_duration()}" }
                    if selected_len > 0 {
                        span { class: "pill pill-accent", "{selected_len} chars selected" }
                    }
                }
                div { class: "footer-group",
                    span { "Right-click editor for TTS actions · Ctrl+S to save" }
                }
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
                    div { class: "inline-player-title", "🎧 {embed.label}" }
                    div { class: "inline-player-path", "{embed.path}" }
                }
                div { style: "display: flex; gap: 6px; align-items: center;",
                    if let Some(ref rec) = record {
                        span { class: "pill pill-accent",
                            "{rec.provenance.engine_name} · {rec.provenance.voice_name}"
                        }
                    }
                    button {
                        class: "btn btn-sm btn-primary",
                        onclick: move |_| {
                            state.notify(format!(
                                "Inline audio playback for `{embed_path}` activates in Phase 2!"
                            ));
                        },
                        "▶ Play"
                    }
                    if record.is_some() {
                        button {
                            class: "btn btn-sm",
                            onclick: move |_| {
                                let cur = *show_transcript.read();
                                show_transcript.set(!cur);
                            },
                            if *show_transcript.read() { "Hide Text" } else { "View Text" }
                        }
                    }
                }
            }
            div { class: "inline-player-wave",
                "Interactive waveform scrubber & embedded ID3 USLT transcript viewer"
            }
            if *show_transcript.read() {
                if let Some(ref rec) = record {
                    div {
                        style: "font-size: 12.5px; line-height: 1.6; color: var(--text-secondary); background: var(--bg-input); border: 1px solid var(--border); border-radius: 6px; padding: 10px 12px; white-space: pre-wrap;",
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
