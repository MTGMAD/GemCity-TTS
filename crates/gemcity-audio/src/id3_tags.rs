use chrono::{DateTime, Utc};
use gemcity_core::TtsProvenance;
use id3::frame::{Comment, ExtendedText, Lyrics, Picture, PictureType};
use id3::{Content, Frame, Tag, TagLike, Version};
use std::collections::BTreeMap;
use std::path::Path;

use crate::error::{AudioError, Result};
use crate::tags::{CoverArt, Mp3TagMetadata};

const TRANSCRIPT_DESC: &str = "GemCity-TTS Transcript";
const ENCODED_BY: &str = "GemCity-TTS";

const TXXX_ENGINE_ID: &str = "TTS_ENGINE";
const TXXX_ENGINE_NAME: &str = "TTS_ENGINE_NAME";
const TXXX_MODEL_ID: &str = "TTS_MODEL";
const TXXX_VOICE_ID: &str = "TTS_VOICE";
const TXXX_VOICE_NAME: &str = "TTS_VOICE_NAME";
const TXXX_SPEED: &str = "TTS_SPEED";
const TXXX_REF_AUDIO: &str = "TTS_REFERENCE_AUDIO";
const TXXX_GENERATED_AT: &str = "TTS_GENERATED_AT";

/// Writes full `ID3v2.3` metadata (common tags, custom `TXXX` tags, `USLT` full spoken transcript,
/// `TXXX` TTS Engine/Model/Voice provenance, and optional `APIC` cover art) to an MP3 file.
pub fn write_id3_tags(path: &Path, meta: &Mp3TagMetadata) -> Result<()> {
    let mut tag = Tag::new();

    if !meta.title.trim().is_empty() {
        tag.set_title(meta.title.trim());
    }
    if !meta.artist.trim().is_empty() {
        tag.set_artist(meta.artist.trim());
    }
    if !meta.album.trim().is_empty() {
        tag.set_album(meta.album.trim());
    }
    if !meta.album_artist.trim().is_empty() {
        tag.set_album_artist(meta.album_artist.trim());
    }
    if let Some(track) = meta.track_number {
        tag.set_track(track);
    }
    if let Some(total) = meta.total_tracks {
        tag.set_total_tracks(total);
    }
    if let Some(year) = meta.year {
        tag.set_year(year);
    }
    if !meta.genre.trim().is_empty() {
        tag.set_genre(meta.genre.trim());
    }

    let lang = normalize_iso_lang(&meta.language);
    if !meta.comment.trim().is_empty() {
        tag.add_frame(Comment {
            lang: lang.clone(),
            description: String::new(),
            text: meta.comment.trim().to_string(),
        });
    }
    if !meta.composer.trim().is_empty() {
        tag.add_frame(Frame::text("TCOM", meta.composer.trim()));
    }
    if !meta.publisher.trim().is_empty() {
        tag.add_frame(Frame::text("TPUB", meta.publisher.trim()));
    }
    if !meta.copyright.trim().is_empty() {
        tag.add_frame(Frame::text("TCOP", meta.copyright.trim()));
    }
    tag.add_frame(Frame::text("TLAN", lang.clone()));
    tag.add_frame(Frame::text("TSSE", ENCODED_BY));

    // Full spoken text stored in USLT (Unsynchronized Lyrics / Transcript)
    if !meta.full_text.trim().is_empty() {
        tag.add_frame(Lyrics {
            lang,
            description: TRANSCRIPT_DESC.to_string(),
            text: meta.full_text.clone(),
        });
    }

    // Structured TTS Engine / Model / Voice provenance
    if let Some(ref prov) = meta.provenance {
        add_txxx(&mut tag, TXXX_ENGINE_ID, &prov.engine_id);
        add_txxx(&mut tag, TXXX_ENGINE_NAME, &prov.engine_name);
        add_txxx(&mut tag, TXXX_MODEL_ID, &prov.model_id);
        add_txxx(&mut tag, TXXX_VOICE_ID, &prov.voice_id);
        add_txxx(&mut tag, TXXX_VOICE_NAME, &prov.voice_name);
        add_txxx(&mut tag, TXXX_SPEED, &format!("{:.2}", prov.speed));
        if let Some(ref ref_clip) = prov.reference_audio {
            add_txxx(&mut tag, TXXX_REF_AUDIO, ref_clip);
        }
        add_txxx(&mut tag, TXXX_GENERATED_AT, &prov.generated_at.to_rfc3339());
    }

    // Additional arbitrary user-defined TXXX tags
    for (key, value) in &meta.custom_tags {
        let trimmed = key.trim();
        if !trimmed.is_empty() && !is_reserved_provenance_key(trimmed) {
            add_txxx(&mut tag, trimmed, value);
        }
    }

    // Optional Cover Art (APIC)
    if let Some(ref cover) = meta.cover_art {
        tag.add_frame(Picture {
            mime_type: cover.mime_type.clone(),
            picture_type: PictureType::CoverFront,
            description: "Cover".to_string(),
            data: cover.data.clone(),
        });
    }

    // ID3v2.3 gives the broadest compatibility across OS media players & audiobooks
    tag.write_to_path(path, Version::Id3v23)
        .map_err(|err| AudioError::Metadata(format!("failed writing ID3 tags: {err}")))?;
    Ok(())
}

/// Reads `ID3v2` metadata back from an MP3 file, including the full `USLT` transcript,
/// `TXXX` TTS provenance, custom tags, and `APIC` cover art.
pub fn read_id3_tags(path: &Path) -> Result<Mp3TagMetadata> {
    let tag = match Tag::read_from_path(path) {
        Ok(t) => t,
        Err(err) if matches!(err.kind, id3::ErrorKind::NoTag) => {
            return Ok(Mp3TagMetadata {
                title: path
                    .file_stem()
                    .map_or_else(String::new, |s| s.to_string_lossy().into_owned()),
                comment: String::new(),
                genre: String::new(),
                ..Mp3TagMetadata::default()
            });
        }
        Err(err) => {
            return Err(AudioError::Metadata(format!(
                "failed reading ID3 tags from {}: {err}",
                path.display()
            )));
        }
    };

    let mut meta = Mp3TagMetadata {
        title: tag.title().unwrap_or_default().to_string(),
        artist: tag.artist().unwrap_or_default().to_string(),
        album: tag.album().unwrap_or_default().to_string(),
        album_artist: tag.album_artist().unwrap_or_default().to_string(),
        track_number: tag.track(),
        total_tracks: tag.total_tracks(),
        year: tag.year().or_else(|| tag.date_recorded().map(|d| d.year)),
        genre: tag.genre_parsed().unwrap_or_default().into_owned(),
        comment: tag
            .comments()
            .next()
            .map(|c| c.text.clone())
            .unwrap_or_default(),
        composer: text_frame(&tag, "TCOM"),
        publisher: text_frame(&tag, "TPUB"),
        copyright: text_frame(&tag, "TCOP"),
        language: {
            let l = text_frame(&tag, "TLAN");
            if l.is_empty() { "eng".to_string() } else { l }
        },
        full_text: String::new(),
        provenance: None,
        custom_tags: BTreeMap::new(),
        cover_art: None,
    };

    // Prefer our GemCity-TTS USLT transcript frame, falling back to any USLT frame
    if let Some(uslt) = tag
        .lyrics()
        .find(|l| l.description == TRANSCRIPT_DESC)
        .or_else(|| tag.lyrics().next())
    {
        meta.full_text.clone_from(&uslt.text);
    }

    // Parse TXXX provenance & additional user custom tags
    let mut prov_map = BTreeMap::<String, String>::new();
    for ext in tag.extended_texts() {
        if is_reserved_provenance_key(&ext.description) {
            prov_map.insert(ext.description.clone(), ext.value.clone());
        } else {
            meta.custom_tags
                .insert(ext.description.clone(), ext.value.clone());
        }
    }

    if let Some(engine_id) = prov_map.get(TXXX_ENGINE_ID) {
        let generated_at = prov_map
            .get(TXXX_GENERATED_AT)
            .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
            .map_or_else(Utc::now, |dt| dt.with_timezone(&Utc));
        let speed = prov_map
            .get(TXXX_SPEED)
            .and_then(|s| s.parse::<f32>().ok())
            .unwrap_or(1.0);
        meta.provenance = Some(TtsProvenance {
            engine_id: engine_id.clone(),
            engine_name: prov_map
                .get(TXXX_ENGINE_NAME)
                .cloned()
                .unwrap_or_else(|| engine_id.clone()),
            model_id: prov_map.get(TXXX_MODEL_ID).cloned().unwrap_or_default(),
            voice_id: prov_map.get(TXXX_VOICE_ID).cloned().unwrap_or_default(),
            voice_name: prov_map
                .get(TXXX_VOICE_NAME)
                .cloned()
                .unwrap_or_else(|| prov_map.get(TXXX_VOICE_ID).cloned().unwrap_or_default()),
            speed,
            reference_audio: prov_map.get(TXXX_REF_AUDIO).cloned(),
            generated_at,
        });
    }

    if let Some(pic) = tag.pictures().next() {
        meta.cover_art = Some(CoverArt {
            mime_type: pic.mime_type.clone(),
            data: pic.data.clone(),
        });
    }

    Ok(meta)
}

fn add_txxx(tag: &mut Tag, key: &str, value: &str) {
    tag.add_frame(ExtendedText {
        description: key.to_string(),
        value: value.to_string(),
    });
}

fn text_frame(tag: &Tag, id: &str) -> String {
    tag.get(id)
        .and_then(|f| match f.content() {
            Content::Text(s) => Some(s.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

fn is_reserved_provenance_key(key: &str) -> bool {
    matches!(
        key,
        TXXX_ENGINE_ID
            | TXXX_ENGINE_NAME
            | TXXX_MODEL_ID
            | TXXX_VOICE_ID
            | TXXX_VOICE_NAME
            | TXXX_SPEED
            | TXXX_REF_AUDIO
            | TXXX_GENERATED_AT
    )
}

fn normalize_iso_lang(input: &str) -> String {
    let letters: String = input
        .chars()
        .filter(char::is_ascii_alphabetic)
        .take(3)
        .collect::<String>()
        .to_ascii_lowercase();
    if letters.len() == 3 {
        letters
    } else {
        "eng".to_string()
    }
}
