/// Splits long story prose into CPU-friendly sentence/paragraph chunks so
/// playback can start quickly without spiking memory on CPU-only machines.
///
/// Keeps paralinguistic tags like `[laugh]` or `[sigh]` attached to their surrounding
/// sentence and respects `max_chars` as a soft ceiling.
pub fn split_for_cpu_streaming(text: &str, max_chars: usize) -> Vec<String> {
    let ceiling = max_chars.max(60);
    let mut chunks = Vec::new();

    for paragraph in text.split("\n\n") {
        let trimmed = paragraph.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.chars().count() <= ceiling {
            chunks.push(trimmed.to_string());
            continue;
        }

        let mut current = String::new();
        for sentence in split_sentences(trimmed) {
            if !current.is_empty()
                && current.chars().count() + 1 + sentence.chars().count() > ceiling
            {
                chunks.push(current.trim().to_string());
                current.clear();
            }
            if !current.is_empty() {
                current.push(' ');
            }
            current.push_str(&sentence);
        }
        if !current.trim().is_empty() {
            chunks.push(current.trim().to_string());
        }
    }

    chunks
}

fn split_sentences(paragraph: &str) -> Vec<String> {
    let mut sentences = Vec::new();
    let mut buf = String::new();
    let chars: Vec<char> = paragraph.chars().collect();
    let len = chars.len();

    for (idx, &ch) in chars.iter().enumerate() {
        buf.push(ch);
        let is_terminal = matches!(ch, '.' | '!' | '?');
        let next_is_boundary = idx + 1 == len || chars[idx + 1].is_whitespace() || chars[idx + 1] == '"';
        if is_terminal && next_is_boundary {
            // Pull closing quote into the same sentence if present
            if idx + 1 < len && chars[idx + 1] == '"' {
                continue;
            }
            let s = buf.trim().to_string();
            if !s.is_empty() {
                sentences.push(s);
            }
            buf.clear();
        }
    }
    let tail = buf.trim().to_string();
    if !tail.is_empty() {
        sentences.push(tail);
    }
    sentences
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_long_paragraphs_on_sentence_boundaries() {
        let text = "First sentence is here. Second sentence is also quite long for testing! [sigh] Third sentence wraps it up.";
        let chunks = split_for_cpu_streaming(text, 70);
        assert!(chunks.len() >= 2);
        assert!(chunks.iter().any(|c| c.contains("[sigh]")));
        let rejoined = chunks.join(" ");
        assert!(rejoined.contains("First sentence"));
        assert!(rejoined.contains("Third sentence"));
    }
}
