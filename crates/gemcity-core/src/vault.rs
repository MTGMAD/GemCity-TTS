use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::error::{CoreError, Result};

/// Sorting mode for the vault file explorer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum VaultSortOrder {
    #[default]
    NameAsc,
    NameDesc,
}

/// Distinguishes folders, Markdown notes, and audio files inside a vault.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VaultEntryKind {
    Folder,
    Markdown,
    Audio,
    Other,
}

/// A node in the hierarchical vault file tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultEntry {
    /// Display name (file or folder name).
    pub name: String,
    /// Relative path inside the vault using forward slashes (e.g. `stories/chapter-1.md`).
    pub rel_path: String,
    pub kind: VaultEntryKind,
    pub children: Vec<Self>,
}

/// Manages a local folder-based story vault (Markdown notes + exported audio files).
#[derive(Debug, Clone)]
pub struct Vault {
    root: PathBuf,
}

impl Vault {
    /// Opens an existing vault directory, or creates it if it does not exist yet.
    pub fn open_or_create(root: impl Into<PathBuf>) -> Result<Self> {
        let root = root.into();
        if !root.exists() {
            fs::create_dir_all(&root).map_err(|source| CoreError::Io {
                path: root.clone(),
                source,
            })?;
        }
        let canonical = fs::canonicalize(&root).map_err(|source| CoreError::Io {
            path: root,
            source,
        })?;
        Ok(Self { root: canonical })
    }

    /// Populates a brand-new empty vault with a helpful welcome story so first-time users
    /// can test editing, right-click actions, and TTS controls immediately.
    pub fn ensure_starter_content(&self) -> Result<()> {
        let entries = self.list_tree()?;
        if !entries.is_empty() {
            return Ok(());
        }
        let welcome = r#"# Welcome to GemCity-TTS

Welcome to your local **Markdown Story & Text-to-Speech Studio** — built in 100% Rust and engineered to run smoothly on **CPU**.

## Quick Tour

1. **Left Sidebar (Vault):** Create folders and `.md` stories, rename or organize chapters, and switch vaults anytime.
2. **Right-Click Anywhere Here:** Highlight any sentence or paragraph and right-click to **Read Selection** or **Export to MP3** with full ID3 metadata tags and embedded transcript text.
3. **Right Sidebar (TTS Studio):** Switch between **Phonon 31M**, **Kokoro-82M**, **Kyutai Pocket TTS**, and **Chatterbox-Nano**, adjust voice speed or cloning references, and manage CPU threads.
4. **Settings -> TTS Engines:** One-click install runtimes, models, and voices with zero manual setup.

---

## Sample Story Excerpt

The rain tapped lightly against the observatory glass as Mara adjusted the brass dial.

"You're sure this signal is coming from inside the valley?" she whispered. [sigh] "Because if it isn't, we hiked three hours in the dark for nothing."

Eli smiled without looking up from the glowing oscilloscope. [chuckle] "Trust me. Listen closely—it's speaking in plain English."
"#;
        self.write_note("Welcome.md", welcome)?;
        let _ = self.create_folder("audio");
        Ok(())
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn name(&self) -> String {
        self.root.file_name().map_or_else(
            || self.root.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        )
    }

    /// Resolves a vault-relative path safely, preventing directory traversal (`..`) escapes.
    pub fn resolve_safe(&self, rel_path: &str) -> Result<PathBuf> {
        let cleaned = rel_path.trim().trim_start_matches(['/', '\\']);
        if cleaned.is_empty() {
            return Err(CoreError::InvalidName("empty path".to_string()));
        }
        let candidate = Path::new(cleaned);
        let mut normalized = PathBuf::new();
        for comp in candidate.components() {
            match comp {
                Component::Normal(part) => normalized.push(part),
                Component::CurDir => {}
                Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                    return Err(CoreError::PathOutsideVault(PathBuf::from(rel_path)));
                }
            }
        }
        if normalized.as_os_str().is_empty() {
            return Err(CoreError::InvalidName(rel_path.to_string()));
        }
        Ok(self.root.join(normalized))
    }

    /// Recursively scans the vault directory into a sorted tree (folders first, then files).
    pub fn list_tree(&self) -> Result<Vec<VaultEntry>> {
        self.list_tree_sorted(VaultSortOrder::NameAsc)
    }

    /// Recursively scans the vault directory with explicit sort ordering.
    pub fn list_tree_sorted(&self, sort: VaultSortOrder) -> Result<Vec<VaultEntry>> {
        Self::scan_dir(&self.root, "", sort)
    }

    /// Collects all folder relative paths in a tree (for Expand All).
    pub fn collect_folder_paths(entries: &[VaultEntry]) -> Vec<String> {
        let mut out = Vec::new();
        for entry in entries {
            if entry.kind == VaultEntryKind::Folder {
                out.push(entry.rel_path.clone());
                out.extend(Self::collect_folder_paths(&entry.children));
            }
        }
        out
    }

    /// Returns a filtered copy of the tree matching a case-insensitive substring query.
    pub fn filter_tree(entries: &[VaultEntry], query: &str) -> Vec<VaultEntry> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return entries.to_vec();
        }
        let mut out = Vec::new();
        for entry in entries {
            if entry.kind == VaultEntryKind::Folder {
                let filtered_children = Self::filter_tree(&entry.children, &q);
                if entry.name.to_lowercase().contains(&q) || !filtered_children.is_empty() {
                    out.push(VaultEntry {
                        name: entry.name.clone(),
                        rel_path: entry.rel_path.clone(),
                        kind: entry.kind,
                        children: filtered_children,
                    });
                }
            } else if entry.name.to_lowercase().contains(&q)
                || entry.rel_path.to_lowercase().contains(&q)
            {
                out.push(entry.clone());
            }
        }
        out
    }

    fn scan_dir(dir: &Path, rel_prefix: &str, sort: VaultSortOrder) -> Result<Vec<VaultEntry>> {
        let read_dir = fs::read_dir(dir).map_err(|source| CoreError::Io {
            path: dir.to_path_buf(),
            source,
        })?;

        let mut entries = Vec::new();
        for item in read_dir {
            let item = item.map_err(|source| CoreError::Io {
                path: dir.to_path_buf(),
                source,
            })?;
            let name = item.file_name().to_string_lossy().into_owned();
            // Skip hidden directories and metadata files (.git, .gemcity, .DS_Store)
            if name.starts_with('.') {
                continue;
            }
            let path = item.path();
            let file_type = item.file_type().map_err(|source| CoreError::Io {
                path: path.clone(),
                source,
            })?;
            let rel_path = if rel_prefix.is_empty() {
                name.clone()
            } else {
                format!("{rel_prefix}/{name}")
            };

            if file_type.is_dir() {
                let children = Self::scan_dir(&path, &rel_path, sort)?;
                entries.push(VaultEntry {
                    name,
                    rel_path,
                    kind: VaultEntryKind::Folder,
                    children,
                });
            } else if file_type.is_file() {
                let kind = classify_file(&path);
                // Show Markdown notes and audio files in the vault explorer
                if matches!(kind, VaultEntryKind::Markdown | VaultEntryKind::Audio) {
                    entries.push(VaultEntry {
                        name,
                        rel_path,
                        kind,
                        children: Vec::new(),
                    });
                }
            }
        }

        entries.sort_by(|a, b| {
            let a_folder = a.kind == VaultEntryKind::Folder;
            let b_folder = b.kind == VaultEntryKind::Folder;
            b_folder.cmp(&a_folder).then_with(|| {
                let cmp = a.name.to_lowercase().cmp(&b.name.to_lowercase());
                match sort {
                    VaultSortOrder::NameAsc => cmp,
                    VaultSortOrder::NameDesc => cmp.reverse(),
                }
            })
        });
        Ok(entries)
    }

    pub fn read_note(&self, rel_path: &str) -> Result<String> {
        let full = self.resolve_safe(rel_path)?;
        if !full.exists() {
            return Err(CoreError::NotFound(full));
        }
        fs::read_to_string(&full).map_err(|source| CoreError::Io { path: full, source })
    }

    /// Atomically writes UTF-8 Markdown content to a vault-relative path.
    pub fn write_note(&self, rel_path: &str, content: &str) -> Result<()> {
        let full = self.resolve_safe(rel_path)?;
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).map_err(|source| CoreError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
        let tmp_name = format!(
            ".{}.gemcity-tmp",
            full.file_name().map_or_else(
                || "note".to_string(),
                |n| n.to_string_lossy().into_owned(),
            )
        );
        let tmp = full.with_file_name(tmp_name);
        fs::write(&tmp, content).map_err(|source| CoreError::Io {
            path: tmp.clone(),
            source,
        })?;
        fs::rename(&tmp, &full).map_err(|source| CoreError::Io { path: full, source })?;
        Ok(())
    }

    /// Creates a new `.md` note if it doesn't already exist. Appends `.md` if missing.
    pub fn create_note(&self, rel_path: &str, initial_content: &str) -> Result<String> {
        let normalized = ensure_markdown_ext(rel_path)?;
        let full = self.resolve_safe(&normalized)?;
        if full.exists() {
            return Err(CoreError::AlreadyExists(full));
        }
        self.write_note(&normalized, initial_content)?;
        Ok(normalized)
    }

    /// Instantly creates `Untitled.md` (or `Untitled 1.md`, `Untitled 2.md`, ...) inside
    /// `parent_folder` (or the vault root if `None`), matching Obsidian / Noteriv UX.
    pub fn create_untitled_note(&self, parent_folder: Option<&str>) -> Result<String> {
        let prefix = parent_folder
            .map(|p| p.trim().trim_matches(['/', '\\']))
            .filter(|p| !p.is_empty());

        for idx in 0usize..10_000 {
            let name = if idx == 0 {
                "Untitled.md".to_string()
            } else {
                format!("Untitled {idx}.md")
            };
            let rel = match prefix {
                Some(dir) => format!("{dir}/{name}"),
                None => name,
            };
            let full = self.resolve_safe(&rel)?;
            if !full.exists() {
                self.write_note(&rel, "")?;
                return Ok(rel);
            }
        }
        Err(CoreError::InvalidName(
            "could not allocate untitled note name".into(),
        ))
    }

    /// Instantly creates `New Folder` (or `New Folder 1`, ...) inside `parent_folder` or root.
    pub fn create_untitled_folder(&self, parent_folder: Option<&str>) -> Result<String> {
        let prefix = parent_folder
            .map(|p| p.trim().trim_matches(['/', '\\']))
            .filter(|p| !p.is_empty());

        for idx in 0usize..10_000 {
            let name = if idx == 0 {
                "New Folder".to_string()
            } else {
                format!("New Folder {idx}")
            };
            let rel = match prefix {
                Some(dir) => format!("{dir}/{name}"),
                None => name,
            };
            let full = self.resolve_safe(&rel)?;
            if !full.exists() {
                fs::create_dir_all(&full).map_err(|source| CoreError::Io { path: full, source })?;
                return Ok(rel);
            }
        }
        Err(CoreError::InvalidName(
            "could not allocate untitled folder name".into(),
        ))
    }

    pub fn create_folder(&self, rel_path: &str) -> Result<String> {
        let cleaned = rel_path.trim().trim_matches(['/', '\\']).to_string();
        let full = self.resolve_safe(&cleaned)?;
        if full.exists() {
            return Err(CoreError::AlreadyExists(full));
        }
        fs::create_dir_all(&full).map_err(|source| CoreError::Io { path: full, source })?;
        Ok(cleaned)
    }

    pub fn rename_entry(&self, from_rel: &str, to_rel: &str) -> Result<String> {
        let from_full = self.resolve_safe(from_rel)?;
        if !from_full.exists() {
            return Err(CoreError::NotFound(from_full));
        }
        let cleaned_to = to_rel.trim().trim_matches(['/', '\\']).to_string();
        if cleaned_to == from_rel.trim().trim_matches(['/', '\\']) {
            return Ok(cleaned_to);
        }
        let to_full = self.resolve_safe(&cleaned_to)?;
        if to_full.exists() {
            return Err(CoreError::AlreadyExists(to_full));
        }
        if let Some(parent) = to_full.parent() {
            fs::create_dir_all(parent).map_err(|source| CoreError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
        fs::rename(&from_full, &to_full).map_err(|source| CoreError::Io {
            path: to_full,
            source,
        })?;
        Ok(cleaned_to)
    }

    /// Renames a file or folder in place (keeping its current parent directory).
    /// For Markdown files, automatically preserves `.md` when omitted by the user.
    pub fn rename_in_place(&self, rel_path: &str, new_name: &str) -> Result<String> {
        let clean_name = new_name.trim().trim_matches(['/', '\\']);
        if clean_name.is_empty() || clean_name.contains(['/', '\\']) {
            return Err(CoreError::InvalidName(new_name.to_string()));
        }
        let from_full = self.resolve_safe(rel_path)?;
        let is_md = from_full.is_file()
            && from_full
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("md"));
        let final_name = if is_md && Path::new(clean_name).extension().is_none() {
            format!("{clean_name}.md")
        } else {
            clean_name.to_string()
        };
        let parent_rel = rel_path.rsplit_once('/').map(|(dir, _)| dir);
        let target_rel = match parent_rel {
            Some(dir) if !dir.is_empty() => format!("{dir}/{final_name}"),
            _ => final_name,
        };
        self.rename_entry(rel_path, &target_rel)
    }

    /// Duplicates a note into the same folder with a ` Copy` suffix.
    pub fn duplicate_note(&self, rel_path: &str) -> Result<String> {
        let content = self.read_note(rel_path)?;
        let path = Path::new(rel_path);
        let stem = path
            .file_stem()
            .map_or_else(|| "Note".to_string(), |s| s.to_string_lossy().into_owned());
        let ext = path
            .extension()
            .map_or_else(|| "md".to_string(), |e| e.to_string_lossy().into_owned());
        let parent = rel_path.rsplit_once('/').map(|(dir, _)| dir);

        for idx in 0usize..1000 {
            let candidate_name = if idx == 0 {
                format!("{stem} Copy.{ext}")
            } else {
                format!("{stem} Copy {idx}.{ext}")
            };
            let candidate_rel = match parent {
                Some(dir) if !dir.is_empty() => format!("{dir}/{candidate_name}"),
                _ => candidate_name,
            };
            let full = self.resolve_safe(&candidate_rel)?;
            if !full.exists() {
                self.write_note(&candidate_rel, &content)?;
                return Ok(candidate_rel);
            }
        }
        Err(CoreError::InvalidName("could not duplicate note".into()))
    }

    /// Moves a file or folder into `dest_folder` (or the vault root when `None`),
    /// preventing moving a folder into itself or one of its descendants.
    pub fn move_entry(&self, from_rel: &str, dest_folder: Option<&str>) -> Result<String> {
        let from_norm = from_rel.trim().trim_matches(['/', '\\']);
        let dest_norm = dest_folder
            .map(|d| d.trim().trim_matches(['/', '\\']))
            .filter(|d| !d.is_empty());

        if let Some(dest) = dest_norm
            && (dest == from_norm || dest.starts_with(&format!("{from_norm}/")))
        {
            return Err(CoreError::InvalidName(
                "cannot move a folder into itself".into(),
            ));
        }

        let file_name = from_norm
            .rsplit('/')
            .next()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| CoreError::InvalidName(from_rel.to_string()))?;

        let target_rel = match dest_norm {
            Some(dir) => format!("{dir}/{file_name}"),
            None => file_name.to_string(),
        };
        if target_rel == from_norm {
            return Ok(target_rel);
        }
        self.rename_entry(from_norm, &target_rel)
    }

    pub fn delete_entry(&self, rel_path: &str) -> Result<()> {
        let full = self.resolve_safe(rel_path)?;
        if !full.exists() {
            return Err(CoreError::NotFound(full));
        }
        if full.is_dir() {
            fs::remove_dir_all(&full).map_err(|source| CoreError::Io { path: full, source })?;
        } else {
            fs::remove_file(&full).map_err(|source| CoreError::Io { path: full, source })?;
        }
        Ok(())
    }

    /// Finds the first Markdown file in the vault tree, useful as an initial open note.
    pub fn first_markdown_note(&self) -> Result<Option<String>> {
        let tree = self.list_tree()?;
        Ok(find_first_md(&tree))
    }
}

fn find_first_md(entries: &[VaultEntry]) -> Option<String> {
    for entry in entries {
        if entry.kind == VaultEntryKind::Markdown {
            return Some(entry.rel_path.clone());
        }
    }
    for entry in entries {
        if entry.kind == VaultEntryKind::Folder
            && let Some(found) = find_first_md(&entry.children)
        {
            return Some(found);
        }
    }
    None
}

fn classify_file(path: &Path) -> VaultEntryKind {
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "md" | "markdown" | "txt" => VaultEntryKind::Markdown,
        "mp3" | "wav" | "ogg" | "flac" | "m4a" | "m4b" => VaultEntryKind::Audio,
        _ => VaultEntryKind::Other,
    }
}

fn ensure_markdown_ext(rel_path: &str) -> Result<String> {
    let trimmed = rel_path.trim().trim_matches(['/', '\\']);
    if trimmed.is_empty() {
        return Err(CoreError::InvalidName("note name cannot be empty".into()));
    }
    if Path::new(trimmed).extension().is_some() {
        Ok(trimmed.to_string())
    } else {
        Ok(format!("{trimmed}.md"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn vault_crud_and_tree_listing() {
        let dir = tempdir().expect("tempdir");
        let vault = Vault::open_or_create(dir.path()).expect("open vault");

        vault.create_folder("chapters").expect("create folder");
        let created = vault
            .create_note("chapters/prolog", "# Prologue\nHello world.")
            .expect("create note");
        assert_eq!(created, "chapters/prolog.md");

        let content = vault.read_note(&created).expect("read note");
        assert!(content.contains("Prologue"));

        let renamed = vault
            .rename_entry(&created, "chapters/prologue.md")
            .expect("rename");
        assert_eq!(renamed, "chapters/prologue.md");

        let tree = vault.list_tree().expect("list tree");
        assert_eq!(tree.len(), 1);
        assert_eq!(tree[0].name, "chapters");
        assert_eq!(tree[0].children.len(), 1);
        assert_eq!(tree[0].children[0].name, "prologue.md");

        let filtered = Vault::filter_tree(&tree, "prolog");
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].children.len(), 1);

        vault.delete_entry(&renamed).expect("delete");
        assert!(vault.read_note(&renamed).is_err());
    }

    #[test]
    fn vault_rejects_path_traversal() {
        let dir = tempdir().expect("tempdir");
        let vault = Vault::open_or_create(dir.path()).expect("open vault");
        assert!(matches!(
            vault.resolve_safe("../escape.md"),
            Err(CoreError::PathOutsideVault(_))
        ));
        assert!(matches!(
            vault.resolve_safe("stories/../../escape.md"),
            Err(CoreError::PathOutsideVault(_))
        ));
    }

    #[test]
    fn starter_content_populates_empty_vault() {
        let dir = tempdir().expect("tempdir");
        let vault = Vault::open_or_create(dir.path()).expect("open vault");
        vault.ensure_starter_content().expect("starter content");
        let first = vault.first_markdown_note().expect("first note");
        assert_eq!(first.as_deref(), Some("Welcome.md"));
    }

    #[test]
    fn obsidian_style_create_rename_duplicate_and_move() {
        let dir = tempdir().expect("tempdir");
        let vault = Vault::open_or_create(dir.path()).expect("open vault");

        let n1 = vault.create_untitled_note(None).expect("n1");
        let n2 = vault.create_untitled_note(None).expect("n2");
        assert_eq!(n1, "Untitled.md");
        assert_eq!(n2, "Untitled 1.md");

        let f1 = vault.create_untitled_folder(None).expect("f1");
        let f2 = vault.create_untitled_folder(None).expect("f2");
        assert_eq!(f1, "New Folder");
        assert_eq!(f2, "New Folder 1");

        let renamed_folder = vault.rename_in_place(&f1, "Chapters").expect("rename folder");
        assert_eq!(renamed_folder, "Chapters");

        let moved = vault
            .move_entry(&n1, Some(&renamed_folder))
            .expect("move note into folder");
        assert_eq!(moved, "Chapters/Untitled.md");

        let renamed_note = vault
            .rename_in_place(&moved, "Opening Scene")
            .expect("rename note keeping .md");
        assert_eq!(renamed_note, "Chapters/Opening Scene.md");

        let dup = vault.duplicate_note(&renamed_note).expect("duplicate note");
        assert_eq!(dup, "Chapters/Opening Scene Copy.md");

        // Guard against moving a folder into itself
        assert!(vault.move_entry(&renamed_folder, Some(&renamed_folder)).is_err());
    }
}
