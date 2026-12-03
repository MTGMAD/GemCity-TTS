use dioxus::prelude::*;

use crate::icons::{Icon, IconKind};
use crate::state::{AppState, VaultContextTarget};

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
                    state.read_aloud(&raw);
                },
                span { class: "context-item-left",
                    Icon { kind: IconKind::Play, size: 13 }
                    span {
                        if has_selection { "Read Selection" } else { "Read Full Story" }
                    }
                }
                span { class: "context-shortcut", "CPU" }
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
                span { class: "context-item-left",
                    Icon { kind: IconKind::Download, size: 13 }
                    span {
                        if has_selection {
                            "Export Selection to MP3..."
                        } else {
                            "Export Note to MP3..."
                        }
                    }
                }
                span { class: "context-shortcut", "ID3" }
            }

            if has_selection {
                button {
                    class: "context-item",
                    onclick: move |_| {
                        state.context_menu.set(None);
                        let full = state.editor_content.read().clone();
                        state.open_mp3_export_dialog(&full);
                    },
                    span { class: "context-item-left",
                        Icon { kind: IconKind::AudioLines, size: 13 }
                        span { "Export Entire Note to MP3..." }
                    }
                }
            }

            div { class: "context-divider" }
            div { class: "context-section-title", "Emotion Tag (Chatterbox-Nano)" }

            div { class: "chip-row", style: "padding: 4px 7px 6px;",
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

/// Obsidian-style right-click context menu for Vault folders, notes, audio files, and root space.
#[component]
pub fn VaultContextMenu() -> Element {
    let mut state = use_context::<AppState>();
    let Some(menu) = state.vault_context_menu.read().clone() else {
        return rsx! {};
    };

    rsx! {
        div {
            class: "context-backdrop",
            onclick: move |_| state.vault_context_menu.set(None),
            oncontextmenu: move |evt| {
                evt.prevent_default();
                state.vault_context_menu.set(None);
            },
        }
        div {
            class: "context-menu",
            style: "left: {menu.x}px; top: {menu.y}px;",

            match menu.target {
                VaultContextTarget::Root => rsx! {
                    button {
                        class: "context-item",
                        onclick: move |_| {
                            state.vault_context_menu.set(None);
                            state.create_note_in(None);
                        },
                        span { class: "context-item-left",
                            Icon { kind: IconKind::FilePlus, size: 13 }
                            span { "New Note" }
                        }
                    }
                    button {
                        class: "context-item",
                        onclick: move |_| {
                            state.vault_context_menu.set(None);
                            state.create_folder_in(None);
                        },
                        span { class: "context-item-left",
                            Icon { kind: IconKind::FolderPlus, size: 13 }
                            span { "New Folder" }
                        }
                    }
                    div { class: "context-divider" }
                    button {
                        class: "context-item",
                        onclick: move |_| {
                            state.vault_context_menu.set(None);
                            state.toggle_expand_all();
                        },
                        span { class: "context-item-left",
                            Icon { kind: IconKind::ChevronsUpDown, size: 13 }
                            span { "Expand / Collapse All" }
                        }
                    }
                    button {
                        class: "context-item",
                        onclick: move |_| {
                            state.vault_context_menu.set(None);
                            if let Some(folder) = rfd::FileDialog::new()
                                .set_title("Open GemCity-TTS Vault Folder")
                                .pick_folder()
                            {
                                state.open_vault_at(&folder);
                            }
                        },
                        span { class: "context-item-left",
                            Icon { kind: IconKind::FolderInput, size: 13 }
                            span { "Open Another Vault..." }
                        }
                    }
                },

                VaultContextTarget::Folder(rel) => {
                    let rel_note = rel.clone();
                    let rel_dir = rel.clone();
                    let rel_ren = rel.clone();
                    let rel_del = rel;
                    rsx! {
                        button {
                            class: "context-item",
                            onclick: move |_| {
                                state.vault_context_menu.set(None);
                                state.create_note_in(Some(&rel_note));
                            },
                            span { class: "context-item-left",
                                Icon { kind: IconKind::FilePlus, size: 13 }
                                span { "New Note in Folder" }
                            }
                        }
                        button {
                            class: "context-item",
                            onclick: move |_| {
                                state.vault_context_menu.set(None);
                                state.create_folder_in(Some(&rel_dir));
                            },
                            span { class: "context-item-left",
                                Icon { kind: IconKind::FolderPlus, size: 13 }
                                span { "New Subfolder" }
                            }
                        }
                        div { class: "context-divider" }
                        button {
                            class: "context-item",
                            onclick: move |_| {
                                state.vault_context_menu.set(None);
                                state.begin_inline_rename(&rel_ren);
                            },
                            span { class: "context-item-left",
                                Icon { kind: IconKind::Pencil, size: 13 }
                                span { "Rename" }
                            }
                        }
                        button {
                            class: "context-item danger",
                            onclick: move |_| {
                                state.vault_context_menu.set(None);
                                state.request_delete(&rel_del, true);
                            },
                            span { class: "context-item-left",
                                Icon { kind: IconKind::Trash, size: 13 }
                                span { "Delete Folder" }
                            }
                        }
                    }
                }

                VaultContextTarget::Note(rel) => {
                    let rel_open = rel.clone();
                    let rel_ren = rel.clone();
                    let rel_dup = rel.clone();
                    let rel_exp = rel.clone();
                    let rel_del = rel;
                    rsx! {
                        button {
                            class: "context-item",
                            onclick: move |_| {
                                state.vault_context_menu.set(None);
                                state.open_note(&rel_open);
                            },
                            span { class: "context-item-left",
                                Icon { kind: IconKind::FileText, size: 13 }
                                span { "Open" }
                            }
                        }
                        button {
                            class: "context-item",
                            onclick: move |_| {
                                state.vault_context_menu.set(None);
                                state.begin_inline_rename(&rel_ren);
                            },
                            span { class: "context-item-left",
                                Icon { kind: IconKind::Pencil, size: 13 }
                                span { "Rename" }
                            }
                        }
                        button {
                            class: "context-item",
                            onclick: move |_| {
                                state.vault_context_menu.set(None);
                                state.duplicate_note(&rel_dup);
                            },
                            span { class: "context-item-left",
                                Icon { kind: IconKind::Copy, size: 13 }
                                span { "Make a Copy" }
                            }
                        }
                        button {
                            class: "context-item",
                            onclick: move |_| {
                                state.vault_context_menu.set(None);
                                state.open_note(&rel_exp);
                                let full = state.editor_content.read().clone();
                                state.open_mp3_export_dialog(&full);
                            },
                            span { class: "context-item-left",
                                Icon { kind: IconKind::Download, size: 13 }
                                span { "Export to MP3..." }
                            }
                        }
                        div { class: "context-divider" }
                        button {
                            class: "context-item danger",
                            onclick: move |_| {
                                state.vault_context_menu.set(None);
                                state.request_delete(&rel_del, false);
                            },
                            span { class: "context-item-left",
                                Icon { kind: IconKind::Trash, size: 13 }
                                span { "Delete" }
                            }
                        }
                    }
                }

                VaultContextTarget::Audio(rel) => {
                    let rel_open = rel.clone();
                    let rel_ren = rel.clone();
                    let rel_del = rel;
                    rsx! {
                        button {
                            class: "context-item",
                            onclick: move |_| {
                                state.vault_context_menu.set(None);
                                state.open_audio_tab(&rel_open);
                            },
                            span { class: "context-item-left",
                                Icon { kind: IconKind::AudioLines, size: 13 }
                                span { "Open in Tab" }
                            }
                        }
                        button {
                            class: "context-item",
                            onclick: move |_| {
                                state.vault_context_menu.set(None);
                                state.begin_inline_rename(&rel_ren);
                            },
                            span { class: "context-item-left",
                                Icon { kind: IconKind::Pencil, size: 13 }
                                span { "Rename" }
                            }
                        }
                        div { class: "context-divider" }
                        button {
                            class: "context-item danger",
                            onclick: move |_| {
                                state.vault_context_menu.set(None);
                                state.request_delete(&rel_del, false);
                            },
                            span { class: "context-item-left",
                                Icon { kind: IconKind::Trash, size: 13 }
                                span { "Delete" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Safe confirmation dialog before deleting a note or folder.
#[component]
pub fn DeleteConfirmModal() -> Element {
    let mut state = use_context::<AppState>();
    let Some(target) = state.confirm_delete.read().clone() else {
        return rsx! {};
    };

    let heading = if target.is_folder {
        "Delete Folder"
    } else {
        "Delete File"
    };

    rsx! {
        div {
            class: "modal-overlay",
            onclick: move |_| state.confirm_delete.set(None),

            div {
                class: "modal-window modal-compact",
                onclick: move |evt| evt.stop_propagation(),

                div { class: "modal-header",
                    h2 { "{heading}" }
                    button {
                        class: "ghost-icon-btn",
                        onclick: move |_| state.confirm_delete.set(None),
                        Icon { kind: IconKind::X, size: 15 }
                    }
                }

                div { class: "modal-body",
                    div { style: "font-size: 13px; line-height: 1.55; color: var(--text-secondary);",
                        "Are you sure you want to permanently delete "
                        strong { style: "color: var(--text-primary);", "\"{target.display_name}\"" }
                        if target.is_folder {
                            " and all notes inside it?"
                        } else {
                            "?"
                        }
                    }
                }

                div { class: "modal-footer",
                    span {}
                    div { style: "display: flex; gap: 8px;",
                        button {
                            class: "btn",
                            onclick: move |_| state.confirm_delete.set(None),
                            "Cancel"
                        }
                        button {
                            class: "btn btn-danger",
                            onclick: move |_| state.confirm_delete_now(),
                            Icon { kind: IconKind::Trash, size: 13 }
                            "Delete"
                        }
                    }
                }
            }
        }
    }
}
