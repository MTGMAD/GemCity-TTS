use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd, html};
use serde::{Deserialize, Serialize};

/// Basic writing and speech-duration statistics for a Markdown document or selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DocumentStats {
    pub words: usize,
    pub chars: usize,
    pub lines: usize,
    /// Estimated spoken duration in seconds at ~150 words per minute.
    pub estimated_speech_secs: u64,
}

impl DocumentStats {
    pub fn from_text(text: &str) -> Self {
        let words = text.split_whitespace().count();
        let chars = text.chars().count();
        let lines = if text.is_empty() {
            0
        } else {
            text.lines().count()
        };
        let estimated_speech_secs = ((words as f64 / 150.0) * 60.0).round() as u64;
        Self {
            words,
            chars,
            lines,
            estimated_speech_secs,
        }
    }

    pub fn formatted_duration(self) -> String {
        let mins = self.estimated_speech_secs / 60;
        let secs = self.estimated_speech_secs % 60;
        if mins == 0 {
            format!("{secs}s")
        } else {
            format!("{mins}m {secs:02}s")
        }
    }
}

/// An inline audio embed discovered in a Markdown document (e.g. `![tts-audio](audio/ch1.mp3)`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioEmbed {
    pub label: String,
    pub path: String,
}

/// A parsed segment of Markdown preview content: either standard rendered HTML
/// or an interactive inline audio player embed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MarkdownBlock {
    Html(String),
    AudioPlayer(AudioEmbed),
}

/// Renders Markdown into clean HTML using `CommonMark` + GFM extensions.
pub fn render_markdown_html(markdown: &str) -> String {
    let options = Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TABLES
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_SMART_PUNCTUATION;
    let parser = Parser::new_ext(markdown, options);
    let mut html_out = String::with_capacity(markdown.len() * 2);
    html::push_html(&mut html_out, parser);
    html_out
}

/// Splits a Markdown document into alternating HTML chunks and inline audio player blocks
/// so the Dioxus preview pane can mount real interactive Rust audio player components
/// directly at the exact position of `![label](path/to/file.mp3)` embeds.
pub fn split_markdown_blocks(markdown: &str) -> Vec<MarkdownBlock> {
    let mut blocks = Vec::new();
    let mut current_md = String::new();

    for line in markdown.lines() {
        if let Some(embed) = parse_standalone_audio_embed(line) {
            if !current_md.trim().is_empty() {
                blocks.push(MarkdownBlock::Html(render_markdown_html(&current_md)));
                current_md.clear();
            }
            blocks.push(MarkdownBlock::AudioPlayer(embed));
        } else {
            current_md.push_str(line);
            current_md.push('\n');
        }
    }

    if !current_md.trim().is_empty() {
        blocks.push(MarkdownBlock::Html(render_markdown_html(&current_md)));
    }
    blocks
}

/// Finds all audio file embeds referenced in a Markdown document.
pub fn extract_audio_embeds(markdown: &str) -> Vec<AudioEmbed> {
    markdown
        .lines()
        .filter_map(parse_standalone_audio_embed)
        .collect()
}

/// Parses a standalone Markdown audio embed line such as:
/// `![Chapter 1](audio/chapter-1.mp3)` or `![tts-audio](audio/scene.wav)`
fn parse_standalone_audio_embed(line: &str) -> Option<AudioEmbed> {
    let trimmed = line.trim();
    if !trimmed.starts_with("![") || !trimmed.ends_with(')') {
        return None;
    }
    let sep = trimmed.find("](")?;
    let label = trimmed[2..sep].trim().to_string();
    let path = trimmed[sep + 2..trimmed.len() - 1].trim().to_string();
    let is_audio = std::path::Path::new(&path)
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            ext.eq_ignore_ascii_case("mp3")
                || ext.eq_ignore_ascii_case("wav")
                || ext.eq_ignore_ascii_case("ogg")
                || ext.eq_ignore_ascii_case("flac")
                || ext.eq_ignore_ascii_case("m4a")
        });
    if is_audio {
        Some(AudioEmbed {
            label: if label.is_empty() {
                path.rsplit('/').next().unwrap_or(&path).to_string()
            } else {
                label
            },
            path,
        })
    } else {
        None
    }
}

/// Converts Markdown into clean plain text suitable for TTS engines while preserving
/// expressive paralinguistic tags like `[laugh]`, `[sigh]`, `[chuckle]`, `[cough]`,
/// and skipping standalone audio embeds.
pub fn markdown_to_tts_text(markdown: &str) -> String {
    let filtered_lines: String = markdown
        .lines()
        .filter(|line| parse_standalone_audio_embed(line).is_none())
        .collect::<Vec<_>>()
        .join("\n");

    let parser = Parser::new(&filtered_lines);
    let mut out = String::with_capacity(filtered_lines.len());
    let mut skip_code_block = false;

    for event in parser {
        match event {
            Event::Start(Tag::CodeBlock(_)) => skip_code_block = true,
            Event::End(TagEnd::CodeBlock) => skip_code_block = false,
            Event::Text(text) | Event::Code(text) if !skip_code_block => {
                out.push_str(&text);
            }
            Event::SoftBreak => out.push(' '),
            Event::HardBreak => out.push('\n'),
            Event::End(
                TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::Item | TagEnd::BlockQuote(_),
            ) if !out.ends_with("\n\n") => {
                out.push_str("\n\n");
            }
            _ => {}
        }
    }

    out.trim().to_string()
}

/// Formats a Markdown audio embed snippet ready to be inserted into a note after MP3 export.
pub fn format_audio_embed(label: &str, rel_audio_path: &str) -> String {
    let safe_label = label.replace(['[', ']'], "");
    let safe_path = rel_audio_path.replace('\\', "/");
    format!("![{safe_label}]({safe_path})")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_compute_words_and_speech_estimate() {
        let text = "one two three ".repeat(50);
        let stats = DocumentStats::from_text(&text);
        assert_eq!(stats.words, 150);
        assert_eq!(stats.estimated_speech_secs, 60);
        assert_eq!(stats.formatted_duration(), "1m 00s");
    }

    #[test]
    fn splits_inline_audio_embeds_cleanly() {
        let md = "# Chapter 1\n\nSome prose.\n\n![Chapter 1 Audio](audio/ch1.mp3)\n\nMore prose.";
        let blocks = split_markdown_blocks(md);
        assert_eq!(blocks.len(), 3);
        assert!(matches!(blocks[0], MarkdownBlock::Html(_)));
        assert_eq!(
            blocks[1],
            MarkdownBlock::AudioPlayer(AudioEmbed {
                label: "Chapter 1 Audio".to_string(),
                path: "audio/ch1.mp3".to_string(),
            })
        );
        assert!(matches!(blocks[2], MarkdownBlock::Html(_)));
    }

    #[test]
    fn markdown_to_tts_preserves_chatterbox_emotion_tags_and_strips_syntax() {
        let md = "# Chapter One\n\nShe **smiled** softly. [sigh] \"Hello,\" she said [laugh]!\n\n![Audio](audio/ch1.mp3)";
        let spoken = markdown_to_tts_text(md);
        assert!(spoken.contains("Chapter One"));
        assert!(spoken.contains("She smiled softly. [sigh]"));
        assert!(spoken.contains("[laugh]"));
        assert!(!spoken.contains("**"));
        assert!(!spoken.contains("audio/ch1.mp3"));
    }
}
