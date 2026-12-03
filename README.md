# GemCity-TTS

A modern, local-first, **CPU-optimized** Markdown Story & Text-to-Speech desktop studio built in **100% Rust** (backend + Dioxus Desktop UI).

## Features (Phased Build)

- **100% Rust Backend & UI:** Cross-platform desktop app powered by [Dioxus Desktop](https://dioxuslabs.com) with a sleek Dark & Light studio theme.
- **CPU-First Local TTS Engines:** Designed to run cleanly on CPU-only laptops and desktops with configurable CPU thread budgets (`Quiet` / `Balanced` / `Fast`):
  1. **Phonon 31M (Gradium)** — Native Rust `ptts` runtime (~64 MB `q8` GGUF, ~5x RT on 1 CPU core, 37 voices).
  2. **Kokoro-82M** — Native Rust ONNX Runtime CPU inference (Apache 2.0, natural long-form narration).
  3. **Kyutai Pocket TTS (100M)** — Auto-managed `uv` CPU PyTorch sidecar (~200ms streaming TTFA on 2 CPU cores, zero-shot voice cloning, 7 European languages).
  4. **Chatterbox-Nano (110M)** — Auto-managed `uv` CPU PyTorch sidecar (expressive `[laugh]`, `[sigh]`, `[chuckle]`, `[cough]` tags + 5s zero-shot voice cloning).
- **Markdown Story Vault:** Collapsible left sidebar with folder/note CRUD, search, and vault switching.
- **TTS Studio & Right-Click Workflow:** Collapsible right sidebar + editor right-click menu for *Read Selection*, *Export to MP3*, and emotion tag insertion.
- **MP3 Export with Full-Text Transcript & Provenance:** ID3v2 tag editor embedding all common & custom tags, full spoken text (`USLT`), and tracked Engine/Model/Voice provenance (`TXXX`), plus inline audio players right inside your Markdown stories.
- **Multi-Voice Cast & Dialogue Mode (Phase 5):** Assign distinct voices/engines to characters in Markdown and stitch multi-voice MP3 audiobooks with ID3 chapter markers.

## Workspace Layout

- `crates/gemcity-core` — Vault filesystem manager, Markdown renderer & TTS text cleaner, manifest provenance tracking, persistent app settings.
- `crates/gemcity-audio` — PCM audio buffers, MP3 encoding, ID3v2 tagger/reader, and local playback.
- `crates/gemcity-tts` — Unified async `TtsEngine` trait, CPU thread budgeter, streaming sentence chunker, and 4-engine catalog & one-click installer.
- `crates/gemcity-app` — Dioxus Desktop GUI (`gemcity-tts` binary).

## Building & Testing

```bash
# Run all unit tests
cargo test --workspace

# Run clippy lints
cargo clippy --workspace --all-targets

# Launch the desktop studio
cargo run -p gemcity-app
```

> **Linux build prerequisites (Ubuntu/Debian):**
> `sudo apt-get install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev libasound2-dev`

## License

Licensed under **AGPL-3.0-only** — see [LICENSE](LICENSE).
