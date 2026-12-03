use dioxus::prelude::*;
use gemcity_audio::Mp3TagMetadata;
use gemcity_core::{AppSettings, Vault, VaultEntry, VaultManifest, VaultSortOrder};
use gemcity_tts::{EngineDescriptor, InstallStatus, builtin_engine_catalog};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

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

/// State for the MP3 Export & `ID3v2` Tag Editor modal.
#[derive(Debug, Clone, PartialEq)]
pub struct Mp3ExportDialogState {
    pub metadata: Mp3TagMetadata,
    pub output_path: String,
    pub insert_inline_player: bool,
    pub new_custom_key: String,
    pub new_custom_value: String,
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
    /// Drag-and-drop state for moving notes/folders inside the Vault tree.
    pub dragged_path: Signal<Option<String>>,

    pub active_note_path: Signal<Option<String>>,
    pub active_note_title_draft: Signal<String>,
    pub editor_content: Signal<String>,
    pub editor_dirty: Signal<bool>,
    pub selected_text: Signal<String>,

    pub engines: Signal<Vec<EngineDescriptor>>,
    pub install_statuses: Signal<BTreeMap<String, InstallStatus>>,
    pub reference_audio_path: Signal<Option<PathBuf>>,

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
                initial_note_path = Some(first);
                initial_content = text;
            }
        }

        let catalog = builtin_engine_catalog();
        let mut statuses = BTreeMap::new();
        for engine in &catalog {
            statuses.insert(engine.id.clone(), InstallStatus::NotInstalled);
        }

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
            dragged_path: Signal::new(None),

            active_note_path: Signal::new(initial_note_path),
            active_note_title_draft: Signal::new(initial_title),
            editor_content: Signal::new(initial_content),
            editor_dirty: Signal::new(false),
            selected_text: Signal::new(String::new()),

            engines: Signal::new(catalog),
            install_statuses: Signal::new(statuses),
            reference_audio_path: Signal::new(None),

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

                self.vault.set(Some(v));
                self.vault_tree.set(tree);
                self.vault_manifest.set(manifest);
                self.expanded_folders.set(BTreeSet::new());
                self.selected_folder.set(None);
                self.inline_rename_path.set(None);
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

    pub fn open_note(&mut self, rel_path: &str) {
        self.save_active_note_if_dirty();
        let content_res = self
            .vault
            .read()
            .as_ref()
            .map(|v| v.read_note(rel_path));
        match content_res {
            Some(Ok(text)) => {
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
                let active = self.active_note_path.read().clone();
                if let Some(active_rel) = active
                    && (active_rel == target.rel_path
                        || active_rel.starts_with(&format!("{}/", target.rel_path)))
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
        let active = self.active_note_path.read().clone();
        if let Some(cur) = active {
            if cur == old_rel {
                self.active_note_path.set(Some(new_rel.to_string()));
                self.active_note_title_draft.set(display_note_title(new_rel));
            } else if let Some(suffix) = cur.strip_prefix(&format!("{old_rel}/")) {
                let updated = format!("{new_rel}/{suffix}");
                self.active_note_path.set(Some(updated));
            }
        }
        let sel = self.selected_folder.read().clone();
        if let Some(cur) = sel {
            if cur == old_rel {
                self.selected_folder.set(Some(new_rel.to_string()));
            } else if let Some(suffix) = cur.strip_prefix(&format!("{old_rel}/")) {
                self.selected_folder.set(Some(format!("{new_rel}/{suffix}")));
            }
        }
        let expanded: Vec<String> = self.expanded_folders.read().iter().cloned().collect();
        let mut next_expanded = BTreeSet::new();
        for folder in expanded {
            if folder == old_rel {
                next_expanded.insert(new_rel.to_string());
            } else if let Some(suffix) = folder.strip_prefix(&format!("{old_rel}/")) {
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
            new_custom_key: String::new(),
            new_custom_value: String::new(),
        }));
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
