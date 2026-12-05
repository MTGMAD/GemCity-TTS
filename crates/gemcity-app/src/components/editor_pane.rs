use dioxus::prelude::*;
use gemcity_core::{
    AudioEmbed, DocumentStats, EditorViewMode, MarkdownBlock, extract_audio_embeds,
    prepare_rich_editor_document, split_markdown_blocks,
};
use std::collections::BTreeSet;

use crate::icons::{Icon, IconKind};
use crate::state::{AppState, ContextMenuState, SettingsTab, TabKind, display_note_title};

const RICH_EDITOR_JS: &str = include_str!("../rich_editor.js");

#[component]
pub fn EditorPane() -> Element {
    let mut state = use_context::<AppState>();
    let view_mode = state.settings.read().editor_view_mode;
    let active_tab = state.active_tab();
    let title_draft = state.active_note_title_draft.read().clone();
    let content = state.editor_content.read().clone();
    let manifest = state.vault_manifest.read().clone();

    rsx! {
        section { class: "editor-workspace",
            // Obsidian-style multi-tab bar for open Notes & Audio MP3 tabs
            TabBar {}

            match active_tab {
                None => rsx! {
                    div { class: "empty-editor-state",
                        Icon { kind: IconKind::FileText, size: 32 }
                        div { style: "font-size: 14px; font-weight: 500; color: var(--text-secondary);",
                            "No tab is open"
                        }
                        div { style: "font-size: 12px; color: var(--text-muted);",
                            "Select a story or MP3 from the vault sidebar, or create a new note."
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
                },

                Some(tab) if tab.kind == TabKind::Audio => rsx! {
                    AudioTabView {
                        key: "audio-tab-{tab.rel_path}",
                        rel_path: tab.rel_path,
                    }
                },

                Some(tab) if view_mode == EditorViewMode::Live => rsx! {
                    RichMarkdownPane {
                        key: "rich-{tab.rel_path}",
                        rel_path: tab.rel_path,
                    }
                },

                Some(tab) => {
                    let show_editor = matches!(view_mode, EditorViewMode::Edit | EditorViewMode::Split);
                    let show_preview = matches!(view_mode, EditorViewMode::Split | EditorViewMode::Preview);

                    // Collect audio files embedded in this note OR exported from this note in the manifest
                    let note_embeds = collect_note_audio_embeds(&content, &tab.rel_path, &manifest);
                    let preview_blocks = if show_preview {
                        split_markdown_blocks(&content)
                    } else {
                        Vec::new()
                    };

                    rsx! {
                        div { class: "editor-panes",
                            if show_editor {
                                div {
                                    class: if show_preview { "editor-column with-divider" } else { "editor-column" },

                                    // Pinned sticky formatting toolbar that stays at the top while scrolling
                                    MarkdownFormatToolbar {}

                                    div { class: "editor-scroll-viewport",
                                        div { class: "editor-inner",
                                            // Obsidian-style Inline Editable Note Title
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

                                            // In-Note Audio Player dock — playable right inside the note
                                            if !note_embeds.is_empty() {
                                                div { class: "note-audio-dock",
                                                    for (idx, embed) in note_embeds.iter().enumerate() {
                                                        InlineAudioCard {
                                                            key: "dock-audio-{idx}-{embed.path}",
                                                            embed: embed.clone(),
                                                            record: manifest.get_export(&embed.path).cloned(),
                                                        }
                                                    }
                                                }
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
                                                        let key = evt.key();
                                                        if key == Key::Character("s".to_string()) {
                                                            evt.prevent_default();
                                                            state.save_active_note_now();
                                                        } else if key == Key::Character("n".to_string()) {
                                                            evt.prevent_default();
                                                            let folder = state.selected_folder.read().clone();
                                                            state.create_note_in(folder.as_deref());
                                                        } else if key == Key::Character("b".to_string()) {
                                                            evt.prevent_default();
                                                            exec_editor_format(state, "bold");
                                                        } else if key == Key::Character("i".to_string()) {
                                                            evt.prevent_default();
                                                            exec_editor_format(state, "italic");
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
                                    onmouseup: move |_| {
                                        spawn(async move {
                                            let selected = read_window_selection().await;
                                            state.selected_text.set(selected);
                                        });
                                    },
                                    if !show_editor {
                                        div { class: "preview-note-header",
                                            h1 { class: "preview-note-title", "{title_draft}" }
                                        }
                                    }
                                    if preview_blocks.is_empty() {
                                        div {
                                            class: "markdown-prose",
                                            style: "color: var(--text-muted); padding-top: 24px;",
                                            "Start writing in the editor to see your formatted story and inline audio players here."
                                        }
                                    } else {
                                        for (idx, block) in preview_blocks.into_iter().enumerate() {
                                            match block {
                                                MarkdownBlock::Frontmatter(props) => rsx! {
                                                    FrontmatterBar {
                                                        key: "fm-{idx}",
                                                        properties: props,
                                                    }
                                                },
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
        }
    }
}

/// Unified, continuous Obsidian-style Rich Markdown Editor with a pinned sticky formatting
/// toolbar at the top, full live formatting (headings, bold, italic, lists, quotes, dividers,
/// highlights, code), native undo/redo, and seamless multi-paragraph selection for TTS.
#[component]
fn RichMarkdownPane(rel_path: String) -> Element {
    let mut state = use_context::<AppState>();
    let mut sync_gen = use_signal(|| 0u64);
    let mut frontmatter_props = use_signal(Vec::<(String, String)>::new);

    let title_draft = state.active_note_title_draft.read().clone();
    let content_for_embeds = state.editor_content.read().clone();
    let manifest = state.vault_manifest.read().clone();
    let note_embeds = collect_note_audio_embeds(&content_for_embeds, &rel_path, &manifest);

    // Hydrate the continuous contenteditable document ONLY on mount / note switch / audio export
    // (using `.peek()` on `editor_content` so typing NEVER resets cursor position!)
    let rel_for_effect = rel_path.clone();
    use_effect(move || {
        let _note = rel_for_effect.clone();
        let _audio_rev = *state.audio_revision.read();
        let raw_md = state.editor_content.peek().clone();
        let prepared = prepare_rich_editor_document(&raw_md);
        frontmatter_props.set(prepared.frontmatter_props);

        let html_json =
            serde_json::to_string(&prepared.body_html).unwrap_or_else(|_| "\"\"".to_string());
        let fm_json =
            serde_json::to_string(&prepared.raw_frontmatter).unwrap_or_else(|_| "\"\"".to_string());

        spawn(async move {
            let init_script = format!(
                "{RICH_EDITOR_JS}\nrequestAnimationFrame(() => {{ if (window.__gemcityInitRichEditor) window.__gemcityInitRichEditor({html_json}, {fm_json}); }});"
            );
            let _ = document::eval(&init_script).await;
        });
    });

    let fm_list = frontmatter_props.read().clone();

    rsx! {
        div { class: "rich-editor-shell",
            // Sticky Markdown Toolbar pinned permanently at the top while scrolling
            MarkdownFormatToolbar {}

            // Single continuous scrollable page
            div { class: "editor-scroll-viewport",
                div { class: "rich-editor-page",
                    // Inline editable Note Title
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
                                        "const el = document.getElementById('rich-md-editor'); if (el) el.focus();"
                                    ).await;
                                });
                            }
                        },
                    }

                    // Clean YAML frontmatter properties bar (if present)
                    if !fm_list.is_empty() {
                        FrontmatterBar { properties: fm_list }
                    }

                    // Playable In-Note Audio Players right inside the note
                    if !note_embeds.is_empty() {
                        div { class: "note-audio-dock",
                            for (idx, embed) in note_embeds.iter().enumerate() {
                                InlineAudioCard {
                                    key: "rich-audio-{idx}-{embed.path}",
                                    embed: embed.clone(),
                                    record: manifest.get_export(&embed.path).cloned(),
                                }
                            }
                        }
                    }

                    // ONE continuous, fluid rich Markdown document (no click-per-block nonsense!)
                    div {
                        id: "rich-md-editor",
                        class: "rich-md-editor markdown-prose",
                        contenteditable: "true",
                        spellcheck: "true",
                        "data-placeholder": "Start writing your story... Type # for headings, **bold**, *italic*, > quotes, - lists, or use the toolbar above.",
                        oninput: move |_| {
                            let next = *sync_gen.read() + 1;
                            sync_gen.set(next);
                            state.editor_dirty.set(true);
                            spawn(async move {
                                tokio::time::sleep(std::time::Duration::from_millis(240)).await;
                                if *sync_gen.read() == next {
                                    sync_rich_editor_to_state(&mut state).await;
                                }
                            });
                        },
                        onblur: move |_| {
                            spawn(async move {
                                sync_rich_editor_to_state(&mut state).await;
                            });
                        },
                        onkeydown: move |evt| {
                            if evt.modifiers().ctrl() || evt.modifiers().meta() {
                                let key = evt.key();
                                if key == Key::Character("s".to_string()) {
                                    evt.prevent_default();
                                    spawn(async move {
                                        sync_rich_editor_to_state(&mut state).await;
                                        state.save_active_note_now();
                                    });
                                } else if key == Key::Character("n".to_string()) {
                                    evt.prevent_default();
                                    spawn(async move {
                                        sync_rich_editor_to_state(&mut state).await;
                                        let folder = state.selected_folder.read().clone();
                                        state.create_note_in(folder.as_deref());
                                    });
                                }
                            }
                        },
                        oncontextmenu: move |evt| {
                            evt.prevent_default();
                            let coords = evt.client_coordinates();
                            spawn(async move {
                                sync_rich_editor_to_state(&mut state).await;
                                let selected = read_window_selection().await;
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
                                let selected = read_window_selection().await;
                                state.selected_text.set(selected);
                            });
                        },
                    }
                }
            }
        }
    }
}

#[component]
fn FrontmatterBar(properties: Vec<(String, String)>) -> Element {
    if properties.is_empty() {
        return rsx! {};
    }
    rsx! {
        div { class: "frontmatter-bar",
            for (k, v) in properties {
                div { key: "fm-{k}", class: "frontmatter-chip",
                    span { class: "frontmatter-key", "{k}" }
                    if !v.is_empty() {
                        span { class: "frontmatter-val", "{v}" }
                    }
                }
            }
        }
    }
}

/// Sticky Markdown Formatting Toolbar pinned at the top of the editor viewport so it always
/// follows you down the page. Uses `onmousedown: prevent_default()` so clicking a button
/// never collapses your text selection.
#[component]
fn MarkdownFormatToolbar() -> Element {
    let state = use_context::<AppState>();
    rsx! {
        div { class: "md-format-toolbar",
            button {
                class: "md-fmt-btn",
                title: "Normal Paragraph (Ctrl+0)",
                onmousedown: move |evt| evt.prevent_default(),
                onclick: move |_| exec_editor_format(state, "p"),
                "Text"
            }
            button {
                class: "md-fmt-btn",
                title: "Heading 1 (Ctrl+1)",
                onmousedown: move |evt| evt.prevent_default(),
                onclick: move |_| exec_editor_format(state, "h1"),
                "H1"
            }
            button {
                class: "md-fmt-btn",
                title: "Heading 2 (Ctrl+2)",
                onmousedown: move |evt| evt.prevent_default(),
                onclick: move |_| exec_editor_format(state, "h2"),
                "H2"
            }
            button {
                class: "md-fmt-btn",
                title: "Heading 3 (Ctrl+3)",
                onmousedown: move |evt| evt.prevent_default(),
                onclick: move |_| exec_editor_format(state, "h3"),
                "H3"
            }
            span { class: "md-fmt-sep" }
            button {
                class: "md-fmt-btn",
                style: "font-weight: 700;",
                title: "Bold (Ctrl+B)",
                onmousedown: move |evt| evt.prevent_default(),
                onclick: move |_| exec_editor_format(state, "bold"),
                "B"
            }
            button {
                class: "md-fmt-btn",
                style: "font-style: italic;",
                title: "Italic (Ctrl+I)",
                onmousedown: move |evt| evt.prevent_default(),
                onclick: move |_| exec_editor_format(state, "italic"),
                "I"
            }
            button {
                class: "md-fmt-btn",
                style: "text-decoration: line-through;",
                title: "Strikethrough (Ctrl+Shift+X)",
                onmousedown: move |evt| evt.prevent_default(),
                onclick: move |_| exec_editor_format(state, "strike"),
                "S"
            }
            button {
                class: "md-fmt-btn",
                title: "Highlight (==text==)",
                onmousedown: move |evt| evt.prevent_default(),
                onclick: move |_| exec_editor_format(state, "highlight"),
                "Mark"
            }
            span { class: "md-fmt-sep" }
            button {
                class: "md-fmt-btn",
                title: "Blockquote (> )",
                onmousedown: move |evt| evt.prevent_default(),
                onclick: move |_| exec_editor_format(state, "quote"),
                "Quote"
            }
            button {
                class: "md-fmt-btn",
                title: "Bullet List (- )",
                onmousedown: move |evt| evt.prevent_default(),
                onclick: move |_| exec_editor_format(state, "ul"),
                "Bullets"
            }
            button {
                class: "md-fmt-btn",
                title: "Numbered List (1. )",
                onmousedown: move |evt| evt.prevent_default(),
                onclick: move |_| exec_editor_format(state, "ol"),
                "Numbered"
            }
            span { class: "md-fmt-sep" }
            button {
                class: "md-fmt-btn",
                title: "Inline Code (`code`)",
                onmousedown: move |evt| evt.prevent_default(),
                onclick: move |_| exec_editor_format(state, "code"),
                "Code"
            }
            button {
                class: "md-fmt-btn",
                title: "Horizontal Divider (---)",
                onmousedown: move |evt| evt.prevent_default(),
                onclick: move |_| exec_editor_format(state, "hr"),
                "Divider"
            }
        }
    }
}

#[component]
fn TabBar() -> Element {
    let mut state = use_context::<AppState>();
    let tabs = state.open_tabs.read().clone();
    let active_idx = *state.active_tab_idx.read();
    let is_dirty = *state.editor_dirty.read();
    let active_note = state.active_note_path.read().clone();

    rsx! {
        div { class: "tab-bar",
            for (idx, tab) in tabs.into_iter().enumerate() {
                {
                    let is_active = active_idx == Some(idx);
                    let tab_dirty = is_dirty
                        && tab.kind == TabKind::Note
                        && active_note.as_deref() == Some(tab.rel_path.as_str());
                    let label = display_note_title(&tab.rel_path);
                    rsx! {
                        div {
                            key: "tab-{idx}-{tab.rel_path}",
                            class: if is_active { "editor-tab active" } else { "editor-tab" },
                            title: "{tab.rel_path}",
                            onclick: move |_| state.select_tab(idx),

                            if tab.kind == TabKind::Audio {
                                Icon { kind: IconKind::AudioLines, size: 13 }
                            } else {
                                Icon { kind: IconKind::FileText, size: 13 }
                            }

                            span { class: "editor-tab-title", "{label}" }

                            if tab_dirty {
                                span { class: "dirty-dot", title: "Unsaved changes" }
                            }

                            button {
                                class: "editor-tab-close",
                                title: "Close tab",
                                onclick: move |evt| {
                                    evt.stop_propagation();
                                    state.close_tab(idx);
                                },
                                Icon { kind: IconKind::X, size: 11 }
                            }
                        }
                    }
                }
            }

            button {
                class: "ghost-icon-btn tab-add-btn",
                title: "New Note Tab",
                onclick: move |_| {
                    let folder = state.selected_folder.read().clone();
                    state.create_note_in(folder.as_deref());
                },
                Icon { kind: IconKind::FilePlus, size: 14 }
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

#[derive(Debug, Clone, PartialEq)]
struct LoadedInlineAudio {
    full_path: std::path::PathBuf,
    duration_secs: f32,
    peaks: Vec<f32>,
    tags: gemcity_audio::Mp3TagMetadata,
}

/// Dedicated full-pane Audio Player tab opened when clicking an MP3 in the Vault sidebar.
#[component]
fn AudioTabView(rel_path: String) -> Element {
    let mut state = use_context::<AppState>();
    let manifest = state.vault_manifest.read().clone();
    let record = manifest.get_export(&rel_path).cloned();

    let path_for_memo = rel_path.clone();
    let loaded = use_memo(move || {
        let _rev = *state.audio_revision.read();
        let full_path = state.resolve_audio_path(&path_for_memo)?;
        if !full_path.exists() {
            return None;
        }
        let inspection = gemcity_audio::inspect_audio_file(&full_path, 72).ok();
        let tags = gemcity_audio::read_id3_tags(&full_path).unwrap_or_default();
        let duration_secs = inspection.as_ref().map_or(0.0, |i| i.duration_secs);
        let peaks = inspection.map_or_else(|| vec![0.18; 72], |i| i.peaks);
        Some(LoadedInlineAudio {
            full_path,
            duration_secs,
            peaks,
            tags,
        })
    });

    let loaded_opt = loaded.read().clone();
    let snap = state.playback.read().clone();

    let Some(info) = loaded_opt else {
        return rsx! {
            div { class: "empty-editor-state",
                Icon { kind: IconKind::AudioLines, size: 32 }
                div { style: "font-size: 14px; font-weight: 500; color: var(--text-secondary);",
                    "Audio file not found"
                }
                div { style: "font-size: 12px; color: var(--text-muted); font-family: var(--font-mono);",
                    "{rel_path}"
                }
            }
        };
    };

    let is_this_active = snap.active_path.as_ref() == Some(&info.full_path);
    let is_playing_here = is_this_active && snap.is_playing;
    let is_paused_here = is_this_active && snap.is_paused;

    let total_secs = info.duration_secs;
    let cur_secs = if is_this_active { snap.position_secs } else { 0.0 };
    let progress_ratio = if total_secs > 0.01 {
        (cur_secs / total_secs).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let title = if info.tags.title.trim().is_empty() {
        display_note_title(&rel_path)
    } else {
        info.tags.title.clone()
    };

    let subtitle_parts: Vec<String> = [info.tags.artist.clone(), info.tags.album.clone()]
        .into_iter()
        .filter(|s| !s.trim().is_empty())
        .collect();
    let subtitle = if subtitle_parts.is_empty() {
        rel_path.clone()
    } else {
        subtitle_parts.join(" · ")
    };

    let provenance = info
        .tags
        .provenance
        .clone()
        .or_else(|| record.as_ref().map(|r| r.provenance.clone()));

    let transcript = if info.tags.full_text.trim().is_empty() {
        record.as_ref().map_or_else(String::new, |r| r.full_text.clone())
    } else {
        info.tags.full_text.clone()
    };

    let cover_data_uri = info
        .tags
        .cover_art
        .as_ref()
        .map(|c| format!("data:{};base64,{}", c.mime_type, encode_base64(&c.data)));

    let bar_count = info.peaks.len().max(1);
    let play_path = info.full_path.clone();
    let play_title = title.clone();

    rsx! {
        div { class: "audio-tab-scroll",
            div { class: "audio-tab-container",
                div { class: "audio-hero-card",
                    div { class: "audio-hero-top",
                        div { class: "audio-cover-box",
                            if let Some(ref uri) = cover_data_uri {
                                img { src: "{uri}", alt: "Cover Art" }
                            } else {
                                Icon { kind: IconKind::AudioLines, size: 32 }
                            }
                        }

                        div { class: "audio-hero-meta",
                            h1 { class: "audio-hero-title", "{title}" }
                            div { class: "audio-hero-sub", "{subtitle}" }
                            div { style: "display: flex; flex-wrap: wrap; gap: 6px; margin-top: 4px;",
                                if let Some(ref prov) = provenance {
                                    span { class: "badge badge-accent",
                                        title: "Model: {prov.model_id}",
                                        "{prov.engine_name} · {prov.model_id} · {prov.voice_name}"
                                    }
                                }
                                if !info.tags.genre.is_empty() {
                                    span { class: "badge", "{info.tags.genre}" }
                                }
                                if let Some(year) = info.tags.year {
                                    span { class: "badge", "{year}" }
                                }
                            }
                        }
                    }

                    // Large 72-bar interactive clickable waveform
                    div { class: "waveform-bars audio-waveform-lg",
                        for (idx, peak) in info.peaks.iter().enumerate() {
                            {
                                let bar_ratio = (idx as f32 + 0.5) / bar_count as f32;
                                let played = is_this_active && bar_ratio <= progress_ratio;
                                let height_pct = (peak * 100.0).clamp(12.0, 100.0);
                                let seek_secs = (idx as f32 / bar_count as f32) * total_secs;
                                let seek_path = info.full_path.clone();
                                let seek_title = title.clone();
                                rsx! {
                                    button {
                                        key: "hero-bar-{idx}",
                                        class: "wave-bar-btn",
                                        title: "Seek to {format_mm_ss(seek_secs)}",
                                        onclick: move |_| {
                                            if !is_this_active {
                                                state.play_or_toggle_audio_file(
                                                    seek_path.clone(),
                                                    seek_title.clone(),
                                                    Some(total_secs),
                                                );
                                            }
                                            state.seek_playback(seek_secs);
                                        },
                                        div {
                                            class: if played { "wave-bar-fill played" } else { "wave-bar-fill" },
                                            style: "height: {height_pct:.0}%;",
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Transport Controls right inside the Audio Tab
                    div { class: "inline-player-controls",
                        div { style: "display: flex; align-items: center; gap: 8px;",
                            button {
                                class: "btn btn-primary",
                                onclick: move |_| {
                                    state.play_or_toggle_audio_file(
                                        play_path.clone(),
                                        play_title.clone(),
                                        Some(total_secs),
                                    );
                                },
                                if is_playing_here {
                                    Icon { kind: IconKind::Pause, size: 13 }
                                    "Pause"
                                } else if is_paused_here {
                                    Icon { kind: IconKind::Play, size: 13 }
                                    "Resume"
                                } else {
                                    Icon { kind: IconKind::Play, size: 13 }
                                    "Play"
                                }
                            }

                            if is_this_active {
                                button {
                                    class: "btn",
                                    onclick: move |_| state.stop_playback(),
                                    Icon { kind: IconKind::Square, size: 12 }
                                    "Stop"
                                }
                            }

                            button {
                                class: "btn btn-ghost",
                                title: "Cycle playback speed",
                                onclick: move |_| state.cycle_playback_speed(),
                                "{snap.speed:.2}x"
                            }
                        }

                        span { class: "inline-player-time",
                            "{format_mm_ss(cur_secs)} / {format_mm_ss(total_secs)}"
                        }
                    }
                }

                // Embedded Full Transcript (ID3 USLT)
                div { class: "audio-transcript-card",
                    div { class: "studio-label",
                        span { "Embedded Transcript (ID3 USLT)" }
                        if !transcript.is_empty() {
                            span { class: "badge", "{transcript.split_whitespace().count()} words" }
                        }
                    }
                    if transcript.is_empty() {
                        div { style: "font-size: 12.5px; color: var(--text-muted);",
                            "No embedded transcript (`USLT`) tag was found in this audio file."
                        }
                    } else {
                        div { class: "audio-transcript-body", "{transcript}" }
                    }
                }

                // Full ID3v2 & TTS Provenance Metadata Table
                div { class: "audio-transcript-card",
                    div { class: "studio-label", "ID3v2 Metadata & TTS Provenance" }
                    div { class: "inline-meta-grid",
                        div { span { class: "inline-meta-key", "File:" } "{rel_path}" }
                        if !info.tags.title.is_empty() {
                            div { span { class: "inline-meta-key", "Title:" } "{info.tags.title}" }
                        }
                        if !info.tags.artist.is_empty() {
                            div { span { class: "inline-meta-key", "Artist:" } "{info.tags.artist}" }
                        }
                        if !info.tags.album.is_empty() {
                            div { span { class: "inline-meta-key", "Album:" } "{info.tags.album}" }
                        }
                        if !info.tags.genre.is_empty() {
                            div { span { class: "inline-meta-key", "Genre:" } "{info.tags.genre}" }
                        }
                        if let Some(track) = info.tags.track_number {
                            div { span { class: "inline-meta-key", "Track:" } "{track}" }
                        }
                        if !info.tags.publisher.is_empty() {
                            div { span { class: "inline-meta-key", "Publisher:" } "{info.tags.publisher}" }
                        }
                        if !info.tags.copyright.is_empty() {
                            div { span { class: "inline-meta-key", "Copyright:" } "{info.tags.copyright}" }
                        }
                        if !info.tags.comment.is_empty() {
                            div { span { class: "inline-meta-key", "Comment:" } "{info.tags.comment}" }
                        }
                        if let Some(ref prov) = provenance {
                            div { span { class: "inline-meta-key", "TTS Engine:" } "{prov.engine_name}" }
                            div { span { class: "inline-meta-key", "TTS Model:" } "{prov.model_id}" }
                            div { span { class: "inline-meta-key", "TTS Voice:" } "{prov.voice_name} ({prov.speed:.2}x)" }
                            if let Some(ref clip) = prov.reference_audio {
                                div { span { class: "inline-meta-key", "Clone Ref:" } "{clip}" }
                            }
                        }
                        for (k, v) in &info.tags.custom_tags {
                            div { key: "hero-tag-{k}", span { class: "inline-meta-key", "{k}:" } "{v}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn InlineAudioCard(
    embed: AudioEmbed,
    record: Option<gemcity_core::AudioExportRecord>,
) -> Element {
    let mut state = use_context::<AppState>();
    let mut show_transcript = use_signal(|| false);
    let mut show_tags = use_signal(|| false);

    let embed_path = embed.path.clone();
    let loaded = use_memo(move || {
        let _rev = *state.audio_revision.read();
        let full_path = state.resolve_audio_path(&embed_path)?;
        if !full_path.exists() {
            return None;
        }
        let inspection = gemcity_audio::inspect_audio_file(&full_path, 56).ok();
        let tags = gemcity_audio::read_id3_tags(&full_path).unwrap_or_default();
        let duration_secs = inspection.as_ref().map_or(0.0, |i| i.duration_secs);
        let peaks = inspection.map_or_else(|| vec![0.18; 56], |i| i.peaks);
        Some(LoadedInlineAudio {
            full_path,
            duration_secs,
            peaks,
            tags,
        })
    });

    let loaded_opt = loaded.read().clone();
    let snap = state.playback.read().clone();

    let is_this_active = loaded_opt
        .as_ref()
        .is_some_and(|l| snap.active_path.as_ref() == Some(&l.full_path));
    let is_playing_here = is_this_active && snap.is_playing;
    let is_paused_here = is_this_active && snap.is_paused;

    let total_secs = loaded_opt.as_ref().map_or_else(
        || record.as_ref().and_then(|r| r.duration_secs).unwrap_or(0.0),
        |l| l.duration_secs,
    );
    let cur_secs = if is_this_active {
        snap.position_secs
    } else {
        0.0
    };
    let progress_ratio = if total_secs > 0.01 {
        (cur_secs / total_secs).clamp(0.0, 1.0)
    } else {
        0.0
    };

    // Prefer live ID3 tags directly from the MP3, falling back to vault manifest
    let provenance = loaded_opt
        .as_ref()
        .and_then(|l| l.tags.provenance.clone())
        .or_else(|| record.as_ref().map(|r| r.provenance.clone()));

    let full_transcript = loaded_opt
        .as_ref()
        .map(|l| l.tags.full_text.clone())
        .filter(|t| !t.trim().is_empty())
        .or_else(|| record.as_ref().map(|r| r.full_text.clone()))
        .unwrap_or_default();

    let peaks = loaded_opt
        .as_ref()
        .map_or_else(|| vec![0.18; 56], |l| l.peaks.clone());
    let bar_count = peaks.len().max(1);
    let open_tab_rel = embed.path.clone();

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
                div { style: "display: flex; gap: 6px; align-items: center; flex-wrap: wrap;",
                    if let Some(ref prov) = provenance {
                        span { class: "badge badge-accent",
                            title: "Model: {prov.model_id}",
                            "{prov.engine_name} · {prov.voice_name}"
                        }
                    }
                    if let Some(ref info) = loaded_opt {
                        button {
                            class: "btn btn-sm btn-primary",
                            onclick: {
                                let path = info.full_path.clone();
                                let label = embed.label.clone();
                                let dur = info.duration_secs;
                                move |_| {
                                    state.play_or_toggle_audio_file(
                                        path.clone(),
                                        label.clone(),
                                        Some(dur),
                                    );
                                }
                            },
                            if is_playing_here {
                                Icon { kind: IconKind::Pause, size: 12 }
                                "Pause"
                            } else if is_paused_here {
                                Icon { kind: IconKind::Play, size: 12 }
                                "Resume"
                            } else {
                                Icon { kind: IconKind::Play, size: 12 }
                                "Play"
                            }
                        }
                    } else {
                        span { class: "badge badge-warn", "File not found" }
                    }

                    if !full_transcript.is_empty() {
                        button {
                            class: if *show_transcript.read() { "btn btn-sm active" } else { "btn btn-sm" },
                            onclick: move |_| {
                                let cur = *show_transcript.read();
                                show_transcript.set(!cur);
                            },
                            Icon { kind: IconKind::AlignLeft, size: 12 }
                            if *show_transcript.read() { "Hide Text" } else { "Transcript" }
                        }
                    }

                    if loaded_opt.is_some() {
                        button {
                            class: if *show_tags.read() { "btn btn-sm active" } else { "btn btn-sm" },
                            onclick: move |_| {
                                let cur = *show_tags.read();
                                show_tags.set(!cur);
                            },
                            Icon { kind: IconKind::Tag, size: 12 }
                            "Tags"
                        }
                        button {
                            class: "btn btn-sm btn-ghost",
                            title: "Open in dedicated Audio Tab",
                            onclick: move |_| state.open_audio_tab(&open_tab_rel),
                            "Open Tab"
                        }
                    }
                }
            }

            // Interactive clickable waveform scrubber
            div { class: "waveform-bars",
                for (idx, peak) in peaks.iter().enumerate() {
                    {
                        let bar_ratio = (idx as f32 + 0.5) / bar_count as f32;
                        let played = is_this_active && bar_ratio <= progress_ratio;
                        let height_pct = (peak * 100.0).clamp(12.0, 100.0);
                        let seek_secs = (idx as f32 / bar_count as f32) * total_secs;
                        let loaded_for_seek = loaded_opt.clone();
                        let label_for_seek = embed.label.clone();
                        rsx! {
                            button {
                                key: "bar-{idx}",
                                class: "wave-bar-btn",
                                title: "Seek to {format_mm_ss(seek_secs)}",
                                onclick: move |_| {
                                    if let Some(ref info) = loaded_for_seek {
                                        if !is_this_active {
                                            state.play_or_toggle_audio_file(
                                                info.full_path.clone(),
                                                label_for_seek.clone(),
                                                Some(info.duration_secs),
                                            );
                                        }
                                        state.seek_playback(seek_secs);
                                    }
                                },
                                div {
                                    class: if played { "wave-bar-fill played" } else { "wave-bar-fill" },
                                    style: "height: {height_pct:.0}%;",
                                }
                            }
                        }
                    }
                }
            }

            div { class: "inline-player-controls",
                span { class: "inline-player-time",
                    "{format_mm_ss(cur_secs)} / {format_mm_ss(total_secs)}"
                }
                if is_this_active {
                    div { style: "display: flex; gap: 6px; align-items: center;",
                        button {
                            class: "btn btn-sm btn-ghost",
                            onclick: move |_| state.cycle_playback_speed(),
                            "{snap.speed:.2}x"
                        }
                        button {
                            class: "btn btn-sm btn-ghost",
                            onclick: move |_| state.stop_playback(),
                            Icon { kind: IconKind::Square, size: 11 }
                            "Stop"
                        }
                    }
                }
            }

            if *show_transcript.read() && !full_transcript.is_empty() {
                div { class: "inline-drawer", style: "white-space: pre-wrap;",
                    "{full_transcript}"
                }
            }

            if *show_tags.read() {
                if let Some(ref info) = loaded_opt {
                    div { class: "inline-drawer",
                        div { class: "inline-meta-grid",
                            if !info.tags.title.is_empty() {
                                div { span { class: "inline-meta-key", "Title:" } "{info.tags.title}" }
                            }
                            if !info.tags.artist.is_empty() {
                                div { span { class: "inline-meta-key", "Artist:" } "{info.tags.artist}" }
                            }
                            if !info.tags.album.is_empty() {
                                div { span { class: "inline-meta-key", "Album:" } "{info.tags.album}" }
                            }
                            if !info.tags.genre.is_empty() {
                                div { span { class: "inline-meta-key", "Genre:" } "{info.tags.genre}" }
                            }
                            if let Some(ref prov) = info.tags.provenance {
                                div { span { class: "inline-meta-key", "Engine:" } "{prov.engine_name}" }
                                div { span { class: "inline-meta-key", "Model:" } "{prov.model_id}" }
                                div { span { class: "inline-meta-key", "Voice:" } "{prov.voice_name} ({prov.speed:.2}x)" }
                            }
                            for (k, v) in &info.tags.custom_tags {
                                div { key: "tag-{k}", span { class: "inline-meta-key", "{k}:" } "{v}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Collects unique audio embeds referenced inside the note's Markdown OR linked to this note
/// in the vault manifest so the Note Audio Player is always immediately accessible in Edit mode.
fn collect_note_audio_embeds(
    markdown: &str,
    note_rel_path: &str,
    manifest: &gemcity_core::VaultManifest,
) -> Vec<AudioEmbed> {
    let mut seen = BTreeSet::new();
    let mut embeds = Vec::new();

    for embed in extract_audio_embeds(markdown) {
        if seen.insert(embed.path.clone()) {
            embeds.push(embed);
        }
    }

    for rec in manifest.exports.values() {
        if rec.source_note_rel_path.as_deref() == Some(note_rel_path)
            && seen.insert(rec.audio_rel_path.clone())
        {
            embeds.push(AudioEmbed {
                label: rec.title.clone(),
                path: rec.audio_rel_path.clone(),
            });
        }
    }

    embeds
}

fn format_mm_ss(secs: f32) -> String {
    let total = secs.max(0.0).round() as u32;
    let mins = total / 60;
    let rem = total % 60;
    format!("{mins}:{rem:02}")
}

fn encode_base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = if chunk.len() > 1 { u32::from(chunk[1]) } else { 0 };
        let b2 = if chunk.len() > 2 { u32::from(chunk[2]) } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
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

async fn sync_rich_editor_to_state(state: &mut AppState) {
    let js = "return window.__gemcitySerializeMd ? window.__gemcitySerializeMd() : null;";
    if let Ok(val) = document::eval(js).await
        && let Some(md) = val.as_str()
        && *state.editor_content.peek() != md
    {
        state.editor_content.set(md.to_string());
        state.editor_dirty.set(true);
    }
}

fn exec_editor_format(mut state: AppState, action: &'static str) {
    spawn(async move {
        let action_json = serde_json::to_string(action).unwrap_or_else(|_| "\"\"".to_string());
        let js = format!(
            "{RICH_EDITOR_JS}\nreturn window.__gemcityFormat ? window.__gemcityFormat({action_json}) : null;"
        );
        if let Ok(val) = document::eval(&js).await
            && let Some(updated) = val.as_str()
        {
            state.editor_content.set(updated.to_string());
            state.editor_dirty.set(true);
        }
    });
}


