# Roadmap and implementation boundary

## Implemented

- Rust CLI, TOML configuration and RSS/Atom collection.
- SQLite URL deduplication and source provenance.
- Pending-story review and verified-only weekly reporting.
- Additive, idempotent SQLite schema migration (version 1) that preserves existing story data.
- Structured threat actor profiles and source-backed aliases.
- Incident records with incident/disclosure dates, targets, sectors, geography and impact fields.
- Actor-to-incident attribution status, confidence and rationale.
- Incident-to-source relationships and claim-level evidence ledger.
- IOC records with source links, confidence and validation state.
- Campaign and incident-tool schema.
- Weekly report rendering for structured actor, incident, evidence and IOC records linked to verified source stories.
- Episode planning, narration batches, storyboard, generic editable SVG drafts and FFmpeg invocation.

See [DATABASE_SCHEMA.md](DATABASE_SCHEMA.md) for tables, constraints, SQL examples and the current data-entry boundary.

## Next

- Gemini Developer API extraction using the configured model and local GEMINI_API_KEY environment variable; extraction is opt-in, bounded and stages candidates for human review only.
- Structured actor alias, campaign, target and tool details in the rendered report.
- Incident clustering across URLs and independent-source corroboration scoring.
- ETag/Last-Modified, persistent feed cursors, missed-window recovery and exponential retries.
- Gemini TTS, subtitles, audio mixing, polished factual illustration assets and FFprobe QA.
- Integration tests using a temporary SQLite database.
- Podcast RSS package, publishing metadata export and independent media validation.

## Not implemented

- Guaranteed automated fact-checking or automatic actor attribution.
- Fully automated structured extraction accepted without human review.
- Web UI for reviewing candidates; the current review interface is CLI-based.
- Polished final illustrations or finished voice narration.
- YouTube upload, podcast hosting or publishing monitoring.
