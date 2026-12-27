# Threat Actor Intelligence

Rust-first, local-first daily cyber threat-intelligence collection and weekly whiteboard documentary preparation. This repository is separate from Cyber Digest and CTIA.

## Phase 1–6 capabilities
- Validated TOML configuration and a Rust CLI foundation.
- Bounded RSS/Atom collection with HTTP timeouts, request pacing and retry attempts.
- SQLite persistence, URL-level deduplication and source provenance.
- Deterministic CVE/topic candidate extraction. Candidates are leads, not verified facts.
- Explicit human review workflow with controlled statuses and confidence values.
- Verified-only seven-day reporting and analyst-entered actor profiles.
- Episode planning handoff from verified intelligence.

## Editorial boundary
Collected stories start as pending. Extraction does not verify claims or attribute threat actors. Only a human review action can mark a story verified. Syndicated copies are not independent corroboration. See `docs/EDITORIAL_STANDARDS.md`.

## Requirements
Rust stable, internet access for configured feeds, and FFmpeg for the later local rendering stages.

## Quick start
```bash
cargo build --release
cargo run -- status
cargo run -- collect --backfill-days 3
cargo run -- extract
cargo run -- verify
```

Edit `config/sources.toml` and `config/default.toml` before collection. Review each story using its ID:
```bash
cargo run -- review STORY_ID --status verified --actor "Actor name" --category ransomware --confidence medium
cargo run -- profiles
cargo run -- report
```
Use `rejected` or `needs_review` where appropriate. Do not add an actor name unless reliable evidence supports the attribution.

## Commands
```bash
cargo run -- collect --backfill-days 3
cargo run -- extract
cargo run -- verify
cargo run -- review STORY_ID --status verified --confidence medium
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

## Gemini AI analysis integration
Gemini support is optional and disabled by default. Set `gemini.enabled=true` in `config/default.toml`, configure the model and per-run story limit, then provide the API key through the `GEMINI_API_KEY` environment variable. Never commit API keys.

Run `cargo run -- analyze` to assess pending stories. The integration stores the model, timestamp and structured AI assessment in SQLite. It does **not** change a story's review status or mark anything human-verified. AI output is a triage aid; analysts must independently validate facts, attribution and evidence before publication. API usage may incur charges or be subject to quotas; check Google's current pricing and rate limits before enabling it.

## Video production workflow
See [docs/VIDEO_PRODUCTION_WORKFLOW.md](docs/VIDEO_PRODUCTION_WORKFLOW.md) for the free hybrid 50-minute episode workflow, Gemini TTS guardrails, Inkscape/FFmpeg/Kdenlive toolchain, staged validation gates and local rendering policy. Video production remains manual and resumable. Do not enable billing or assume Gemini API access is free.

## Known limitations
Incident-level cross-URL correlation, claim-level evidence ledger, feed cursors/ETag recovery, broad IOC extraction and automated timezone-aware reporting remain future work. SVGs are draft placeholders, not finished factual illustrations. FFmpeg is an external renderer invoked by Rust. Human factual and audiovisual review is mandatory. See [docs/ROADMAP.md](docs/ROADMAP.md).

The target schedule is Saturday consolidation and Sunday 10:00 AM Asia/Kolkata, but this application does not run itself on a schedule or upload videos to YouTube.

## GitHub Actions
Rust CI checks compilation, tests and release build on pushes and pull requests. The Linux release binary is stored as a downloadable Actions artifact for 7 days.
