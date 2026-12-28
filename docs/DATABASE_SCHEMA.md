# Structured intelligence database

## Purpose

Schema version 1 adds structured threat actor, incident, attribution, evidence, target, campaign, tool and IOC records to the existing SQLite database. The migration is additive and idempotent: existing `stories` and `story_sources` are retained. Do not delete or recreate the database to apply it; `Database::initialize()` runs the migration on application startup.

## Data model

| Table | Purpose |
|---|---|
| `stories` | Collected source records; existing workflow and verification status remain authoritative. |
| `story_sources` | Source provenance and duplicate-source tracking. |
| `threat_actors` | Canonical actor profile, behaviour/description, motivation, observed date range and attribution notes. |
| `actor_aliases` | Source-linked aliases; aliases must not be merged without evidence. |
| `incidents` | Incident narrative, incident/disclosure dates, status, impact, victim count, sector, country and confidence. |
| `incident_actors` | Many-to-many actor/incident relationship with attribution status, confidence and rationale. |
| `incident_sources` | Links incidents to source stories and identifies primary reporting. |
| `incident_targets` | Organization, sector, country and impact details for individual targets. |
| `campaigns` | Campaign-level name, summary, time range and status. |
| `campaign_actors` | Actor relationships to campaigns, including confidence. |
| `campaign_incidents` | Incidents grouped under a campaign. |
| `evidence` | Claim-level evidence linked to a source story and optionally to an incident and actor. Stores claim type/text, assessment state, confidence, rationale and reviewer timestamps. |
| `indicators` | IOCs linked to an incident and source, with context, confidence and validation state. |
| `incident_tools` | Malware, tools and utilities explicitly reported in an incident, with source and confidence. |
| `schema_migrations` | Applied schema version tracking. |

## Editorial and database rules

- A source story must remain `pending` until a human has reviewed its evidence. Only stories with `status='verified'` are eligible for the weekly report.
- An actor-to-incident link is not proof of attribution. Use `reported`, `suspected` or `disputed` unless the source evidence justifies `confirmed`.
- Confidence values are `high`, `medium`, `low` or `unassessed`. Confidence must reflect evidence quality, not how often a claim is repeated.
- Evidence assessment values are `confirmed`, `reported`, `assessed`, `disputed`, `unverified` or `unassessed`.
- IOC validation values are `validated`, `reported`, `false_positive` or `unverified`. A published report includes only indicators tied to verified source stories; it still displays their validation state.
- Keep incident date separate from disclosure/publication date.
- Store unknown values as SQL `NULL`; do not fill gaps with guesses.
- Do not store MITRE ATT&CK mappings in this project.

## Example data-entry SQL

Run these statements against the configured SQLite database only after replacing every example value with source-backed information. The source story must already exist and be human-verified.

```sql
-- Replace with an existing stories.id whose status is 'verified'.
SELECT id, title, url, status FROM stories WHERE id = 'VERIFIED_STORY_ID';

INSERT INTO threat_actors
(id, canonical_name, description, motivation, attribution_notes)
VALUES
('actor-example', 'Example actor name', 'Source-backed behaviour summary',
 'Motivation only when established by sources', 'Attribution caveats and source basis');

INSERT INTO incidents
(id, title, summary, incident_date, disclosed_date, status,
 impact_summary, victim_count, sector, country, confidence)
VALUES
('incident-example', 'Incident title', 'Verified incident summary',
 '2026-01-10', '2026-01-12', 'reported', 'Confirmed impact only',
 NULL, 'Sector if established', 'Country if established', 'medium');

INSERT INTO incident_sources(incident_id, story_id, relationship, is_primary)
VALUES ('incident-example', 'VERIFIED_STORY_ID', 'primary reporting', 1);

INSERT INTO incident_actors
(incident_id, actor_id, attribution_status, confidence, rationale)
VALUES
('incident-example', 'actor-example', 'reported', 'medium',
 'Explain exactly what the source supports and what remains uncertain.');

INSERT INTO evidence
(id, story_id, incident_id, actor_id, claim_type, claim_text,
 assessment_status, confidence, rationale, reviewer, reviewed_at)
VALUES
('evidence-example', 'VERIFIED_STORY_ID', 'incident-example', 'actor-example',
 'attribution', 'A concise, source-backed claim', 'reported', 'medium',
 'Why this assessment is justified; note contrary evidence.',
 'human-reviewer', CURRENT_TIMESTAMP);

-- Add an IOC only when it is explicitly published by a reliable source.
INSERT INTO indicators
(id, incident_id, story_id, indicator_type, value, context, confidence, validation_status)
VALUES
('ioc-example', 'incident-example', 'VERIFIED_STORY_ID',
 'domain', 'example.invalid', 'Context from the cited source', 'low', 'reported');
```

The example IOC uses the reserved `.invalid` domain and is not a real indicator. Do not copy example values into production records.

## Current implementation boundary

The Rust database layer exposes typed write methods for actor profiles, aliases, incidents, actor attribution, source links, claim evidence and indicators. The weekly report reads structured actors, incidents, evidence and IOCs, but only when they are linked to human-verified stories in the current seven-day window.

A CLI JSON candidate queue is available: `import-candidates` stages Gemini-produced JSON, `review-candidates` lists pending records, and `approve-candidate` or `reject-candidate` records the human decision. Approval writes actor, incident, claim-evidence and IOC rows linked to the existing source story; only then is that story marked verified. AI-extracted attribution and IOCs remain in reported/unassessed states. The review queue is local under the configured output directory and is not committed to Git. A browser-based review editor and direct Gemini API integration remain future work.
