use dioxus::prelude::*;
use gemcity_core::{Vault, VaultEntry, VaultEntryKind, VaultSortOrder};

use crate::icons::{Icon, IconKind};
use crate::state::{AppState, VaultContextMenuState, VaultContextTarget, display_note_title};

#[component]
pub fn VaultSidebar() -> Element {
    let mut state = use_context::<AppState>();
    let mut drop_root_over = use_signal(|| false);

    let vault_name = state
        .vault
        .read()
        .as_ref()
        .map_or_else(|| "Open Vault".to_string(), Vault::name);
    let search_open = *state.vault_search_open.read();
    let search_query = state.vault_search.read().clone();
    let sort_order = *state.vault_sort.read();
    let full_tree = state.vault_tree.read().clone();
    let visible_tree = Vault::filter_tree(&full_tree, &search_query);

    rsx! {
        aside { class: "left-sidebar",
            // Obsidian-style compact icon action bar
            div { class: "vault-toolbar",
                div { class: "vault-toolbar-actions",
                    button {
                        class: "ghost-icon-btn",
                        title: "New Note (creates in selected folder or root)",
                        onclick: move |_| {
                            let folder = state.selected_folder.read().clone();
                            state.create_note_in(folder.as_deref());
                        },
                        Icon { kind: IconKind::FilePlus, size: 15 }
                    }
                    button {
                        class: "ghost-icon-btn",
                        title: "New Folder (creates in selected folder or root)",
                        onclick: move |_| {
                            let folder = state.selected_folder.read().clone();
                            state.create_folder_in(folder.as_deref());
                        },
                        Icon { kind: IconKind::FolderPlus, size: 15 }
                    }
                    button {
                        class: "ghost-icon-btn",
                        title: if sort_order == VaultSortOrder::NameAsc {
                            "Sort Order: A → Z (click to reverse)"
                        } else {
                            "Sort Order: Z → A (click to reverse)"
                        },
                        onclick: move |_| state.toggle_sort(),
                        Icon { kind: IconKind::ArrowUpDown, size: 14 }
                    }
                    button {
                        class: "ghost-icon-btn",
                        title: "Expand / Collapse All Folders",
                        onclick: move |_| state.toggle_expand_all(),
                        Icon { kind: IconKind::ChevronsUpDown, size: 14 }
                    }
                }

                button {
                    class: if search_open || !search_query.is_empty() { "ghost-icon-btn active" } else { "ghost-icon-btn" },
                    title: "Filter Vault Files",
                    onclick: move |_| {
                        let next = !*state.vault_search_open.read();
                        state.vault_search_open.set(next);
                        if !next {
                            state.vault_search.set(String::new());
                        }
                    },
                    Icon { kind: IconKind::Search, size: 14 }
                }
            }

            if search_open || !search_query.is_empty() {
                div { class: "vault-search-bar",
                    input {
                        class: "input",
                        r#type: "search",
                        placeholder: "Filter files...",
                        value: "{search_query}",
                        oninput: move |evt| state.vault_search.set(evt.value()),
                    }
                }
            }

            // Tree Area — supports clicking empty area to target root, drag-drop to root, and right-click menu
            div {
                class: if *drop_root_over.read() { "vault-tree drop-root-active" } else { "vault-tree" },
                onclick: move |_| {
                    state.selected_folder.set(None);
                },
                oncontextmenu: move |evt| {
                    evt.prevent_default();
                    let coords = evt.client_coordinates();
                    state.vault_context_menu.set(Some(VaultContextMenuState {
                        x: coords.x,
                        y: coords.y,
                        target: VaultContextTarget::Root,
                    }));
                },
                ondragover: move |evt| {
                    evt.prevent_default();
                    if state.dragged_path.read().is_some() {
                        drop_root_over.set(true);
                    }
                },
                ondragleave: move |_| drop_root_over.set(false),
                ondrop: move |evt| {
                    evt.prevent_default();
                    drop_root_over.set(false);
                    let dragged_opt = state.dragged_path.read().clone();
                    if let Some(src) = dragged_opt {
                        state.dragged_path.set(None);
                        state.move_entry(&src, None);
                    }
                },

                if visible_tree.is_empty() {
                    div {
                        style: "padding: 28px 14px; font-size: 12px; color: var(--text-muted); text-align: center; line-height: 1.5;",
                        if search_query.is_empty() {
                            "Vault is empty. Click the new note icon above or right-click here."
                        } else {
                            "No matching files."
                        }
                    }
                } else {
                    for entry in visible_tree {
                        VaultTreeNode {
                            key: "{entry.rel_path}",
                            entry,
                        }
                    }
                }
            }

            // Obsidian-style bottom Vault Switcher bar
            div { class: "vault-footer",
                button {
                    class: "vault-switcher-btn",
                    title: "Switch Vault Folder",
                    onclick: move |_| {
                        if let Some(folder) = rfd::FileDialog::new()
                            .set_title("Open GemCity-TTS Vault Folder")
                            .pick_folder()
                        {
                            state.open_vault_at(&folder);
                        }
                    },
                    Icon { kind: IconKind::FolderInput, size: 14 }
                    span { class: "vault-switcher-name", "{vault_name}" }
                }
            }
        }
    }
}

#[component]
fn VaultTreeNode(entry: VaultEntry) -> Element {
    let mut state = use_context::<AppState>();
    let mut drop_over = use_signal(|| false);

    let is_active_note = state.active_note_path.read().as_deref() == Some(entry.rel_path.as_str());
    let is_focused_folder = entry.kind == VaultEntryKind::Folder
        && state.selected_folder.read().as_deref() == Some(entry.rel_path.as_str());
    let is_expanded = state.expanded_folders.read().contains(&entry.rel_path);
    let is_renaming = state.inline_rename_path.read().as_deref() == Some(entry.rel_path.as_str());
    let rename_val = state.inline_rename_value.read().clone();

    let kind = entry.kind;
    let display_label = match kind {
        VaultEntryKind::Markdown => display_note_title(&entry.rel_path),
        _ => entry.name.clone(),
    };

    let rel_click = entry.rel_path.clone();
    let rel_dbl = entry.rel_path.clone();
    let rel_ctx = entry.rel_path.clone();
    let rel_drag = entry.rel_path.clone();
    let rel_drop = entry.rel_path.clone();

    let row_class = if *drop_over.read() {
        "tree-row drop-target"
    } else if is_active_note {
        "tree-row selected"
    } else if is_focused_folder {
        "tree-row folder-focused"
    } else {
        "tree-row"
    };

    rsx! {
        div {
            div {
                class: "{row_class}",
                draggable: !is_renaming,
                ondragstart: move |_| {
                    state.dragged_path.set(Some(rel_drag.clone()));
                },
                ondragend: move |_| {
                    state.dragged_path.set(None);
                    drop_over.set(false);
                },
                ondragover: move |evt| {
                    if kind == VaultEntryKind::Folder && state.dragged_path.read().is_some() {
                        evt.prevent_default();
                        evt.stop_propagation();
                        drop_over.set(true);
                    }
                },
                ondragleave: move |_| {
                    drop_over.set(false);
                },
                ondrop: move |evt| {
                    if kind == VaultEntryKind::Folder {
                        evt.prevent_default();
                        evt.stop_propagation();
                        drop_over.set(false);
                        let dragged_opt = state.dragged_path.read().clone();
                        if let Some(src) = dragged_opt {
                            state.dragged_path.set(None);
                            state.move_entry(&src, Some(&rel_drop));
                        }
                    }
                },
                onclick: move |evt| {
                    evt.stop_propagation();
                    if is_renaming {
                        return;
                    }
                    match kind {
                        VaultEntryKind::Folder => {
                            state.selected_folder.set(Some(rel_click.clone()));
                            let mut folders = state.expanded_folders.write();
                            if folders.contains(&rel_click) {
                                folders.remove(&rel_click);
                            } else {
                                folders.insert(rel_click.clone());
                            }
                        }
                        VaultEntryKind::Markdown => {
                            state.open_note(&rel_click);
                        }
                        VaultEntryKind::Audio => {
                            if let Some(full_path) = state.resolve_audio_path(&rel_click) {
                                state.play_or_toggle_audio_file(
                                    full_path,
                                    display_note_title(&rel_click),
                                    None,
                                );
                            }
                        }
                        VaultEntryKind::Other => {}
                    }
                },
                ondoubleclick: move |evt| {
                    evt.stop_propagation();
                    state.begin_inline_rename(&rel_dbl);
                },
                oncontextmenu: move |evt| {
                    evt.prevent_default();
                    evt.stop_propagation();
                    let coords = evt.client_coordinates();
                    let target = match kind {
                        VaultEntryKind::Folder => VaultContextTarget::Folder(rel_ctx.clone()),
                        VaultEntryKind::Markdown => VaultContextTarget::Note(rel_ctx.clone()),
                        VaultEntryKind::Audio | VaultEntryKind::Other => {
                            VaultContextTarget::Audio(rel_ctx.clone())
                        }
                    };
                    state.vault_context_menu.set(Some(VaultContextMenuState {
                        x: coords.x,
                        y: coords.y,
                        target,
                    }));
                },

                // Chevron for folders (fixed spacer for files so alignment stays crisp)
                span { class: "tree-chevron",
                    if kind == VaultEntryKind::Folder {
                        if is_expanded {
                            Icon { kind: IconKind::ChevronDown, size: 13 }
                        } else {
                            Icon { kind: IconKind::ChevronRight, size: 13 }
                        }
                    }
                }

                // Crisp monochrome SVG type icon
                span { class: "tree-icon",
                    match kind {
                        VaultEntryKind::Folder => rsx! {
                            if is_expanded {
                                Icon { kind: IconKind::FolderOpen, size: 14 }
                            } else {
                                Icon { kind: IconKind::Folder, size: 14 }
                            }
                        },
                        VaultEntryKind::Markdown => rsx! {
                            Icon { kind: IconKind::FileText, size: 14 }
                        },
                        VaultEntryKind::Audio => rsx! {
                            Icon { kind: IconKind::AudioLines, size: 14 }
                        },
                        VaultEntryKind::Other => rsx! {
                            Icon { kind: IconKind::FileText, size: 14 }
                        },
                    }
                }

                // Inline Rename Input OR Clean Label
                if is_renaming {
                    input {
                        id: "tree-inline-rename-input",
                        class: "tree-inline-input",
                        value: "{rename_val}",
                        onclick: move |evt| evt.stop_propagation(),
                        oninput: move |evt| state.inline_rename_value.set(evt.value()),
                        onblur: move |_| state.commit_inline_rename(),
                        onkeydown: move |evt| {
                            if evt.key() == Key::Enter {
                                evt.prevent_default();
                                state.commit_inline_rename();
                            } else if evt.key() == Key::Escape {
                                evt.prevent_default();
                                state.cancel_inline_rename();
                            }
                        },
                    }
                } else {
                    span { class: "tree-label", title: "{entry.rel_path}", "{display_label}" }
                    if kind == VaultEntryKind::Audio {
                        span { class: "tree-ext-badge", "MP3" }
                    }
                }
            }

            if kind == VaultEntryKind::Folder && is_expanded {
                div {
                    class: "tree-children-group",
                    style: "border-left: 1px solid var(--guide-line); margin-left: 15px; padding-left: 4px;",
                    for child in entry.children {
                        VaultTreeNode {
                            key: "{child.rel_path}",
                            entry: child,
                        }
                    }
                }
            }
        }
    }
}
