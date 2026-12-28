# Threat Actor Intelligence

Rust-first, local-first cyber threat-intelligence collection and weekly documentary/podcast preparation. Separate from Cyber Digest and CTIA.

## Features
- Configurable RSS/Atom feeds with bounded collection.
- SQLite persistence, URL deduplication and source provenance.
- Human-controlled verification; only verified stories enter reports.
- Additive structured database for threat actors, aliases, incidents, attribution confidence, evidence claims, targets, campaigns, tools and IOCs.
- Weekly report with global overview, actor investigations, incident investigations, threat landscape, SOC analyst intelligence, conclusion and evidence register.
- Manually invoked synopsis, narration batches, storyboard, SVG drafts and FFmpeg rendering.
- Whiteboard style: white background, black hand-drawn outlines, red attacker highlights, blue defensive actions.
- No MITRE ATT&CK mappings, no paid API requirement, no automatic publishing.

## Report format

See [docs/THREAT_INTELLIGENCE_REPORT_FORMAT.md](docs/THREAT_INTELLIGENCE_REPORT_FORMAT.md) for the standard editorial structure and [docs/DATABASE_SCHEMA.md](docs/DATABASE_SCHEMA.md) for structured intelligence storage and safe data-entry guidance. The generated report includes structured details only when linked to human-verified source stories. Missing fields remain unavailable rather than inferred.

## Video and podcast production

See [docs/VIDEO_PRODUCTION_WORKFLOW.md](docs/VIDEO_PRODUCTION_WORKFLOW.md) for the free hybrid 50-minute video workflow, Gemini TTS guardrails, Inkscape/FFmpeg/Kdenlive toolchain, staged validation gates, local rendering policy and resumable episode workspace.

The planned second format is a separately scripted, approximately 60-minute investigative audio podcast with additional verified material and deeper SOC analysis. It must use the same evidence ledger as the documentary and must not invent details to fill time.

## Requirements

Rust stable, internet access for feeds, and FFmpeg for video rendering.

## Quick start

```bash
cargo build --release
cargo run -- status
cargo run -- collect --backfill-days 3
cargo run -- gemini-extract --limit 3
cargo run -- review-candidates
cargo run -- verify
cargo run -- import-candidates candidate.json
cargo run -- review-candidates
cargo run -- approve-candidate <candidate-uuid> --reviewer "Analyst name"
cargo run -- reject-candidate <candidate-uuid> --reviewer "Analyst name" --reason "Reason"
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

Gemini API extraction is optional and disabled by default. Configure it using [docs/GEMINI_API_SETUP.md](docs/GEMINI_API_SETUP.md); it reads `GEMINI_API_KEY` from the local environment and stages candidate JSON using `docs/GEMINI_EXTRACTION_PROMPT.md` and `docs/INTELLIGENCE_CANDIDATE_SCHEMA.json`. Importing or generating a candidate only stages it in `output/review_queue`; it does not publish or verify it. A human reviewer must inspect the original source and explicitly approve or reject the candidate. Approval links actor, incident, claims and indicators to the source story, then marks that source story verified. AI-suggested attribution and indicators remain labelled reported/unassessed; they are never auto-confirmed. See `docs/EDITORIAL_STANDARDS.md`.

The schema migration runs automatically on application startup and preserves existing story data. Structured ingestion is available through the CLI review queue. See `docs/DATABASE_SCHEMA.md` for the storage model and `docs/ROADMAP.md` for remaining work.

Current limitations and roadmap are documented in `docs/ROADMAP.md`. SVGs are draft placeholders, not finished factual illustrations. FFmpeg is an external renderer invoked by Rust. Human factual and audiovisual review is mandatory.

## GitHub Actions

The Rust CI workflow checks compilation and tests on pushes to `main`. It also builds a Linux release binary and stores it as a downloadable Actions artifact for 7 days. You can start it manually from **Actions → Rust CI → Run workflow**.
