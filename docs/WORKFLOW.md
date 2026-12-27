# Workflow

1. Configure sources in `config/sources.toml` and limits in `config/default.toml`.
2. Run `cargo run -- collect --backfill-days 3`; newly discovered items are persisted as pending.
3. Run `cargo run -- extract` to create deterministic CVE and topic candidates. Candidates are investigative leads only.
4. Run `cargo run -- verify` to list pending stories and inspect the source evidence.
5. Record the human decision with `cargo run -- review STORY_ID --status verified --actor "Actor name" --category ransomware --confidence medium`. Use `rejected` or `needs_review` when appropriate. Do not assign an actor unless evidence supports it.
6. Run `cargo run -- profiles` and `cargo run -- report`. Reports include only human-verified stories from the previous seven days.
7. Run the manually controlled production steps: `plan-episode`, `narration`, `storyboard`, `illustrations`, `render`, `validate`.

The collector and candidate extractor do not verify claims. Keep publication date separate from incident date in editorial notes. The current schema tracks source URL and publication date but does not yet provide claim-level evidence records or incident-level clustering. Production does not automatically cascade; publishing remains manual.
