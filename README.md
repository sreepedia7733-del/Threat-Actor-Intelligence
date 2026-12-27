# Threat Actor Intelligence

Rust-first, local-first daily cyber threat-intelligence collection and weekly whiteboard documentary preparation. Separate from Cyber Digest.

## Features
- Configurable RSS/Atom feeds with bounded collection.
- SQLite persistence, URL deduplication and source provenance.
- Human-controlled verification; only verified stories enter reports.
- Seven-day reports and actor profile index.
- Manually invoked synopsis, narration batches, storyboard, SVG drafts and FFmpeg rendering.
- Whiteboard style: white background, black hand-drawn outlines, red attacker highlights, blue defensive actions.
- No MITRE ATT&CK mappings, no paid API requirement, no automatic publishing.

## Video production workflow

See [docs/VIDEO_PRODUCTION_WORKFLOW.md](docs/VIDEO_PRODUCTION_WORKFLOW.md) for the free hybrid 50-minute episode workflow, Gemini TTS guardrails, Inkscape/FFmpeg/Kdenlive toolchain, staged validation gates, local rendering policy and resumable episode workspace.

## Requirements
Rust stable, internet access for feeds, and FFmpeg for video rendering.

## Quick start
```bash
cargo build --release
cargo run -- status
cargo run -- collect --backfill-days 3
cargo run -- verify
```
Edit `config/sources.toml` and `config/default.toml`. Schedule target: Saturday consolidation, Sunday 10:00 AM Asia/Kolkata; this app does not schedule or upload videos.

## Commands
```bash
cargo run -- collect --backfill-days 3
cargo run -- verify
cargo run -- profiles
cargo run -- report
cargo run -- plan-episode
cargo run -- narration --batch-size 2
cargo run -- storyboard
cargo run -- illustrations --batch-size 3
cargo run -- render
cargo run -- validate
cargo run -- resume
cargo run -- status
```
Collected stories start as pending. Run `extract` to identify candidate CVEs/topics, then inspect primary evidence and use `review` to set a status. Actor attribution is analyst-entered; extraction never verifies claims. Never mark an item verified solely because multiple outlets repeat one unsupported claim. See `docs/EDITORIAL_STANDARDS.md`.

Current limitations and roadmap are documented in `docs/ROADMAP.md`. SVGs are draft placeholders, not finished factual illustrations. FFmpeg is an external renderer invoked by Rust. Human factual and audiovisual review is mandatory.

## GitHub Actions
The Rust CI workflow checks compilation and tests on pushes to `main`. It also builds a Linux release binary and stores it as a downloadable Actions artifact for 7 days. You can start it manually from **Actions → Rust CI → Run workflow**.
