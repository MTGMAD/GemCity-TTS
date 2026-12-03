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
pub fn TransportBar() -> Element {
    let mut state = use_context::<AppState>();
    let snap = state.playback.read().clone();

    if !snap.is_playing && !snap.is_paused {
        return rsx! {};
    }

    let pct = if snap.duration_secs > 0.01 {
        ((snap.position_secs / snap.duration_secs) * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };
    let label = snap
        .active_label
        .unwrap_or_else(|| "Playing Audio".to_string());

    rsx! {
        div { class: "transport-bar",
            div { class: "transport-left",
                button {
                    class: "ghost-icon-btn",
                    title: if snap.is_paused { "Resume" } else { "Pause" },
                    onclick: move |_| state.toggle_pause_playback(),
                    if snap.is_paused {
                        Icon { kind: IconKind::Play, size: 14 }
                    } else {
                        Icon { kind: IconKind::Pause, size: 14 }
                    }
                }
                button {
                    class: "ghost-icon-btn",
                    title: "Stop",
                    onclick: move |_| state.stop_playback(),
                    Icon { kind: IconKind::Square, size: 12 }
                }
                span { class: "transport-title", title: "{label}", "{label}" }
            }

            div { class: "transport-progress",
                span { class: "inline-player-time", "{format_mm_ss(snap.position_secs)}" }
                div { class: "transport-track",
                    div { class: "transport-track-fill", style: "width: {pct:.1}%;" }
                }
                span { class: "inline-player-time", "{format_mm_ss(snap.duration_secs)}" }
            }

            button {
                class: "btn btn-sm btn-ghost",
                title: "Cycle playback speed",
                onclick: move |_| state.cycle_playback_speed(),
                "{snap.speed:.2}x"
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

#[component]
fn InlineAudioCard(
    embed: gemcity_core::AudioEmbed,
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

fn format_mm_ss(secs: f32) -> String {
    let total = secs.max(0.0).round() as u32;
    let mins = total / 60;
    let rem = total % 60;
    format!("{mins}:{rem:02}")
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
