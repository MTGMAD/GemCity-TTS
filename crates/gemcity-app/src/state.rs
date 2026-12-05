use dioxus::prelude::*;
use gemcity_audio::{
    AudioPlayerHandle, Mp3EncodeOptions, Mp3TagMetadata, PlaybackSnapshot, export_mp3_with_tags,
};
use gemcity_core::{
    AppSettings, AudioExportRecord, Vault, VaultEntry, VaultManifest, VaultSortOrder,
    format_audio_embed,
};
use gemcity_tts::{
    CpuBudget, EngineDescriptor, InstallStatus, SynthesisRequest, TtsManager,
    builtin_engine_catalog,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Active tab inside the Settings modal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsTab {
    #[default]
    Engines,
    CpuPerformance,
    VaultExport,
}

/// Floating context menu triggered by right-clicking in the Markdown editor.
#[derive(Debug, Clone, PartialEq)]
pub struct ContextMenuState {
    pub x: f64,
    pub y: f64,
    pub selected_text: String,
}

/// Target item for the Obsidian-style Vault Explorer right-click menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VaultContextTarget {
    Root,
    Folder(String),
    Note(String),
    Audio(String),
}

/// Floating context menu triggered by right-clicking in the Vault file tree.
#[derive(Debug, Clone, PartialEq)]
pub struct VaultContextMenuState {
    pub x: f64,
    pub y: f64,
    pub target: VaultContextTarget,
}

/// Confirmation modal state before deleting a file or folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteConfirmState {
    pub rel_path: String,
    pub display_name: String,
    pub is_folder: bool,
}

/// Kind of document open in a workspace editor tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabKind {
    Note,
    Audio,
}

/// An open tab in the center workspace (either a Markdown note or an Audio MP3 player).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenTab {
    pub rel_path: String,
    pub kind: TabKind,
}

/// State for the MP3 Export & `ID3v2` Tag Editor modal.
#[derive(Debug, Clone, PartialEq)]
pub struct Mp3ExportDialogState {
    pub metadata: Mp3TagMetadata,
    pub output_path: String,
    pub insert_inline_player: bool,
    pub cover_art_label: Option<String>,
    pub new_custom_key: String,
    pub new_custom_value: String,
}

/// Which sidebar splitter is currently being dragged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResizeSide {
    Left,
    Right,
}

/// Active sidebar drag state using delta math from mousedown for smooth 60fps resizing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SidebarResizeDrag {
    pub side: ResizeSide,
    pub start_x: f64,
    pub start_width: f64,
}

/// Pointer-based drag-and-drop state for moving files/folders in the Vault tree.
/// Works reliably across Linux `WebKitGTK`, Windows `WebView2`, and macOS `WKWebView`.
#[derive(Debug, Clone, PartialEq)]
pub struct VaultDragState {
    pub source_rel: String,
    pub label: String,
    pub start_x: f64,
    pub start_y: f64,
    pub cur_x: f64,
    pub cur_y: f64,
    /// Becomes `true` once the cursor moves past the 5px click threshold.
    pub active: bool,
}

/// Drop target for an active vault drag (`Some(None)` = vault root, `Some(Some(dir))` = folder).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VaultDropTarget {
    Root,
    Folder(String),
}

/// Reactive workspace state shared across all Dioxus components via Context.
#[derive(Clone, Copy)]
pub struct AppState {
    pub settings: Signal<AppSettings>,
    pub vault: Signal<Option<Vault>>,
    pub vault_tree: Signal<Vec<VaultEntry>>,
    pub vault_manifest: Signal<VaultManifest>,
    pub vault_search: Signal<String>,
    pub vault_search_open: Signal<bool>,
    pub vault_sort: Signal<VaultSortOrder>,
    pub expanded_folders: Signal<BTreeSet<String>>,
    /// Currently targeted folder for quick-create actions (or `None` for vault root).
    pub selected_folder: Signal<Option<String>>,
    /// Relative path currently being renamed inline inside the Vault tree.
    pub inline_rename_path: Signal<Option<String>>,
    pub inline_rename_value: Signal<String>,
    /// Pointer-based drag-and-drop state for moving notes/folders inside the Vault tree.
    pub vault_drag: Signal<Option<VaultDragState>>,
    pub vault_drop_target: Signal<Option<VaultDropTarget>>,
    pub suppress_next_click: Signal<bool>,
    /// Active drag state when resizing the left or right sidebar.
    pub resizing_sidebar: Signal<Option<SidebarResizeDrag>>,

    /// Open tabs in the center editor workspace (Notes and Audio files).
    pub open_tabs: Signal<Vec<OpenTab>>,
    pub active_tab_idx: Signal<Option<usize>>,

    pub active_note_path: Signal<Option<String>>,
    pub active_note_title_draft: Signal<String>,
    pub editor_content: Signal<String>,
    pub editor_dirty: Signal<bool>,
    pub selected_text: Signal<String>,

    pub engines: Signal<Vec<EngineDescriptor>>,
    pub install_statuses: Signal<BTreeMap<String, InstallStatus>>,
    pub engine_disk_mb: Signal<BTreeMap<String, u64>>,
    pub tts_manager: Signal<TtsManager>,
    pub synthesizing_message: Signal<Option<String>>,
    pub reference_audio_path: Signal<Option<PathBuf>>,

    /// Thread-safe local `rodio` audio player handle + reactive playback snapshot.
    pub audio_player: Signal<AudioPlayerHandle>,
    pub playback: Signal<PlaybackSnapshot>,
    /// Bumped whenever an MP3 is exported so inline players refresh tags & waveforms.
    pub audio_revision: Signal<u64>,

    pub context_menu: Signal<Option<ContextMenuState>>,
    pub vault_context_menu: Signal<Option<VaultContextMenuState>>,
    pub confirm_delete: Signal<Option<DeleteConfirmState>>,
    pub settings_open: Signal<bool>,
    pub settings_tab: Signal<SettingsTab>,
    pub mp3_dialog: Signal<Option<Mp3ExportDialogState>>,
    pub toast_message: Signal<Option<String>>,
}

impl AppState {
    /// Initializes reactive state by loading saved settings and opening (or creating) the vault.
    pub fn init() -> Self {
        let mut loaded_settings = AppSettings::load_default();
        let vault_path = loaded_settings
            .last_vault_path
            .clone()
            .unwrap_or_else(AppSettings::default_vault_dir);

        let vault_opt = Vault::open_or_create(&vault_path).ok();
        let mut initial_tree = Vec::new();
        let mut initial_manifest = VaultManifest::new();
        let mut initial_note_path = None;
        let mut initial_title = String::new();
        let mut initial_content = String::new();
        let mut initial_tabs = Vec::new();
        let mut initial_tab_idx = None;

        if let Some(ref v) = vault_opt {
            let _ = v.ensure_starter_content();
            loaded_settings.last_vault_path = Some(v.root().to_path_buf());
            let _ = loaded_settings.save_default();
            initial_tree = v.list_tree().unwrap_or_default();
            initial_manifest = VaultManifest::load(v.root()).unwrap_or_default();
            if let Ok(Some(first)) = v.first_markdown_note()
                && let Ok(text) = v.read_note(&first)
            {
                initial_title = display_note_title(&first);
                initial_tabs.push(OpenTab {
                    rel_path: first.clone(),
                    kind: TabKind::Note,
                });
                initial_tab_idx = Some(0);
                initial_note_path = Some(first);
                initial_content = text;
            }
        }

        let catalog = builtin_engine_catalog();
        let manager = TtsManager::new(AppSettings::default_data_dir());
        let statuses = manager.detect_all_statuses();
        let disk_mb = manager.detect_all_disk_usage_mb();

        Self {
            settings: Signal::new(loaded_settings),
            vault: Signal::new(vault_opt),
            vault_tree: Signal::new(initial_tree),
            vault_manifest: Signal::new(initial_manifest),
            vault_search: Signal::new(String::new()),
            vault_search_open: Signal::new(false),
            vault_sort: Signal::new(VaultSortOrder::NameAsc),
            expanded_folders: Signal::new(BTreeSet::new()),
            selected_folder: Signal::new(None),
            inline_rename_path: Signal::new(None),
            inline_rename_value: Signal::new(String::new()),
            vault_drag: Signal::new(None),
            vault_drop_target: Signal::new(None),
            suppress_next_click: Signal::new(false),
            resizing_sidebar: Signal::new(None),

            open_tabs: Signal::new(initial_tabs),
            active_tab_idx: Signal::new(initial_tab_idx),

            active_note_path: Signal::new(initial_note_path),
            active_note_title_draft: Signal::new(initial_title),
            editor_content: Signal::new(initial_content),
            editor_dirty: Signal::new(false),
            selected_text: Signal::new(String::new()),

            engines: Signal::new(catalog),
            install_statuses: Signal::new(statuses),
            engine_disk_mb: Signal::new(disk_mb),
            tts_manager: Signal::new(manager),
            synthesizing_message: Signal::new(None),
            reference_audio_path: Signal::new(None),

            audio_player: Signal::new(AudioPlayerHandle::new()),
            playback: Signal::new(PlaybackSnapshot::default()),
            audio_revision: Signal::new(0),

            context_menu: Signal::new(None),
            vault_context_menu: Signal::new(None),
            confirm_delete: Signal::new(None),
            settings_open: Signal::new(false),
            settings_tab: Signal::new(SettingsTab::Engines),
            mp3_dialog: Signal::new(None),
            toast_message: Signal::new(None),
        }
    }

    pub fn notify(&mut self, msg: impl Into<String>) {
        self.toast_message.set(Some(msg.into()));
    }

    pub fn persist_settings(&self) {
        let current = self.settings.read().clone();
        if let Err(err) = current.save_default() {
            tracing::warn!("failed to persist settings: {err}");
        }
    }

    pub fn refresh_vault_tree(&mut self) {
        let sort = *self.vault_sort.read();
        let tree_res = self
            .vault
            .read()
            .as_ref()
            .map(|v| v.list_tree_sorted(sort));
        match tree_res {
            Some(Ok(tree)) => self.vault_tree.set(tree),
            Some(Err(err)) => self.notify(format!("Failed to refresh vault: {err}")),
            None => {}
        }
    }

    pub fn toggle_sort(&mut self) {
        let next = match *self.vault_sort.read() {
            VaultSortOrder::NameAsc => VaultSortOrder::NameDesc,
            VaultSortOrder::NameDesc => VaultSortOrder::NameAsc,
        };
        self.vault_sort.set(next);
        self.refresh_vault_tree();
    }

    pub fn toggle_expand_all(&mut self) {
        let all_folders = Vault::collect_folder_paths(&self.vault_tree.read());
        let currently_expanded = self.expanded_folders.read().len();
        if currently_expanded < all_folders.len() {
            self.expanded_folders.set(all_folders.into_iter().collect());
        } else {
            self.expanded_folders.set(BTreeSet::new());
        }
    }

    pub fn open_vault_at(&mut self, path: &std::path::Path) {
        match Vault::open_or_create(path) {
            Ok(v) => {
                let _ = v.ensure_starter_content();
                let sort = *self.vault_sort.read();
                let tree = v.list_tree_sorted(sort).unwrap_or_default();
                let manifest = VaultManifest::load(v.root()).unwrap_or_default();
                let first_note = v.first_markdown_note().ok().flatten();
                let first_title = first_note
                    .as_deref()
                    .map(display_note_title)
                    .unwrap_or_default();
                let first_content = first_note
                    .as_deref()
                    .and_then(|p| v.read_note(p).ok())
                    .unwrap_or_default();
                let root = v.root().to_path_buf();
                let name = v.name();

                let mut tabs = Vec::new();
                let tab_idx = if let Some(ref rel) = first_note {
                    tabs.push(OpenTab {
                        rel_path: rel.clone(),
                        kind: TabKind::Note,
                    });
                    Some(0)
                } else {
                    None
                };

                self.vault.set(Some(v));
                self.vault_tree.set(tree);
                self.vault_manifest.set(manifest);
                self.expanded_folders.set(BTreeSet::new());
                self.selected_folder.set(None);
                self.inline_rename_path.set(None);
                self.open_tabs.set(tabs);
                self.active_tab_idx.set(tab_idx);
                self.active_note_path.set(first_note);
                self.active_note_title_draft.set(first_title);
                self.editor_content.set(first_content);
                self.editor_dirty.set(false);
                self.settings.write().last_vault_path = Some(root);
                self.persist_settings();
                self.notify(format!("Opened vault \"{name}\""));
            }
            Err(err) => self.notify(format!("Could not open vault: {err}")),
        }
    }

    pub fn active_tab(&self) -> Option<OpenTab> {
        let idx = (*self.active_tab_idx.read())?;
        self.open_tabs.read().get(idx).cloned()
    }

    /// Opens a Markdown note in an editor tab (reusing its existing tab if already open).
    pub fn open_note(&mut self, rel_path: &str) {
        self.save_active_note_if_dirty();
        let content_res = self
            .vault
            .read()
            .as_ref()
            .map(|v| v.read_note(rel_path));
        match content_res {
            Some(Ok(text)) => {
                let existing_idx = self
                    .open_tabs
                    .read()
                    .iter()
                    .position(|t| t.kind == TabKind::Note && t.rel_path == rel_path);
                let target_idx = if let Some(idx) = existing_idx {
                    idx
                } else {
                    let mut tabs = self.open_tabs.write();
                    tabs.push(OpenTab {
                        rel_path: rel_path.to_string(),
                        kind: TabKind::Note,
                    });
                    tabs.len() - 1
                };
                self.active_tab_idx.set(Some(target_idx));
                self.active_note_path.set(Some(rel_path.to_string()));
                self.active_note_title_draft.set(display_note_title(rel_path));
                self.editor_content.set(text);
                self.editor_dirty.set(false);
                self.selected_text.set(String::new());
                let parent_dir = rel_path
                    .rsplit_once('/')
                    .map(|(dir, _)| dir.to_string());
                self.selected_folder.set(parent_dir);
            }
            Some(Err(err)) => self.notify(format!("Failed to open note: {err}")),
            None => self.notify("No vault is currently open."),
        }
    }

    /// Opens an audio file in its own dedicated Audio Player tab in the center workspace.
    pub fn open_audio_tab(&mut self, rel_path: &str) {
        self.save_active_note_if_dirty();
        let existing_idx = self
            .open_tabs
            .read()
            .iter()
            .position(|t| t.kind == TabKind::Audio && t.rel_path == rel_path);
        let target_idx = if let Some(idx) = existing_idx {
            idx
        } else {
            let mut tabs = self.open_tabs.write();
            tabs.push(OpenTab {
                rel_path: rel_path.to_string(),
                kind: TabKind::Audio,
            });
            tabs.len() - 1
        };
        self.active_tab_idx.set(Some(target_idx));
        self.selected_text.set(String::new());
    }

    /// Switches to the open tab at `idx`.
    pub fn select_tab(&mut self, idx: usize) {
        let Some(tab) = self.open_tabs.read().get(idx).cloned() else {
            return;
        };
        if *self.active_tab_idx.read() == Some(idx) {
            return;
        }
        match tab.kind {
            TabKind::Note => self.open_note(&tab.rel_path),
            TabKind::Audio => self.open_audio_tab(&tab.rel_path),
        }
    }

    /// Closes the tab at `idx`, saving if it is the active modified note, and selects an adjacent tab.
    pub fn close_tab(&mut self, idx: usize) {
        let cur_active = *self.active_tab_idx.read();
        if cur_active == Some(idx) {
            self.save_active_note_if_dirty();
        }
        let len_after = {
            let mut tabs = self.open_tabs.write();
            if idx >= tabs.len() {
                return;
            }
            tabs.remove(idx);
            tabs.len()
        };

        if len_after == 0 {
            self.active_tab_idx.set(None);
            self.active_note_path.set(None);
            self.active_note_title_draft.set(String::new());
            self.editor_content.set(String::new());
            self.editor_dirty.set(false);
            return;
        }

        let next_idx = match cur_active {
            Some(active) if active == idx => idx.min(len_after - 1),
            Some(active) if active > idx => active - 1,
            Some(active) => active.min(len_after - 1),
            None => 0,
        };
        self.active_tab_idx.set(None);
        self.select_tab(next_idx);
    }

    /// Instantly creates `Untitled.md` in `target_folder` (or selected folder / root),
    /// opens it in the editor, and focuses the inline note title so the user can name it naturally.
    pub fn create_note_in(&mut self, target_folder: Option<&str>) {
        let folder_owned = target_folder.map(str::to_string);
        let op = self
            .vault
            .read()
            .as_ref()
            .map(|v| v.create_untitled_note(folder_owned.as_deref()));
        match op {
            Some(Ok(created_rel)) => {
                if let Some(ref dir) = folder_owned {
                    self.expand_ancestors(dir);
                    self.expanded_folders.write().insert(dir.clone());
                }
                self.refresh_vault_tree();
                self.open_note(&created_rel);
                focus_element_select_all("note-title-input");
            }
            Some(Err(err)) => self.notify(format!("Could not create note: {err}")),
            None => self.notify("No vault is currently open."),
        }
    }

    /// Instantly creates `New Folder` in `target_folder` (or root), expands its parent,
    /// and puts it immediately into inline tree rename mode (just like Obsidian / VS Code).
    pub fn create_folder_in(&mut self, target_folder: Option<&str>) {
        let folder_owned = target_folder.map(str::to_string);
        let op = self
            .vault
            .read()
            .as_ref()
            .map(|v| v.create_untitled_folder(folder_owned.as_deref()));
        match op {
            Some(Ok(created_rel)) => {
                if let Some(ref dir) = folder_owned {
                    self.expand_ancestors(dir);
                    self.expanded_folders.write().insert(dir.clone());
                }
                self.refresh_vault_tree();
                self.selected_folder.set(Some(created_rel.clone()));
                self.begin_inline_rename(&created_rel);
            }
            Some(Err(err)) => self.notify(format!("Could not create folder: {err}")),
            None => self.notify("No vault is currently open."),
        }
    }

    pub fn begin_inline_rename(&mut self, rel_path: &str) {
        let editable_name = display_rename_value(rel_path);
        self.inline_rename_value.set(editable_name);
        self.inline_rename_path.set(Some(rel_path.to_string()));
        focus_element_select_all("tree-inline-rename-input");
    }

    pub fn cancel_inline_rename(&mut self) {
        self.inline_rename_path.set(None);
        self.inline_rename_value.set(String::new());
    }

    pub fn commit_inline_rename(&mut self) {
        let Some(old_rel) = self.inline_rename_path.read().clone() else {
            return;
        };
        let new_name = self.inline_rename_value.read().trim().to_string();
        self.inline_rename_path.set(None);
        self.inline_rename_value.set(String::new());

        if new_name.is_empty() || new_name == display_rename_value(&old_rel) {
            return;
        }
        let op = self
            .vault
            .read()
            .as_ref()
            .map(|v| v.rename_in_place(&old_rel, &new_name));
        match op {
            Some(Ok(renamed_rel)) => {
                self.update_paths_after_move(&old_rel, &renamed_rel);
                self.refresh_vault_tree();
            }
            Some(Err(err)) => self.notify(format!("Rename failed: {err}")),
            None => {}
        }
    }

    /// Renames the active Markdown note on disk when the user edits the Obsidian-style
    /// inline title header above the editor.
    pub fn commit_active_note_title(&mut self) {
        let Some(old_rel) = self.active_note_path.read().clone() else {
            return;
        };
        let draft = self.active_note_title_draft.read().trim().to_string();
        if draft.is_empty() {
            self.active_note_title_draft.set(display_note_title(&old_rel));
            return;
        }
        if draft == display_note_title(&old_rel) {
            return;
        }
        self.save_active_note_if_dirty();
        let op = self
            .vault
            .read()
            .as_ref()
            .map(|v| v.rename_in_place(&old_rel, &draft));
        match op {
            Some(Ok(renamed_rel)) => {
                self.update_paths_after_move(&old_rel, &renamed_rel);
                self.refresh_vault_tree();
            }
            Some(Err(err)) => {
                self.active_note_title_draft.set(display_note_title(&old_rel));
                self.notify(format!("Could not rename note: {err}"));
            }
            None => {}
        }
    }

    pub fn duplicate_note(&mut self, rel_path: &str) {
        self.save_active_note_if_dirty();
        let op = self
            .vault
            .read()
            .as_ref()
            .map(|v| v.duplicate_note(rel_path));
        match op {
            Some(Ok(dup_rel)) => {
                self.refresh_vault_tree();
                self.open_note(&dup_rel);
            }
            Some(Err(err)) => self.notify(format!("Duplicate failed: {err}")),
            None => {}
        }
    }

    pub fn move_entry(&mut self, from_rel: &str, dest_folder: Option<&str>) {
        self.save_active_note_if_dirty();
        let op = self
            .vault
            .read()
            .as_ref()
            .map(|v| v.move_entry(from_rel, dest_folder));
        match op {
            Some(Ok(new_rel)) => {
                if let Some(dir) = dest_folder {
                    self.expanded_folders.write().insert(dir.to_string());
                }
                self.update_paths_after_move(from_rel, &new_rel);
                self.refresh_vault_tree();
            }
            Some(Err(err)) => self.notify(format!("Move failed: {err}")),
            None => {}
        }
    }

    pub fn request_delete(&mut self, rel_path: &str, is_folder: bool) {
        let display_name = display_rename_value(rel_path);
        self.confirm_delete.set(Some(DeleteConfirmState {
            rel_path: rel_path.to_string(),
            display_name,
            is_folder,
        }));
    }

    pub fn confirm_delete_now(&mut self) {
        let Some(target) = self.confirm_delete.read().clone() else {
            return;
        };
        self.confirm_delete.set(None);
        let op = self
            .vault
            .read()
            .as_ref()
            .map(|v| v.delete_entry(&target.rel_path));
        match op {
            Some(Ok(())) => {
                let prefix = format!("{}/", target.rel_path);
                let matching_indices: Vec<usize> = self
                    .open_tabs
                    .read()
                    .iter()
                    .enumerate()
                    .filter(|(_, t)| t.rel_path == target.rel_path || t.rel_path.starts_with(&prefix))
                    .map(|(i, _)| i)
                    .collect();
                for idx in matching_indices.into_iter().rev() {
                    self.close_tab(idx);
                }

                let active = self.active_note_path.read().clone();
                if let Some(active_rel) = active
                    && (active_rel == target.rel_path || active_rel.starts_with(&prefix))
                {
                    self.active_note_path.set(None);
                    self.active_note_title_draft.set(String::new());
                    self.editor_content.set(String::new());
                    self.editor_dirty.set(false);
                }
                if self.selected_folder.read().as_deref() == Some(target.rel_path.as_str()) {
                    self.selected_folder.set(None);
                }
                self.refresh_vault_tree();
                self.notify(format!("Deleted \"{}\"", target.display_name));
            }
            Some(Err(err)) => self.notify(format!("Delete failed: {err}")),
            None => {}
        }
    }

    fn expand_ancestors(&mut self, dir: &str) {
        let mut acc = String::new();
        for part in dir.split('/') {
            if part.is_empty() {
                continue;
            }
            if !acc.is_empty() {
                acc.push('/');
            }
            acc.push_str(part);
            self.expanded_folders.write().insert(acc.clone());
        }
    }

    fn update_paths_after_move(&mut self, old_rel: &str, new_rel: &str) {
        let prefix = format!("{old_rel}/");
        for tab in self.open_tabs.write().iter_mut() {
            if tab.rel_path == old_rel {
                tab.rel_path = new_rel.to_string();
            } else if let Some(suffix) = tab.rel_path.strip_prefix(&prefix) {
                tab.rel_path = format!("{new_rel}/{suffix}");
            }
        }
        let active = self.active_note_path.read().clone();
        if let Some(cur) = active {
            if cur == old_rel {
                self.active_note_path.set(Some(new_rel.to_string()));
                self.active_note_title_draft.set(display_note_title(new_rel));
            } else if let Some(suffix) = cur.strip_prefix(&prefix) {
                let updated = format!("{new_rel}/{suffix}");
                self.active_note_path.set(Some(updated));
            }
        }
        let sel = self.selected_folder.read().clone();
        if let Some(cur) = sel {
            if cur == old_rel {
                self.selected_folder.set(Some(new_rel.to_string()));
            } else if let Some(suffix) = cur.strip_prefix(&prefix) {
                self.selected_folder.set(Some(format!("{new_rel}/{suffix}")));
            }
        }
        let expanded: Vec<String> = self.expanded_folders.read().iter().cloned().collect();
        let mut next_expanded = BTreeSet::new();
        for folder in expanded {
            if folder == old_rel {
                next_expanded.insert(new_rel.to_string());
            } else if let Some(suffix) = folder.strip_prefix(&prefix) {
                next_expanded.insert(format!("{new_rel}/{suffix}"));
            } else {
                next_expanded.insert(folder);
            }
        }
        self.expanded_folders.set(next_expanded);
    }

    pub fn save_active_note_if_dirty(&mut self) {
        if !*self.editor_dirty.read() {
            return;
        }
        let Some(rel_path) = self.active_note_path.read().clone() else {
            return;
        };
        let content = self.editor_content.read().clone();
        let res = self
            .vault
            .read()
            .as_ref()
            .map(|v| v.write_note(&rel_path, &content));
        if let Some(Ok(())) = res {
            self.editor_dirty.set(false);
        } else if let Some(Err(err)) = res {
            self.notify(format!("Failed to save {rel_path}: {err}"));
        }
    }

    pub fn save_active_note_now(&mut self) {
        let Some(rel_path) = self.active_note_path.read().clone() else {
            self.notify("Create or select a note before saving.");
            return;
        };
        let content = self.editor_content.read().clone();
        let res = self
            .vault
            .read()
            .as_ref()
            .map(|v| v.write_note(&rel_path, &content));
        match res {
            Some(Ok(())) => {
                self.editor_dirty.set(false);
                self.notify(format!("Saved {}", display_note_title(&rel_path)));
            }
            Some(Err(err)) => self.notify(format!("Failed to save {rel_path}: {err}")),
            None => self.notify("No vault open."),
        }
    }

    /// Opens the MP3 Export & `ID3v2` Metadata Editor modal pre-populated with
    /// the target spoken text, note/vault defaults, and current TTS engine/model/voice provenance.
    pub fn open_mp3_export_dialog(&mut self, raw_markdown: &str) {
        let spoken_text = gemcity_core::markdown_to_tts_text(raw_markdown);
        if spoken_text.trim().is_empty() {
            self.notify("Nothing to export — type or highlight some text first.");
            return;
        }

        let settings = self.settings.read().clone();
        let engines = self.engines.read().clone();
        let engine = engines
            .iter()
            .find(|e| e.id == settings.active_engine_id)
            .or_else(|| engines.first());

        let note_stem = self
            .active_note_path
            .read()
            .as_deref()
            .map_or_else(|| "Untitled Story".to_string(), display_note_title);

        let vault_name = self
            .vault
            .read()
            .as_ref()
            .map_or_else(|| "GemCity Stories".to_string(), Vault::name);

        let default_output_path = self.vault.read().as_ref().map_or_else(
            || format!("{}.mp3", slugify(&note_stem)),
            |v| {
                let slug = slugify(&note_stem);
                v.root()
                    .join(&settings.default_audio_subfolder)
                    .join(format!("{slug}.mp3"))
                    .display()
                    .to_string()
            },
        );

        let provenance = engine.map(|e| {
            let voice_name = e
                .default_voices
                .iter()
                .find(|v| v.id == settings.active_voice_id)
                .map_or_else(
                    || settings.active_voice_id.clone(),
                    |v| v.display_name.clone(),
                );
            gemcity_core::TtsProvenance {
                engine_id: e.id.clone(),
                engine_name: e.name.clone(),
                model_id: settings.active_model_id.clone(),
                voice_id: settings.active_voice_id.clone(),
                voice_name,
                speed: settings.default_speed,
                reference_audio: self
                    .reference_audio_path
                    .read()
                    .as_ref()
                    .map(|p| p.display().to_string()),
                generated_at: chrono::Utc::now(),
            }
        });

        let metadata = Mp3TagMetadata {
            title: note_stem,
            album: vault_name,
            full_text: spoken_text,
            provenance,
            ..Mp3TagMetadata::default()
        };

        self.mp3_dialog.set(Some(Mp3ExportDialogState {
            metadata,
            output_path: default_output_path,
            insert_inline_player: settings.auto_insert_inline_player,
            cover_art_label: None,
            new_custom_key: String::new(),
            new_custom_value: String::new(),
        }));
    }

    /// Resolves a vault-relative, note-relative, Obsidian shortest-path (`![[011.mp3]]`),
    /// or absolute audio embed path to an absolute filesystem path.
    pub fn resolve_audio_path(&self, raw_path: &str) -> Option<PathBuf> {
        let p = Path::new(raw_path);
        if p.is_absolute() {
            return Some(p.to_path_buf());
        }
        let vault_guard = self.vault.read();
        let vault = vault_guard.as_ref()?;

        // 1. Direct vault-relative match (e.g. `audio/011.mp3` or `011.mp3`)
        if let Ok(resolved) = vault.resolve_safe(raw_path)
            && resolved.is_file()
        {
            return Some(resolved);
        }

        // 2. Relative to the active note's parent folder
        if let Some(active_rel) = self.active_note_path.read().as_deref()
            && let Some((parent_dir, _)) = active_rel.rsplit_once('/')
        {
            let rel_candidate = format!("{parent_dir}/{raw_path}");
            if let Ok(resolved) = vault.resolve_safe(&rel_candidate)
                && resolved.is_file()
            {
                return Some(resolved);
            }
        }

        // 3. Obsidian shortest-path match anywhere in the vault tree (e.g. `![[011.mp3]]`)
        let target_norm = raw_path.replace('\\', "/").to_lowercase();
        let tree = self.vault_tree.read();
        if let Some(rel) = find_audio_rel_in_tree(&tree, &target_norm)
            && let Ok(resolved) = vault.resolve_safe(&rel)
        {
            return Some(resolved);
        }

        vault.resolve_safe(raw_path).ok()
    }

    /// Starts a one-click CPU-first installation for `engine_id` with live streaming progress.
    pub fn install_engine_async(&mut self, engine_id: String) {
        let already_installing = matches!(
            self.install_statuses.read().get(&engine_id),
            Some(InstallStatus::Installing { .. })
        );
        if already_installing {
            return;
        }

        let manager = self.tts_manager.read().clone();
        let hf_token = self.settings.read().huggingface_token.clone();
        let engine_label = self
            .engines
            .read()
            .iter()
            .find(|e| e.id == engine_id)
            .map_or_else(|| engine_id.clone(), |e| e.name.clone());

        self.install_statuses.write().insert(
            engine_id.clone(),
            InstallStatus::Installing {
                stage: "Preparing download...".to_string(),
                progress_pct: 1,
            },
        );

        let mut state = *self;
        spawn(async move {
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<(String, u8)>();
            let engine_id_bg = engine_id.clone();
            let manager_bg = manager.clone();

            let task = tokio::spawn(async move {
                manager_bg
                    .install_engine(&engine_id_bg, hf_token.as_deref(), move |stage, pct| {
                        let _ = tx.send((stage, pct));
                    })
                    .await
            });

            while let Some((stage, pct)) = rx.recv().await {
                state.install_statuses.write().insert(
                    engine_id.clone(),
                    InstallStatus::Installing {
                        stage,
                        progress_pct: pct,
                    },
                );
            }

            match task.await {
                Ok(Ok(())) => {
                    state.install_statuses.set(manager.detect_all_statuses());
                    state.engine_disk_mb.set(manager.detect_all_disk_usage_mb());
                    state.notify(format!("{engine_label} installed and ready on CPU."));
                }
                Ok(Err(err)) => {
                    let msg = err.to_string();
                    state
                        .install_statuses
                        .write()
                        .insert(engine_id.clone(), InstallStatus::Error(msg.clone()));
                    state.notify(format!("Install failed for {engine_label}: {msg}"));
                }
                Err(join_err) => {
                    let msg = format!("installer worker error: {join_err}");
                    state
                        .install_statuses
                        .write()
                        .insert(engine_id.clone(), InstallStatus::Error(msg.clone()));
                    state.notify(msg);
                }
            }
        });
    }

    /// Unloads cached weights and removes downloaded model files for `engine_id`.
    pub fn uninstall_engine_async(&mut self, engine_id: String) {
        let manager = self.tts_manager.read().clone();
        let engine_label = self
            .engines
            .read()
            .iter()
            .find(|e| e.id == engine_id)
            .map_or_else(|| engine_id.clone(), |e| e.name.clone());
        let mut state = *self;
        spawn(async move {
            match manager.uninstall_engine(&engine_id).await {
                Ok(()) => {
                    state.install_statuses.set(manager.detect_all_statuses());
                    state.engine_disk_mb.set(manager.detect_all_disk_usage_mb());
                    state.notify(format!("Uninstalled {engine_label}."));
                }
                Err(err) => state.notify(format!("Uninstall failed: {err}")),
            }
        });
    }

    fn build_synthesis_request(&self, spoken_text: String) -> (String, String, SynthesisRequest) {
        let settings = self.settings.read().clone();
        let engine_name = self
            .engines
            .read()
            .iter()
            .find(|e| e.id == settings.active_engine_id)
            .map_or_else(|| settings.active_engine_id.clone(), |e| e.name.clone());

        let req = SynthesisRequest {
            text: spoken_text,
            model_id: settings.active_model_id,
            voice_id: settings.active_voice_id,
            speed: settings.default_speed,
            exaggeration: Some(settings.default_exaggeration),
            reference_audio_path: self.reference_audio_path.read().clone(),
            language: Some("en".to_string()),
            cpu_budget: CpuBudget::from_profile(
                settings.cpu_profile,
                settings.cpu_thread_override,
            ),
        };
        (settings.active_engine_id, engine_name, req)
    }

    /// Synthesizes Markdown text on CPU using the active installed TTS engine and plays it
    /// immediately through `rodio` without blocking the UI.
    pub fn read_aloud(&mut self, raw_markdown: &str) {
        let spoken = gemcity_core::markdown_to_tts_text(raw_markdown);
        if spoken.trim().is_empty() {
            self.notify("Nothing to read — write or highlight some text first.");
            return;
        }
        if self.synthesizing_message.read().is_some() {
            self.notify("TTS synthesis is already running on CPU — please wait.");
            return;
        }

        let (engine_id, engine_name, req) = self.build_synthesis_request(spoken);
        let manager = self.tts_manager.read().clone();
        if !manager.is_installed(&engine_id) {
            self.settings_tab.set(SettingsTab::Engines);
            self.settings_open.set(true);
            self.notify(format!(
                "{engine_name} is not installed yet — click Install in Settings for one-click CPU setup."
            ));
            return;
        }

        let label = self
            .active_note_path
            .read()
            .as_deref()
            .map_or_else(|| "Read Aloud".to_string(), display_note_title);
        let threads = req.cpu_budget.worker_threads;
        self.synthesizing_message.set(Some(format!(
            "Synthesizing speech on CPU ({engine_name} · {threads}t)..."
        )));

        let player = self.audio_player.read().clone();
        let hf_token = self.settings.read().huggingface_token.clone();
        let idle_mins = self.settings.read().sidecar_idle_unload_mins;
        let mut state = *self;
        spawn(async move {
            let res = manager
                .synthesize(&engine_id, req, hf_token, idle_mins)
                .await;
            state.synthesizing_message.set(None);
            match res {
                Ok(pcm) => {
                    let secs = pcm.duration_secs();
                    match player.play_pcm(pcm, format!("{label} · {engine_name}")) {
                        Ok(()) => {
                            state.playback.set(player.snapshot());
                            state.notify(format!(
                                "Playing {engine_name} ({secs:.1}s generated on CPU)."
                            ));
                        }
                        Err(err) => state.notify(format!("Audio playback failed: {err}")),
                    }
                }
                Err(err) => state.notify(format!("TTS synthesis failed: {err}")),
            }
        });
    }

    /// Plays a local audio file or toggles pause/resume if that exact file is already active.
    pub fn play_or_toggle_audio_file(
        &mut self,
        full_path: PathBuf,
        label: String,
        known_duration: Option<f32>,
    ) {
        let handle = self.audio_player.read().clone();
        let snap = handle.snapshot();
        if snap.active_path.as_ref() == Some(&full_path) && (snap.is_playing || snap.is_paused) {
            handle.toggle_pause();
            self.playback.set(handle.snapshot());
            return;
        }
        let speed = self.settings.read().default_speed;
        match handle.play_file(full_path, label, speed, known_duration) {
            Ok(()) => self.playback.set(handle.snapshot()),
            Err(err) => self.notify(format!("Could not play audio: {err}")),
        }
    }

    pub fn stop_playback(&mut self) {
        let handle = self.audio_player.read().clone();
        handle.stop();
        self.playback.set(handle.snapshot());
    }

    pub fn seek_playback(&mut self, secs: f32) {
        let handle = self.audio_player.read().clone();
        handle.seek(secs);
        self.playback.set(handle.snapshot());
    }

    pub fn cycle_playback_speed(&mut self) {
        let handle = self.audio_player.read().clone();
        let cur = handle.snapshot().speed;
        let next = if cur < 0.9 {
            1.0
        } else if cur < 1.2 {
            1.25
        } else if cur < 1.45 {
            1.5
        } else if cur < 1.9 {
            2.0
        } else {
            0.75
        };
        handle.set_speed(next);
        self.playback.set(handle.snapshot());
    }

    /// Synthesizes audio on CPU with the active installed TTS engine, encodes to MP3 via LAME,
    /// writes all `ID3v2.3` tags (including full `USLT` transcript, `TXXX` Engine/Model/Voice
    /// provenance, custom tags, and `APIC` cover art), updates `.gemcity/manifest.json`, and
    /// optionally inserts an inline player embed into the active note.
    pub fn export_mp3_now(&mut self) {
        let Some(dialog) = self.mp3_dialog.read().clone() else {
            return;
        };
        let out_trimmed = dialog.output_path.trim();
        if out_trimmed.is_empty() {
            self.notify("Please choose an output file path.");
            return;
        }
        if self.synthesizing_message.read().is_some() {
            self.notify("Another TTS job is already running on CPU — please wait.");
            return;
        }

        let (engine_id, engine_name, req) =
            self.build_synthesis_request(dialog.metadata.full_text.clone());
        let manager = self.tts_manager.read().clone();
        if !manager.is_installed(&engine_id) {
            self.mp3_dialog.set(None);
            self.settings_tab.set(SettingsTab::Engines);
            self.settings_open.set(true);
            self.notify(format!(
                "{engine_name} is not installed yet — click Install in Settings first."
            ));
            return;
        }

        let output_path = PathBuf::from(out_trimmed);
        let bitrate_kbps = self.settings.read().default_mp3_bitrate_kbps;
        let source_note_rel = self.active_note_path.read().clone();
        let vault_root_opt = self.vault.read().as_ref().map(|v| v.root().to_path_buf());
        let threads = req.cpu_budget.worker_threads;

        self.mp3_dialog.set(None);
        self.synthesizing_message.set(Some(format!(
            "Exporting MP3 on CPU ({engine_name} · {threads}t)..."
        )));
        self.notify(format!(
            "Synthesizing MP3 on CPU with {engine_name} ({threads} threads)..."
        ));

        let hf_token = self.settings.read().huggingface_token.clone();
        let idle_mins = self.settings.read().sidecar_idle_unload_mins;
        let mut state = *self;
        spawn(async move {
            let pcm = match manager
                .synthesize(&engine_id, req, hf_token, idle_mins)
                .await
            {
                Ok(p) => p,
                Err(err) => {
                    state.synthesizing_message.set(None);
                    state.notify(format!("TTS synthesis failed: {err}"));
                    return;
                }
            };

            let opts = Mp3EncodeOptions {
                bitrate_kbps,
                normalize_peak: true,
            };
            let output_path_bg = output_path.clone();
            let metadata_bg = dialog.metadata.clone();
            let encode_res = tokio::task::spawn_blocking(move || {
                export_mp3_with_tags(&pcm, &output_path_bg, &metadata_bg, opts)
            })
            .await;

            state.synthesizing_message.set(None);

            let exported = match encode_res {
                Ok(Ok(info)) => info,
                Ok(Err(err)) => {
                    state.notify(format!("MP3 encoding failed: {err}"));
                    return;
                }
                Err(join_err) => {
                    state.notify(format!("MP3 encoder worker error: {join_err}"));
                    return;
                }
            };

            let rel_or_abs = vault_root_opt
                .as_ref()
                .and_then(|root| output_path.strip_prefix(root).ok())
                .map_or_else(
                    || output_path.display().to_string(),
                    |rel| rel.to_string_lossy().replace('\\', "/"),
                );

            if let (Some(root), Some(prov)) = (vault_root_opt, dialog.metadata.provenance.clone()) {
                let mut manifest = state.vault_manifest.read().clone();
                manifest.record_export(AudioExportRecord {
                    audio_rel_path: rel_or_abs.clone(),
                    source_note_rel_path: source_note_rel.clone(),
                    title: dialog.metadata.title.clone(),
                    full_text: dialog.metadata.full_text.clone(),
                    duration_secs: Some(exported.duration_secs),
                    provenance: prov,
                });
                let _ = manifest.save(&root);
                state.vault_manifest.set(manifest);
            }

            if dialog.insert_inline_player
                && state.active_note_path.read().as_deref() == source_note_rel.as_deref()
                && source_note_rel.is_some()
            {
                let label = if dialog.metadata.title.trim().is_empty() {
                    "Exported Audio".to_string()
                } else {
                    dialog.metadata.title.trim().to_string()
                };
                let embed = format_audio_embed(&label, &rel_or_abs);
                {
                    let mut content = state.editor_content.write();
                    if !content.is_empty() && !content.ends_with('\n') {
                        content.push('\n');
                    }
                    if !content.is_empty() && !content.ends_with("\n\n") {
                        content.push('\n');
                    }
                    content.push_str(&embed);
                    content.push('\n');
                }
                state.editor_dirty.set(true);
                state.save_active_note_if_dirty();
            }

            let next_rev = *state.audio_revision.read() + 1;
            state.audio_revision.set(next_rev);
            state.refresh_vault_tree();

            let kb = exported.file_size_bytes.div_ceil(1024);
            state.notify(format!(
                "Exported MP3 ({kb} KB, {:.1}s) with {engine_name} + full ID3v2 tags to `{rel_or_abs}`.",
                exported.duration_secs
            ));
        });
    }
}

/// Returns the clean note title without `.md` extension (Obsidian style).
pub fn display_note_title(rel_path: &str) -> String {
    let path = std::path::Path::new(rel_path);
    if path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("md"))
    {
        path.file_stem().map_or_else(
            || rel_path.to_string(),
            |s| s.to_string_lossy().into_owned(),
        )
    } else {
        path.file_name().map_or_else(
            || rel_path.to_string(),
            |s| s.to_string_lossy().into_owned(),
        )
    }
}

fn display_rename_value(rel_path: &str) -> String {
    display_note_title(rel_path)
}

fn focus_element_select_all(element_id: &'static str) {
    spawn(async move {
        let js = format!(
            "requestAnimationFrame(() => {{ const el = document.getElementById('{element_id}'); if (el) {{ el.focus(); if (el.select) el.select(); }} }});"
        );
        let _ = document::eval(&js).await;
    });
}

fn find_audio_rel_in_tree(entries: &[VaultEntry], target_lower: &str) -> Option<String> {
    let suffix = format!("/{target_lower}");
    for entry in entries {
        if entry.kind == gemcity_core::VaultEntryKind::Audio {
            let rel_lower = entry.rel_path.to_lowercase();
            if rel_lower == target_lower
                || rel_lower.ends_with(&suffix)
                || entry.name.to_lowercase() == target_lower
            {
                return Some(entry.rel_path.clone());
            }
        }
        if !entry.children.is_empty()
            && let Some(found) = find_audio_rel_in_tree(&entry.children, target_lower)
        {
            return Some(found);
        }
    }
    None
}

fn slugify(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut last_dash = false;
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    let trimmed = out.trim_end_matches('-');
    if trimmed.is_empty() {
        "story".to_string()
    } else {
        trimmed.to_string()
    }
}
