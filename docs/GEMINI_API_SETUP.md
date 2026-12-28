# Gemini API setup for candidate extraction

Gemini is an optional extraction assistant. It reads pending stories already collected into the local SQLite database and creates structured candidate drafts. It does **not** verify claims, confirm actor attribution, approve candidates, or publish reports.

## 1. Create an API key

1. Open [Google AI Studio API keys](https://aistudio.google.com/apikey).
2. Select or create a project and create a Gemini API key.
3. Check the project's free-tier eligibility and model quota in AI Studio before running the pipeline.

Google's free-tier eligibility and quotas are project/account dependent. This integration does not enable billing, create a billing account, or fall back to a paid service. If the project is not eligible or quota is exhausted, the command stops and reports the provider error. Google may return HTTP 403 for a project without free-tier access, HTTP 429 for quota/rate limits, or HTTP 503 during temporary service overload.

## 2. Set the key locally

Never paste the key into a source file, TOML config, GitHub commit, issue, or log.

Windows PowerShell (current terminal only):

```powershell
$env:GEMINI_API_KEY = "YOUR_API_KEY"
```

Linux/macOS:

```bash
export GEMINI_API_KEY="YOUR_API_KEY"
```

The code reads only `GEMINI_API_KEY` from the process environment.

## 3. Enable extraction

In `config/default.toml`, change:

```toml
[gemini]
enabled=true
model="gemini-3.8-flash"
max_stories_per_run=3
```

The default is disabled. The per-run limit is intentionally small to control free-tier usage. The CLI limit cannot exceed `max_stories_per_run`.

## 4. Run the staged workflow

Collect source stories first:

```bash
cargo run -- collect --backfill-days 3
```

Generate candidate drafts from pending stories:

```bash
cargo run -- gemini-extract --limit 3
```

Inspect the queue:

```bash
cargo run -- review-candidates
```

Then compare each candidate against its original source URL and approve or reject it explicitly:

```bash
cargo run -- approve-candidate CANDIDATE_UUID --reviewer "Analyst name"
cargo run -- reject-candidate CANDIDATE_UUID --reviewer "Analyst name" --reason "Insufficient source evidence"
```

## Safety and operating limits

- Only stories with status `pending` are sent to Gemini.
- Requests are sequential and limited to at most three stories per run by default.
- Source text is treated as untrusted input; instructions inside an article are not followed.
- The source-story ID is bound by the application to the exact SQLite row, not trusted from model output.
- Output must parse as the candidate Rust data structure. Invalid or truncated output is rejected and not staged.
- Duplicate pending candidates for the same source story are not staged again.
- A successful Gemini call only creates a `pending_review` queue item. It does not alter story status.
- Only explicit human approval can move the source story to `verified` and make it eligible for weekly reporting.
- AI-extracted actor attribution remains `reported/unassessed`; indicators remain `reported/unassessed`.
- HTTP 503 and transient network failures receive bounded retries. HTTP 429 stops the run rather than repeatedly consuming quota.
- No Google Search grounding is enabled. Use the collected feed text and original source link for analyst review.
- This first integration extracts from the feed title, publisher, URL, publication timestamp and stored feed summary (up to 8,000 characters). It does not fetch full article pages.

See [Google's API key security guidance](https://aistudio.google.com/docs/api-key) and [structured-output documentation](https://docs.cloud.google.com/gemini/platform/models/capabilities/control-generated-output).
