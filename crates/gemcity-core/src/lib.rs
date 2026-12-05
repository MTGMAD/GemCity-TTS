//! Core domain types, Markdown processing, Vault management, Manifest tracking,
//! and application settings for GemCity-TTS.

pub mod error;
pub mod manifest;
pub mod markdown;
pub mod settings;
pub mod vault;

pub use error::{CoreError, Result};
pub use manifest::{AudioExportRecord, TtsProvenance, VaultManifest};
pub use markdown::{
    AudioEmbed, DocumentStats, LiveBlockKind, LiveMarkdownBlock, MarkdownBlock, RichEditorDocument,
    extract_audio_embeds, extract_frontmatter, format_audio_embed, markdown_to_tts_text,
    prepare_rich_editor_document, render_markdown_html, split_live_markdown_blocks,
    split_markdown_blocks,
};
pub use settings::{AppSettings, CpuProfile, EditorViewMode, ThemeMode};
pub use vault::{Vault, VaultEntry, VaultEntryKind, VaultSortOrder};
