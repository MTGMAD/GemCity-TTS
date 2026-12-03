use dioxus::prelude::*;
use gemcity_core::{Vault, VaultEntry, VaultEntryKind};

use crate::state::AppState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CreateMode {
    None,
    NewNote,
    NewFolder,
}

#[component]
pub fn VaultSidebar() -> Element {
    let mut state = use_context::<AppState>();
    let mut create_mode = use_signal(|| CreateMode::None);
    let mut create_input = use_signal(String::new);
    let mut rename_target = use_signal(|| Option::<String>::None);
    let mut rename_input = use_signal(String::new);

    let vault_name = state
        .vault
        .read()
        .as_ref()
        .map_or_else(|| "No Vault".to_string(), Vault::name);
    let search_query = state.vault_search.read().clone();
    let full_tree = state.vault_tree.read().clone();
    let visible_tree = Vault::filter_tree(&full_tree, &search_query);

    rsx! {
        aside { class: "left-sidebar",
            div { class: "sidebar-header",
                span { class: "sidebar-title", "Story Vault" }
                button {
                    class: "btn btn-sm",
                    title: "Switch or open another vault folder",
                    onclick: move |_| {
                        if let Some(folder) = rfd::FileDialog::new()
                            .set_title("Open GemCity-TTS Vault Folder")
                            .pick_folder()
                        {
                            state.open_vault_at(&folder);
                        }
                    },
                    "Switch"
                }
            }

            div { class: "vault-bar",
                div { class: "vault-name-row",
                    span { class: "vault-name", title: "{vault_name}", "📁 {vault_name}" }
                    div { class: "vault-actions",
                        button {
                            class: "btn btn-sm",
                            title: "New Markdown Story",
                            onclick: move |_| {
                                create_input.set(String::new());
                                create_mode.set(CreateMode::NewNote);
                            },
                            "+ Note"
                        }
                        button {
                            class: "btn btn-sm",
                            title: "New Folder",
                            onclick: move |_| {
                                create_input.set(String::new());
                                create_mode.set(CreateMode::NewFolder);
                            },
                            "+ Dir"
                        }
                    }
                }

                input {
                    class: "input",
                    r#type: "search",
                    placeholder: "Filter stories & audio...",
                    value: "{search_query}",
                    oninput: move |evt| state.vault_search.set(evt.value()),
                }
            }

            if *create_mode.read() != CreateMode::None {
                div { class: "inline-create-box",
                    div { class: "field-label",
                        if *create_mode.read() == CreateMode::NewNote {
                            "New note path (e.g. chapters/scene-1.md)"
                        } else {
                            "New folder path (e.g. chapters)"
                        }
                    }
                    input {
                        class: "input",
                        placeholder: if *create_mode.read() == CreateMode::NewNote { "chapter-1.md" } else { "chapters" },
                        value: "{create_input}",
                        oninput: move |evt| create_input.set(evt.value()),
                    }
                    div { style: "display: flex; gap: 6px; justify-content: flex-end;",
                        button {
                            class: "btn btn-sm",
                            onclick: move |_| create_mode.set(CreateMode::None),
                            "Cancel"
                        }
                        button {
                            class: "btn btn-sm btn-primary",
                            onclick: move |_| {
                                let name = create_input.read().trim().to_string();
                                if name.is_empty() {
                                    return;
                                }
                                let mode = *create_mode.read();
                                let op = {
                                    let vault_guard = state.vault.read();
                                    vault_guard.as_ref().map(|v| match mode {
                                        CreateMode::NewNote => {
                                            let title = std::path::Path::new(&name)
                                                .file_stem()
                                                .map_or_else(
                                                    || "Untitled".to_string(),
                                                    |s| s.to_string_lossy().into_owned(),
                                                );
                                            v.create_note(&name, &format!("# {title}\n\n"))
                                        }
                                        CreateMode::NewFolder => v.create_folder(&name),
                                        CreateMode::None => Ok(String::new()),
                                    })
                                };
                                match op {
                                    Some(Ok(created)) => {
                                        state.refresh_vault_tree();
                                        if mode == CreateMode::NewNote {
                                            state.open_note(&created);
                                        }
                                        create_mode.set(CreateMode::None);
                                    }
                                    Some(Err(err)) => state.notify(format!("Create failed: {err}")),
                                    None => state.notify("No vault open."),
                                }
                            },
                            "Create"
                        }
                    }
                }
            }

            if let Some(target_rel) = rename_target.read().clone() {
                div { class: "inline-create-box",
                    div { class: "field-label", "Rename `{target_rel}`" }
                    input {
                        class: "input",
                        value: "{rename_input}",
                        oninput: move |evt| rename_input.set(evt.value()),
                    }
                    div { style: "display: flex; gap: 6px; justify-content: flex-end;",
                        button {
                            class: "btn btn-sm",
                            onclick: move |_| rename_target.set(None),
                            "Cancel"
                        }
                        button {
                            class: "btn btn-sm btn-primary",
                            onclick: move |_| {
                                let new_name = rename_input.read().trim().to_string();
                                if new_name.is_empty() {
                                    return;
                                }
                                let op = state
                                    .vault
                                    .read()
                                    .as_ref()
                                    .map(|v| v.rename_entry(&target_rel, &new_name));
                                match op {
                                    Some(Ok(renamed)) => {
                                        let was_active =
                                            state.active_note_path.read().as_deref() == Some(target_rel.as_str());
                                        state.refresh_vault_tree();
                                        if was_active {
                                            state.active_note_path.set(Some(renamed));
                                        }
                                        rename_target.set(None);
                                    }
                                    Some(Err(err)) => state.notify(format!("Rename failed: {err}")),
                                    None => {}
                                }
                            },
                            "Rename"
                        }
                    }
                }
            }

            div { class: "vault-tree",
                if visible_tree.is_empty() {
                    div {
                        style: "padding: 20px 12px; font-size: 12.5px; color: var(--text-muted); text-align: center;",
                        "No matching notes or audio files."
                    }
                } else {
                    for entry in visible_tree {
                        VaultTreeNode {
                            key: "{entry.rel_path}",
                            entry,
                            depth: 0,
                            on_request_rename: move |rel: String| {
                                rename_input.set(rel.clone());
                                rename_target.set(Some(rel));
                            },
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn VaultTreeNode(
    entry: VaultEntry,
    depth: usize,
    on_request_rename: EventHandler<String>,
) -> Element {
    let mut state = use_context::<AppState>();
    let is_selected = state.active_note_path.read().as_deref() == Some(entry.rel_path.as_str());
    let is_expanded = state.expanded_folders.read().contains(&entry.rel_path);
    let indent_px = 8 + depth * 14;

    let icon = match entry.kind {
        VaultEntryKind::Folder => {
            if is_expanded {
                "▾ 📂"
            } else {
                "▸ 📁"
            }
        }
        VaultEntryKind::Markdown => "📝",
        VaultEntryKind::Audio => "🎵",
        VaultEntryKind::Other => "📄",
    };

    let rel_for_click = entry.rel_path.clone();
    let rel_for_rename = entry.rel_path.clone();
    let rel_for_delete = entry.rel_path.clone();
    let kind = entry.kind;

    rsx! {
        div {
            div {
                class: if is_selected { "tree-row selected" } else { "tree-row" },
                style: "padding-left: {indent_px}px;",
                onclick: move |_| match kind {
                    VaultEntryKind::Folder => {
                        let mut folders = state.expanded_folders.write();
                        if folders.contains(&rel_for_click) {
                            folders.remove(&rel_for_click);
                        } else {
                            folders.insert(rel_for_click.clone());
                        }
                    }
                    VaultEntryKind::Markdown => {
                        state.open_note(&rel_for_click);
                    }
                    VaultEntryKind::Audio => {
                        state.notify(format!(
                            "Audio file `{rel_for_click}` — interactive playback lands in Phase 2!"
                        ));
                    }
                    VaultEntryKind::Other => {}
                },

                div { class: "tree-row-main",
                    span { "{icon}" }
                    span { class: "tree-label", title: "{entry.rel_path}", "{entry.name}" }
                }

                div { class: "tree-row-actions",
                    button {
                        class: "mini-action",
                        title: "Rename",
                        onclick: move |evt| {
                            evt.stop_propagation();
                            on_request_rename.call(rel_for_rename.clone());
                        },
                        "✎"
                    }
                    button {
                        class: "mini-action",
                        title: "Delete",
                        onclick: move |evt| {
                            evt.stop_propagation();
                            let op = state
                                .vault
                                .read()
                                .as_ref()
                                .map(|v| v.delete_entry(&rel_for_delete));
                            match op {
                                Some(Ok(())) => {
                                    if state.active_note_path.read().as_deref() == Some(rel_for_delete.as_str()) {
                                        state.active_note_path.set(None);
                                        state.editor_content.set(String::new());
                                        state.editor_dirty.set(false);
                                    }
                                    state.refresh_vault_tree();
                                    state.notify(format!("Deleted `{rel_for_delete}`"));
                                }
                                Some(Err(err)) => state.notify(format!("Delete failed: {err}")),
                                None => {}
                            }
                        },
                        "✕"
                    }
                }
            }

            if kind == VaultEntryKind::Folder && is_expanded {
                for child in entry.children {
                    VaultTreeNode {
                        key: "{child.rel_path}",
                        entry: child,
                        depth: depth + 1,
                        on_request_rename,
                    }
                }
            }
        }
    }
}
