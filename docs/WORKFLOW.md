# Workflow

1. `cargo run -- collect` collects bounded RSS/Atom items and persists new records.
2. `cargo run -- verify` lists pending items. Review primary evidence, incident date, article date, victim, impact and attribution.
3. Change status in SQLite after review, for example: `UPDATE stories SET status='verified', actor='Actor', confidence='medium' WHERE id='...';`. Rejected items use `rejected`.
4. Run `profiles`, `report`, `plan-episode`, `narration --batch-size 2`, `storyboard`, `illustrations --batch-size 3`, `render`, and `validate` as separate manual steps.

Production does not automatically cascade. Publishing remains manual.
