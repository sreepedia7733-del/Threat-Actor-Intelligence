# Roadmap and implementation status

## Implemented in the Phase 1–6 completion branch
- Rust CLI foundation, TOML configuration, structured logging and local output directory initialization.
- Configurable RSS/Atom source list with bounded source/item collection, HTTP timeout, user agent and request pacing.
- SQLite persistence, URL-level deduplication, source provenance, status tracking and indexes.
- Deterministic extraction candidates for CVE identifiers and broad campaign/activity topics. These are leads only, not verified facts or actor attribution.
- Human-controlled review command with explicit status, actor, category and confidence fields.
- Verified-only seven-day reporting and analyst-entered actor profile index.
- Episode planning handoff based on verified report content.

## Still limited or not implemented
- Incident-level cross-URL clustering and independent-source corroboration scoring.
- Persistent per-feed cursors, ETag/Last-Modified, robust missed-window recovery and retry/backoff policy.
- Automatic extraction of actor aliases, victims, malware families, infrastructure and IOCs beyond basic CVE/topic candidates.
- Full evidence ledger with claim-level citations and review audit history.
- Dedicated verification UI and actor/campaign relationship graph.
- Fully automated reporting in a user-selected timezone.
- Video narration, animation and publishing stages remain separate future phases.

## Editorial and safety boundaries
- Extraction never verifies a story or attributes an actor.
- Only a human-issued `review --status verified` action allows a story into the weekly report.
- A repeated syndicated story is not independent corroboration.
- No MITRE ATT&CK mappings.
- No automatic YouTube publishing.
- Do not claim the project is production-ready until CI, integration tests and real-feed smoke tests pass.

CI validation is required on the pull request before this branch is merged.
