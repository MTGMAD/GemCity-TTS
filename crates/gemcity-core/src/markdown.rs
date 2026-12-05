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

/// An inline audio embed discovered in a Markdown document, supporting both standard
/// Markdown (`![Chapter 1](audio/ch1.mp3)`) and Obsidian wikilinks (`![[011.mp3]]`,
/// `![[audio/011.mp3|Chapter 1]]`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioEmbed {
    pub label: String,
    pub path: String,
}

/// A parsed segment of Markdown preview content: YAML frontmatter properties,
/// standard rendered HTML, or an interactive inline audio player embed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MarkdownBlock {
    Frontmatter(Vec<(String, String)>),
    Html(String),
    AudioPlayer(AudioEmbed),
}

/// A byte-range-tracked block used by Obsidian-style Live Preview so users see
/// fully formatted Markdown and can click any block to edit its exact source slice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveMarkdownBlock {
    pub start: usize,
    pub end: usize,
    pub raw: String,
    pub kind: LiveBlockKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiveBlockKind {
    Frontmatter(Vec<(String, String)>),
    AudioPlayer(AudioEmbed),
    FormattedHtml(String),
}

/// Extracts optional leading YAML frontmatter (`---\n...\n---`) from an Obsidian/Markdown note.
/// Returns `Some((properties, frontmatter_end_byte))` if valid frontmatter is present.
pub fn extract_frontmatter(markdown: &str) -> Option<(Vec<(String, String)>, usize)> {
    let trimmed_start = markdown.strip_prefix('\u{feff}').unwrap_or(markdown);
    let bom_offset = markdown.len() - trimmed_start.len();

    let after_open = trimmed_start
        .strip_prefix("---\n")
        .or_else(|| trimmed_start.strip_prefix("---\r\n"))?;

    let open_len = trimmed_start.len() - after_open.len();
    let mut offset = 0usize;
    let mut props = Vec::new();
    let mut found_close = None;

    for raw_line in after_open.split_inclusive('\n') {
        let line = raw_line.trim_end_matches(['\r', '\n']);
        offset += raw_line.len();
        if line.trim() == "---" || line.trim() == "..." {
            found_close = Some(bom_offset + open_len + offset);
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim();
            let val = v.trim().trim_matches('"').trim_matches('\'');
            if !key.is_empty() && !key.starts_with('#') {
                props.push((key.to_string(), val.to_string()));
            }
        }
    }

    let end_byte = found_close?;
    Some((props, end_byte))
}

/// Output prepared for the continuous rich Markdown editor:
/// - `raw_frontmatter`: exact leading YAML frontmatter (preserved verbatim on save)
/// - `frontmatter_props`: parsed key-value pairs for the properties bar
/// - `body_html`: clean semantic HTML with `data-md-raw` markers on wikilinks & audio embeds
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RichEditorDocument {
    pub raw_frontmatter: String,
    pub frontmatter_props: Vec<(String, String)>,
    pub body_html: String,
}

/// Prepares a Markdown document for the unified continuous rich Markdown editor.
/// Preserves YAML frontmatter verbatim, keeps `[[wikilinks]]` round-trip safe, and wraps
/// standalone audio embeds (`![[011.mp3]]` / `![Label](audio.mp3)`) in clean non-editable tokens.
pub fn prepare_rich_editor_document(markdown: &str) -> RichEditorDocument {
    let (raw_frontmatter, frontmatter_props, body) =
        if let Some((props, end_byte)) = extract_frontmatter(markdown) {
            (
                markdown[..end_byte].to_string(),
                props,
                &markdown[end_byte..],
            )
        } else {
            (String::new(), Vec::new(), markdown)
        };

    let mut html_out = String::with_capacity(body.len() * 2 + 64);
    let mut current_md = String::new();

    for line in body.lines() {
        if let Some(embed) = parse_standalone_audio_embed(line) {
            if !current_md.trim().is_empty() {
                html_out.push_str(&render_markdown_html(&current_md));
                current_md.clear();
            }
            let raw_escaped = escape_html_attr(line.trim());
            let label_escaped = escape_html_basic(&embed.label);
            let path_escaped = escape_html_basic(&embed.path);
            html_out.push_str("<div class=\"md-embed-token\" contenteditable=\"false\" data-md-raw=\"");
            html_out.push_str(&raw_escaped);
            html_out.push_str("\"><span class=\"md-embed-badge\">AUDIO</span><span class=\"md-embed-label\">");
            html_out.push_str(&label_escaped);
            html_out.push_str("</span><span class=\"md-embed-path\">");
            html_out.push_str(&path_escaped);
            html_out.push_str("</span></div>\n");
        } else {
            current_md.push_str(line);
            current_md.push('\n');
        }
    }

    if !current_md.trim().is_empty() {
        html_out.push_str(&render_markdown_html(&current_md));
    }

    if html_out.trim().is_empty() {
        html_out.push_str("<p><br></p>");
    }

    RichEditorDocument {
        raw_frontmatter,
        frontmatter_props,
        body_html: html_out,
    }
}

/// Renders Markdown into clean HTML using `CommonMark` + GFM + Obsidian extensions:
/// - Preserves single line breaks inside paragraphs (`SoftBreak -> HardBreak`, Obsidian prose mode)
/// - Renders `==highlighted text==` as `<mark>`
/// - Renders `[[Target|Alias]]` / `[[Target]]` as `.md-wikilink`
pub fn render_markdown_html(markdown: &str) -> String {
    let preprocessed = preprocess_obsidian_inline_syntax(markdown);
    let options = Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TABLES
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_SMART_PUNCTUATION;
    let parser = Parser::new_ext(&preprocessed, options).map(|event| match event {
        Event::SoftBreak => Event::HardBreak,
        other => other,
    });
    let mut html_out = String::with_capacity(preprocessed.len() * 2);
    html::push_html(&mut html_out, parser);
    html_out
}

/// Splits a Markdown document into frontmatter, alternating HTML chunks, and inline audio player blocks
/// so the preview pane mounts interactive Rust audio players at the exact position of both
/// `![label](path.mp3)` and Obsidian `![[path.mp3]]` embeds.
pub fn split_markdown_blocks(markdown: &str) -> Vec<MarkdownBlock> {
    let mut blocks = Vec::new();
    let body = if let Some((props, end_byte)) = extract_frontmatter(markdown) {
        if !props.is_empty() {
            blocks.push(MarkdownBlock::Frontmatter(props));
        }
        &markdown[end_byte..]
    } else {
        markdown
    };

    let mut current_md = String::new();
    for line in body.lines() {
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

/// Splits a Markdown document into exact byte-range blocks for Obsidian-style Live Preview editing.
pub fn split_live_markdown_blocks(markdown: &str) -> Vec<LiveMarkdownBlock> {
    let mut blocks = Vec::new();
    let mut cursor = 0usize;

    if let Some((props, end_byte)) = extract_frontmatter(markdown) {
        let raw = markdown[..end_byte].trim_end_matches(['\r', '\n']).to_string();
        let trim_end = raw.len();
        blocks.push(LiveMarkdownBlock {
            start: 0,
            end: trim_end,
            raw,
            kind: LiveBlockKind::Frontmatter(props),
        });
        cursor = end_byte;
    }

    let bytes = markdown.as_bytes();
    let len = bytes.len();

    let mut in_fence = false;
    let mut fence_marker: u8 = b'`';
    let mut block_start: Option<usize> = None;
    let mut block_end: usize = cursor;

    let flush_block = |blocks: &mut Vec<LiveMarkdownBlock>,
                       start_opt: &mut Option<usize>,
                       end: usize| {
        if let Some(start) = start_opt.take() {
            let slice = &markdown[start..end];
            let trimmed = slice.trim_end_matches(['\r', '\n']);
            if !trimmed.trim().is_empty() {
                blocks.push(LiveMarkdownBlock {
                    start,
                    end: start + trimmed.len(),
                    raw: trimmed.to_string(),
                    kind: LiveBlockKind::FormattedHtml(render_markdown_html(trimmed)),
                });
            }
        }
    };

    while cursor < len {
        let line_start = cursor;
        while cursor < len && bytes[cursor] != b'\n' {
            cursor += 1;
        }
        let line_no_nl = &markdown[line_start..cursor];
        let line_clean = line_no_nl.trim_end_matches('\r');
        if cursor < len && bytes[cursor] == b'\n' {
            cursor += 1;
        }

        let trimmed = line_clean.trim();

        // Track fenced code blocks so blank lines inside ```...``` stay in the same block
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            let ch = trimmed.as_bytes()[0];
            if !in_fence {
                if block_start.is_some() {
                    flush_block(&mut blocks, &mut block_start, block_end);
                }
                in_fence = true;
                fence_marker = ch;
                block_start = Some(line_start);
                block_end = cursor;
                continue;
            } else if ch == fence_marker {
                block_end = cursor;
                in_fence = false;
                flush_block(&mut blocks, &mut block_start, block_end);
                continue;
            }
        }

        if in_fence {
            block_end = cursor;
            continue;
        }

        // Blank line separates blocks
        if trimmed.is_empty() {
            flush_block(&mut blocks, &mut block_start, block_end);
            continue;
        }

        // Standalone audio embed (either `![...](...mp3)` or `![[...mp3]]`) gets its own interactive block
        if let Some(embed) = parse_standalone_audio_embed(line_clean) {
            flush_block(&mut blocks, &mut block_start, block_end);
            blocks.push(LiveMarkdownBlock {
                start: line_start,
                end: line_start + line_clean.len(),
                raw: line_clean.to_string(),
                kind: LiveBlockKind::AudioPlayer(embed),
            });
            continue;
        }

        // ATX Headings (`# ...`) and thematic breaks (`---`, `***`) form clean standalone blocks
        let is_heading = is_atx_heading(trimmed);
        let is_hr = is_thematic_break(trimmed);
        if is_heading || is_hr {
            flush_block(&mut blocks, &mut block_start, block_end);
            blocks.push(LiveMarkdownBlock {
                start: line_start,
                end: line_start + line_clean.len(),
                raw: line_clean.to_string(),
                kind: LiveBlockKind::FormattedHtml(render_markdown_html(line_clean)),
            });
            continue;
        }

        if block_start.is_none() {
            block_start = Some(line_start);
        }
        block_end = cursor;
    }

    flush_block(&mut blocks, &mut block_start, block_end);
    blocks
}

fn is_atx_heading(trimmed: &str) -> bool {
    let hashes = trimmed.bytes().take_while(|&b| b == b'#').count();
    (1..=6).contains(&hashes)
        && trimmed
            .as_bytes()
            .get(hashes)
            .is_some_and(|&b| b == b' ' || b == b'\t')
}

fn is_thematic_break(trimmed: &str) -> bool {
    let compact: String = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
    compact.len() >= 3
        && (compact.chars().all(|c| c == '-')
            || compact.chars().all(|c| c == '*')
            || compact.chars().all(|c| c == '_'))
}

/// Finds all audio file embeds referenced in a Markdown document (both `![...](...mp3)` and `![[...mp3]]`).
pub fn extract_audio_embeds(markdown: &str) -> Vec<AudioEmbed> {
    let body = extract_frontmatter(markdown).map_or(markdown, |(_, end)| &markdown[end..]);
    body.lines()
        .filter_map(parse_standalone_audio_embed)
        .collect()
}

fn is_audio_extension(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            ext.eq_ignore_ascii_case("mp3")
                || ext.eq_ignore_ascii_case("wav")
                || ext.eq_ignore_ascii_case("ogg")
                || ext.eq_ignore_ascii_case("flac")
                || ext.eq_ignore_ascii_case("m4a")
        })
}

/// Parses a standalone Markdown or Obsidian audio embed line such as:
/// - `![Chapter 1](audio/chapter-1.mp3)`
/// - `![[011.mp3]]`
/// - `![[audio/011.mp3|Scene 11]]`
fn parse_standalone_audio_embed(line: &str) -> Option<AudioEmbed> {
    let trimmed = line.trim();

    // 1. Obsidian wikilink embed: `![[path.mp3]]` or `![[path.mp3|Label]]`
    if let Some(inner) = trimmed.strip_prefix("![[").and_then(|s| s.strip_suffix("]]")) {
        let (raw_path, raw_label) = match inner.split_once('|') {
            Some((p, l)) => (p.trim(), l.trim()),
            None => (inner.trim(), ""),
        };
        if is_audio_extension(raw_path) {
            let label = if raw_label.is_empty() {
                raw_path.rsplit('/').next().unwrap_or(raw_path).to_string()
            } else {
                raw_label.to_string()
            };
            return Some(AudioEmbed {
                label,
                path: raw_path.to_string(),
            });
        }
        return None;
    }

    // 2. Standard Markdown image/audio embed: `![Label](path.mp3)`
    if !trimmed.starts_with("![") || !trimmed.ends_with(')') {
        return None;
    }
    let sep = trimmed.find("](")?;
    let label = trimmed[2..sep].trim().to_string();
    let path = trimmed[sep + 2..trimmed.len() - 1].trim().to_string();
    if is_audio_extension(&path) {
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

/// Converts Obsidian inline extensions (`==highlight==`, `[[Target|Alias]]`, `[[Target]]`)
/// outside of fenced code blocks and inline code spans before `pulldown_cmark` parsing.
fn preprocess_obsidian_inline_syntax(markdown: &str) -> String {
    let mut out = String::with_capacity(markdown.len() + 64);
    let mut in_fence = false;

    for raw_line in markdown.split_inclusive('\n') {
        let trimmed = raw_line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            out.push_str(raw_line);
            continue;
        }
        if in_fence {
            out.push_str(raw_line);
            continue;
        }
        out.push_str(&transform_obsidian_inline_line(raw_line));
    }
    out
}

fn transform_obsidian_inline_line(line: &str) -> String {
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len + 16);
    let mut i = 0usize;
    let mut in_code = false;

    while i < len {
        if bytes[i] == b'`' {
            in_code = !in_code;
            out.push('`');
            i += 1;
            continue;
        }

        if !in_code {
            // `==highlighted text==` -> `<mark>highlighted text</mark>`
            if i + 1 < len && bytes[i] == b'=' && bytes[i + 1] == b'=' {
                if let Some(rel_end) = line[i + 2..].find("==") {
                    let inner = &line[i + 2..i + 2 + rel_end];
                    if !inner.is_empty() && !inner.contains('\n') {
                        out.push_str("<mark>");
                        out.push_str(inner);
                        out.push_str("</mark>");
                        i = i + 2 + rel_end + 2;
                        continue;
                    }
                }
            }

            // `[[Target|Alias]]` or `[[Target]]` (skip `![[...]]` embeds)
            let prev_is_bang = i > 0 && bytes[i - 1] == b'!';
            if !prev_is_bang && i + 1 < len && bytes[i] == b'[' && bytes[i + 1] == b'[' {
                if let Some(rel_end) = line[i + 2..].find("]]") {
                    let inner = &line[i + 2..i + 2 + rel_end];
                    if !inner.is_empty() && !inner.contains('\n') {
                        let raw_wiki = &line[i..i + 2 + rel_end + 2];
                        let display = match inner.split_once('|') {
                            Some((_, alias)) => alias.trim(),
                            None => inner.trim(),
                        };
                        out.push_str("<span class=\"md-wikilink\" data-md-raw=\"");
                        out.push_str(&escape_html_attr(raw_wiki));
                        out.push_str("\">");
                        out.push_str(&escape_html_basic(display));
                        out.push_str("</span>");
                        i = i + 2 + rel_end + 2;
                        continue;
                    }
                }
            }
        }

        let ch = line[i..].chars().next().unwrap_or('\0');
        out.push(ch);
        i += ch.len_utf8();
    }

    out
}

fn escape_html_basic(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn escape_html_attr(s: &str) -> String {
    escape_html_basic(s).replace('"', "&quot;")
}

/// Converts Markdown into clean plain text suitable for TTS engines while preserving
/// expressive paralinguistic tags like `[laugh]`, `[sigh]`, `[chuckle]`, `[cough]`,
/// stripping YAML frontmatter, standalone audio embeds (`![...]` & `![[...]]`),
/// and turning Obsidian `[[Target|Alias]]` / `==highlight==` into natural spoken words.
pub fn markdown_to_tts_text(markdown: &str) -> String {
    let body = extract_frontmatter(markdown).map_or(markdown, |(_, end)| &markdown[end..]);

    let filtered_lines: String = body
        .lines()
        .filter(|line| parse_standalone_audio_embed(line).is_none())
        .map(clean_obsidian_for_tts)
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

fn clean_obsidian_for_tts(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;

    while i < len {
        // Strip inline `![[...]]` embeds completely
        if i + 2 < len && bytes[i] == b'!' && bytes[i + 1] == b'[' && bytes[i + 2] == b'[' {
            if let Some(rel_end) = line[i + 3..].find("]]") {
                i = i + 3 + rel_end + 2;
                continue;
            }
        }
        // `[[Target|Alias]]` -> `Alias`, `[[Target]]` -> `Target`
        if i + 1 < len && bytes[i] == b'[' && bytes[i + 1] == b'[' {
            if let Some(rel_end) = line[i + 2..].find("]]") {
                let inner = &line[i + 2..i + 2 + rel_end];
                let spoken = match inner.split_once('|') {
                    Some((_, alias)) => alias.trim(),
                    None => inner.trim(),
                };
                out.push_str(spoken);
                i = i + 2 + rel_end + 2;
                continue;
            }
        }
        // `==text==` -> `text`
        if i + 1 < len && bytes[i] == b'=' && bytes[i + 1] == b'=' {
            if let Some(rel_end) = line[i + 2..].find("==") {
                out.push_str(&line[i + 2..i + 2 + rel_end]);
                i = i + 2 + rel_end + 2;
                continue;
            }
        }

        let ch = line[i..].chars().next().unwrap_or('\0');
        out.push(ch);
        i += ch.len_utf8();
    }

    out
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
    fn splits_inline_audio_embeds_including_obsidian_wikilinks() {
        let md = "---\ntitle: Chapter 1\nstatus: draft\n---\n# Chapter 1\n\nSome prose.\n\n![[011.mp3]]\n\n![Chapter 1 Audio](audio/ch1.mp3)\n\nMore prose.";
        let blocks = split_markdown_blocks(md);
        assert_eq!(blocks.len(), 5);
        assert!(matches!(blocks[0], MarkdownBlock::Frontmatter(_)));
        assert!(matches!(blocks[1], MarkdownBlock::Html(_)));
        assert_eq!(
            blocks[2],
            MarkdownBlock::AudioPlayer(AudioEmbed {
                label: "011.mp3".to_string(),
                path: "011.mp3".to_string(),
            })
        );
        assert_eq!(
            blocks[3],
            MarkdownBlock::AudioPlayer(AudioEmbed {
                label: "Chapter 1 Audio".to_string(),
                path: "audio/ch1.mp3".to_string(),
            })
        );
        assert!(matches!(blocks[4], MarkdownBlock::Html(_)));
    }

    #[test]
    fn renders_obsidian_soft_breaks_highlights_and_wikilinks() {
        let md = "First line\nSecond line with ==glow== and [[Wendy|her]]";
        let html = render_markdown_html(md);
        assert!(html.contains("<br />"));
        assert!(html.contains("<mark>glow</mark>"));
        assert!(html.contains("class=\"md-wikilink\""));
        assert!(html.contains("data-md-raw=\"[[Wendy|her]]\""));
        assert!(html.contains(">her</span>"));
    }

    #[test]
    fn live_markdown_blocks_preserve_exact_source_byte_ranges() {
        let md = "# Title\n\nFirst paragraph.\n\n![[011.mp3]]\n\n> Quoted line.";
        let blocks = split_live_markdown_blocks(md);
        assert_eq!(blocks.len(), 4);
        for b in &blocks {
            assert_eq!(&md[b.start..b.end], b.raw);
        }
        assert!(matches!(blocks[2].kind, LiveBlockKind::AudioPlayer(_)));
    }

    #[test]
    fn markdown_to_tts_preserves_chatterbox_emotion_tags_and_strips_obsidian_syntax() {
        let md = "---\ntags: story\n---\n# Chapter One\n\nShe **smiled** at [[Grant|him]] with ==warmth==. [sigh] \"Hello,\" she said [laugh]!\n\n![[011.mp3]]\n![Audio](audio/ch1.mp3)";
        let spoken = markdown_to_tts_text(md);
        assert!(spoken.contains("Chapter One"));
        assert!(spoken.contains("She smiled at him with warmth. [sigh]"));
        assert!(spoken.contains("[laugh]"));
        assert!(!spoken.contains("**"));
        assert!(!spoken.contains("011.mp3"));
        assert!(!spoken.contains("tags:"));
    }
}
