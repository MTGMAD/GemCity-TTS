use dioxus::prelude::*;

use crate::icons::{Icon, IconKind};
use crate::state::AppState;

#[component]
pub fn Mp3TagModal() -> Element {
    let mut state = use_context::<AppState>();
    let Some(dialog) = state.mp3_dialog.read().clone() else {
        return rsx! {};
    };

    let meta = dialog.metadata.clone();
    let provenance_summary = meta.provenance.as_ref().map_or_else(
        || "Not set".to_string(),
        |p| format!("{} · {} · {} ({:.2}x)", p.engine_name, p.model_id, p.voice_name, p.speed),
    );

    rsx! {
        div {
            class: "modal-overlay",
            onclick: move |_| state.mp3_dialog.set(None),

            div {
                class: "modal-window",
                onclick: move |evt| evt.stop_propagation(),

                div { class: "modal-header",
                    div {
                        h2 { "Export MP3 & ID3v2 Tags" }
                        div { style: "font-size: 11.5px; color: var(--text-muted); margin-top: 2px;",
                            "Embeds full transcript (USLT) and TTS Engine/Model/Voice provenance (TXXX)"
                        }
                    }
                    button {
                        class: "ghost-icon-btn",
                        onclick: move |_| state.mp3_dialog.set(None),
                        Icon { kind: IconKind::X, size: 15 }
                    }
                }

                div { class: "modal-body",
                    // Save destination
                    div { class: "studio-section",
                        div { class: "studio-label", "Output File Destination" }
                        div { style: "display: flex; gap: 8px;",
                            input {
                                class: "input",
                                value: "{dialog.output_path}",
                                oninput: move |evt| {
                                    if let Some(ref mut d) = *state.mp3_dialog.write() {
                                        d.output_path = evt.value();
                                    }
                                },
                            }
                            button {
                                class: "btn",
                                style: "white-space: nowrap;",
                                onclick: {
                                    let output_path_browse = dialog.output_path.clone();
                                    move |_| {
                                        let default_name = std::path::Path::new(&output_path_browse)
                                            .file_name()
                                            .map_or_else(
                                                || "story.mp3".to_string(),
                                                |n| n.to_string_lossy().into_owned(),
                                            );
                                        if let Some(path) = rfd::FileDialog::new()
                                            .set_title("Choose MP3 Save Location")
                                            .set_file_name(&default_name)
                                            .add_filter("MP3 Audio", &["mp3"])
                                            .save_file()
                                        {
                                            if let Some(ref mut d) = *state.mp3_dialog.write() {
                                                d.output_path = path.display().to_string();
                                            }
                                        }
                                    }
                                },
                                "Browse..."
                            }
                        }

                        label {
                            style: "display: flex; align-items: center; gap: 8px; font-size: 12px; color: var(--text-secondary); cursor: pointer;",
                            input {
                                r#type: "checkbox",
                                checked: dialog.insert_inline_player,
                                onchange: move |evt| {
                                    if let Some(ref mut d) = *state.mp3_dialog.write() {
                                        d.insert_inline_player = evt.checked();
                                    }
                                },
                            }
                            "Insert inline audio player embed into the current Markdown note"
                        }
                    }

                    // Tracked TTS Provenance
                    div { class: "studio-section",
                        div { class: "studio-label",
                            span { "Tracked TTS Provenance (TXXX)" }
                            span { class: "badge badge-accent", "Auto-Tracked" }
                        }
                        div { style: "font-size: 12px; font-family: var(--font-mono); color: var(--text-primary);",
                            "{provenance_summary}"
                        }
                    }

                    // Common ID3v2 Tags
                    div { class: "studio-section",
                        div { class: "studio-label", "Standard ID3v2 Tags" }
                        div { class: "form-grid-2",
                            div { class: "field-group",
                                label { class: "field-label", "Title (TIT2)" }
                                input {
                                    class: "input",
                                    value: "{meta.title}",
                                    oninput: move |evt| {
                                        if let Some(ref mut d) = *state.mp3_dialog.write() {
                                            d.metadata.title = evt.value();
                                        }
                                    },
                                }
                            }
                            div { class: "field-group",
                                label { class: "field-label", "Artist / Author (TPE1)" }
                                input {
                                    class: "input",
                                    placeholder: "Author or narrator name",
                                    value: "{meta.artist}",
                                    oninput: move |evt| {
                                        if let Some(ref mut d) = *state.mp3_dialog.write() {
                                            d.metadata.artist = evt.value();
                                        }
                                    },
                                }
                            }
                            div { class: "field-group",
                                label { class: "field-label", "Album / Book (TALB)" }
                                input {
                                    class: "input",
                                    value: "{meta.album}",
                                    oninput: move |evt| {
                                        if let Some(ref mut d) = *state.mp3_dialog.write() {
                                            d.metadata.album = evt.value();
                                        }
                                    },
                                }
                            }
                            div { class: "field-group",
                                label { class: "field-label", "Genre (TCON)" }
                                input {
                                    class: "input",
                                    value: "{meta.genre}",
                                    oninput: move |evt| {
                                        if let Some(ref mut d) = *state.mp3_dialog.write() {
                                            d.metadata.genre = evt.value();
                                        }
                                    },
                                }
                            }
                            div { class: "field-group",
                                label { class: "field-label", "Year (TDRC)" }
                                input {
                                    class: "input",
                                    r#type: "number",
                                    value: "{meta.year.map(|y| y.to_string()).unwrap_or_default()}",
                                    oninput: move |evt| {
                                        if let Some(ref mut d) = *state.mp3_dialog.write() {
                                            d.metadata.year = evt.value().parse::<i32>().ok();
                                        }
                                    },
                                }
                            }
                            div { class: "field-group",
                                label { class: "field-label", "Track Number (TRCK)" }
                                input {
                                    class: "input",
                                    r#type: "number",
                                    placeholder: "1",
                                    value: "{meta.track_number.map(|t| t.to_string()).unwrap_or_default()}",
                                    oninput: move |evt| {
                                        if let Some(ref mut d) = *state.mp3_dialog.write() {
                                            d.metadata.track_number = evt.value().parse::<u32>().ok();
                                        }
                                    },
                                }
                            }
                            div { class: "field-group",
                                label { class: "field-label", "Publisher (TPUB)" }
                                input {
                                    class: "input",
                                    value: "{meta.publisher}",
                                    oninput: move |evt| {
                                        if let Some(ref mut d) = *state.mp3_dialog.write() {
                                            d.metadata.publisher = evt.value();
                                        }
                                    },
                                }
                            }
                            div { class: "field-group",
                                label { class: "field-label", "Copyright (TCOP)" }
                                input {
                                    class: "input",
                                    value: "{meta.copyright}",
                                    oninput: move |evt| {
                                        if let Some(ref mut d) = *state.mp3_dialog.write() {
                                            d.metadata.copyright = evt.value();
                                        }
                                    },
                                }
                            }
                        }

                        div { class: "field-group",
                            label { class: "field-label", "Comment (COMM)" }
                            input {
                                class: "input",
                                value: "{meta.comment}",
                                oninput: move |evt| {
                                    if let Some(ref mut d) = *state.mp3_dialog.write() {
                                        d.metadata.comment = evt.value();
                                    }
                                },
                            }
                        }
                    }

                    // Additional Custom TXXX Tags
                    div { class: "studio-section",
                        div { class: "studio-label", "Additional Custom Tags (TXXX)" }
                        for (k, v) in meta.custom_tags.clone() {
                            div {
                                key: "{k}",
                                style: "display: flex; align-items: center; justify-content: space-between; gap: 8px; font-size: 12px; padding: 4px 8px; background: var(--bg-input); border-radius: 5px; border: 1px solid var(--border);",
                                span { style: "font-family: var(--font-mono);", "{k} = {v}" }
                                button {
                                    class: "ghost-icon-btn",
                                    style: "width: 22px; height: 22px;",
                                    onclick: move |_| {
                                        if let Some(ref mut d) = *state.mp3_dialog.write() {
                                            d.metadata.custom_tags.remove(&k);
                                        }
                                    },
                                    Icon { kind: IconKind::X, size: 12 }
                                }
                            }
                        }
                        div { style: "display: flex; gap: 8px;",
                            input {
                                class: "input",
                                placeholder: "Key (e.g. SERIES, CHAPTER)",
                                value: "{dialog.new_custom_key}",
                                oninput: move |evt| {
                                    if let Some(ref mut d) = *state.mp3_dialog.write() {
                                        d.new_custom_key = evt.value();
                                    }
                                },
                            }
                            input {
                                class: "input",
                                placeholder: "Value",
                                value: "{dialog.new_custom_value}",
                                oninput: move |evt| {
                                    if let Some(ref mut d) = *state.mp3_dialog.write() {
                                        d.new_custom_value = evt.value();
                                    }
                                },
                            }
                            button {
                                class: "btn",
                                style: "white-space: nowrap;",
                                onclick: move |_| {
                                    if let Some(ref mut d) = *state.mp3_dialog.write() {
                                        let k = d.new_custom_key.trim().to_string();
                                        let v = d.new_custom_value.trim().to_string();
                                        if !k.is_empty() {
                                            d.metadata.custom_tags.insert(k, v);
                                            d.new_custom_key.clear();
                                            d.new_custom_value.clear();
                                        }
                                    }
                                },
                                "Add"
                            }
                        }
                    }

                    // Optional Cover Art (APIC)
                    div { class: "studio-section",
                        div { class: "studio-label", "Cover Art (ID3 APIC)" }
                        div { style: "display: flex; align-items: center; gap: 8px;",
                            button {
                                class: "btn btn-sm",
                                onclick: move |_| {
                                    if let Some(img_path) = rfd::FileDialog::new()
                                        .set_title("Choose Cover Art Image")
                                        .add_filter("Images", &["png", "jpg", "jpeg"])
                                        .pick_file()
                                        && let Ok(bytes) = std::fs::read(&img_path)
                                    {
                                        let mime = if img_path
                                            .extension()
                                            .and_then(|e| e.to_str())
                                            .is_some_and(|e| e.eq_ignore_ascii_case("png"))
                                        {
                                            "image/png"
                                        } else {
                                            "image/jpeg"
                                        }
                                        .to_string();
                                        let label = img_path.file_name().map_or_else(
                                            || "cover".to_string(),
                                            |n| n.to_string_lossy().into_owned(),
                                        );
                                        if let Some(ref mut d) = *state.mp3_dialog.write() {
                                            d.metadata.cover_art = Some(gemcity_audio::CoverArt {
                                                mime_type: mime,
                                                data: bytes,
                                            });
                                            d.cover_art_label = Some(label);
                                        }
                                    }
                                },
                                Icon { kind: IconKind::Image, size: 13 }
                                "Choose Image..."
                            }
                            if let Some(ref lbl) = dialog.cover_art_label {
                                span { class: "badge", "{lbl}" }
                                button {
                                    class: "btn btn-sm btn-ghost",
                                    onclick: move |_| {
                                        if let Some(ref mut d) = *state.mp3_dialog.write() {
                                            d.metadata.cover_art = None;
                                            d.cover_art_label = None;
                                        }
                                    },
                                    "Remove"
                                }
                            } else {
                                span { style: "font-size: 11.5px; color: var(--text-muted);",
                                    "Optional PNG or JPEG cover embedded in MP3"
                                }
                            }
                        }
                    }

                    // Full Embedded Transcript Text (USLT)
                    div { class: "studio-section",
                        div { class: "studio-label",
                            span { "Embedded Full Transcript (ID3 USLT)" }
                            span { class: "badge", "{meta.full_text.chars().count()} chars" }
                        }
                        textarea {
                            class: "textarea",
                            rows: "5",
                            value: "{meta.full_text}",
                            oninput: move |evt| {
                                if let Some(ref mut d) = *state.mp3_dialog.write() {
                                    d.metadata.full_text = evt.value();
                                }
                            },
                        }
                    }
                }

                div { class: "modal-footer",
                    span { style: "font-size: 11.5px; color: var(--text-muted);",
                        "Encodes MP3 via LAME with ID3v2.3 tags, USLT transcript & TTS provenance."
                    }
                    div { style: "display: flex; gap: 8px;",
                        button {
                            class: "btn",
                            onclick: move |_| state.mp3_dialog.set(None),
                            "Cancel"
                        }
                        button {
                            class: "btn btn-primary",
                            onclick: move |_| state.export_mp3_now(),
                            Icon { kind: IconKind::Download, size: 13 }
                            "Export MP3"
                        }
                    }
                }
            }
        }
    }
}
