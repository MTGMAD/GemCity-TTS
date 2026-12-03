use dioxus::prelude::*;
use gemcity_audio::Mp3TagMetadata;
use gemcity_core::{AppSettings, Vault, VaultEntry, VaultManifest};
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

/// Floating context menu state triggered by right-clicking in the Markdown editor.
#[derive(Debug, Clone, PartialEq)]
pub struct ContextMenuState {
    pub x: f64,
    pub y: f64,
    pub selected_text: String,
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
    pub expanded_folders: Signal<BTreeSet<String>>,

    pub active_note_path: Signal<Option<String>>,
    pub editor_content: Signal<String>,
    pub editor_dirty: Signal<bool>,
    pub selected_text: Signal<String>,

    pub engines: Signal<Vec<EngineDescriptor>>,
    pub install_statuses: Signal<BTreeMap<String, InstallStatus>>,
    pub reference_audio_path: Signal<Option<PathBuf>>,

    pub context_menu: Signal<Option<ContextMenuState>>,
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
            settings: use_signal(|| loaded_settings),
            vault: use_signal(|| vault_opt),
            vault_tree: use_signal(|| initial_tree),
            vault_manifest: use_signal(|| initial_manifest),
            vault_search: use_signal(String::new),
            expanded_folders: use_signal(BTreeSet::new),

            active_note_path: use_signal(|| initial_note_path),
            editor_content: use_signal(|| initial_content),
            editor_dirty: use_signal(|| false),
            selected_text: use_signal(String::new),

            engines: use_signal(|| catalog),
            install_statuses: use_signal(|| statuses),
            reference_audio_path: use_signal(|| None),

            context_menu: use_signal(|| None),
            settings_open: use_signal(|| false),
            settings_tab: use_signal(|| SettingsTab::Engines),
            mp3_dialog: use_signal(|| None),
            toast_message: use_signal(|| None),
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
        let tree_res = self.vault.read().as_ref().map(Vault::list_tree);
        match tree_res {
            Some(Ok(tree)) => self.vault_tree.set(tree),
            Some(Err(err)) => self.notify(format!("Failed to refresh vault: {err}")),
            None => {}
        }
    }

    pub fn open_vault_at(&mut self, path: &std::path::Path) {
        match Vault::open_or_create(path) {
            Ok(v) => {
                let _ = v.ensure_starter_content();
                let tree = v.list_tree().unwrap_or_default();
                let manifest = VaultManifest::load(v.root()).unwrap_or_default();
                let first_note = v.first_markdown_note().ok().flatten();
                let first_content = first_note
                    .as_deref()
                    .and_then(|p| v.read_note(p).ok())
                    .unwrap_or_default();
                let root = v.root().to_path_buf();
                let name = v.name();

                self.vault.set(Some(v));
                self.vault_tree.set(tree);
                self.vault_manifest.set(manifest);
                self.active_note_path.set(first_note);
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
                self.editor_content.set(text);
                self.editor_dirty.set(false);
                self.selected_text.set(String::new());
            }
            Some(Err(err)) => self.notify(format!("Failed to open note: {err}")),
            None => self.notify("No vault is currently open."),
        }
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
                self.notify(format!("Saved {rel_path}"));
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
            .and_then(|p| std::path::Path::new(p).file_stem())
            .map_or_else(
                || "Untitled Story".to_string(),
                |s| s.to_string_lossy().into_owned(),
            );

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
