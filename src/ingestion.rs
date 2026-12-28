use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf}};
use uuid::Uuid;

use crate::{
    config::AppConfig,
    db::{ActorProfile, Database, EvidenceRecord, IncidentRecord, IndicatorRecord},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CandidateDraft {
    #[serde(default)]
    pub source_story_id: String,
    pub incident: IncidentDraft,
    #[serde(default)]
    pub actor: Option<ActorDraft>,
    #[serde(default)]
    pub attribution_rationale: Option<String>,
    #[serde(default)]
    pub claims: Vec<ClaimDraft>,
    #[serde(default)]
    pub indicators: Vec<IndicatorDraft>,
    #[serde(default)]
    pub analyst_notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncidentDraft {
    pub title: String,
    #[serde(default)] pub summary: Option<String>,
    #[serde(default)] pub incident_date: Option<String>,
    #[serde(default)] pub disclosed_date: Option<String>,
    #[serde(default)] pub status: Option<String>,
    #[serde(default)] pub impact_summary: Option<String>,
    #[serde(default)] pub victim_count: Option<i64>,
    #[serde(default)] pub sector: Option<String>,
    #[serde(default)] pub country: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActorDraft {
    pub canonical_name: String,
    #[serde(default)] pub description: Option<String>,
    #[serde(default)] pub motivation: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClaimDraft {
    pub claim_type: String,
    pub claim_text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndicatorDraft {
    pub indicator_type: String,
    pub value: String,
    #[serde(default)] pub context: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct QueueRecord {
    candidate_id: String,
    status: String,
    imported_at: String,
    #[serde(default)] reviewer: Option<String>,
    #[serde(default)] review_note: Option<String>,
    draft: CandidateDraft,
}

fn queue_dir(c: &AppConfig) -> PathBuf {
    PathBuf::from(&c.app.output_dir).join("review_queue")
}

fn queue_path(c: &AppConfig, id: &str) -> Result<PathBuf> {
    if id.is_empty() || !id.chars().all(|ch| ch.is_ascii_hexdigit() || ch == '-') {
        bail!("candidate ID must be a UUID");
    }
    Ok(queue_dir(c).join(format!("{id}.json")))
}

fn validate_draft(d: &CandidateDraft) -> Result<()> {
    if d.source_story_id.trim().is_empty() { bail!("source_story_id is required"); }
    if d.incident.title.trim().is_empty() { bail!("incident.title is required"); }
    if d.incident.victim_count.is_some_and(|n| n < 0) { bail!("victim_count cannot be negative"); }
    if let Some(actor) = &d.actor {
        if actor.canonical_name.trim().is_empty() { bail!("actor.canonical_name cannot be empty"); }
    }
    for claim in &d.claims {
        if claim.claim_type.trim().is_empty() || claim.claim_text.trim().is_empty() {
            bail!("every claim requires claim_type and claim_text");
        }
    }
    for ioc in &d.indicators {
        if ioc.indicator_type.trim().is_empty() || ioc.value.trim().is_empty() {
            bail!("every indicator requires indicator_type and value");
        }
    }
    Ok(())
}

pub fn import_candidate(file: &str, c: &AppConfig) -> Result<String> {
    let raw = fs::read_to_string(file).with_context(|| format!("read candidate JSON: {file}"))?;
    let draft: CandidateDraft = serde_json::from_str(&raw).context("candidate JSON does not match the ingestion schema")?;
    stage_generated_candidate(draft, c)
}

/// Stage a model-generated draft without approving it or changing source-story status.
pub fn stage_generated_candidate(draft: CandidateDraft, c: &AppConfig) -> Result<String> {
    validate_draft(&draft)?;
    let dir = queue_dir(c);
    fs::create_dir_all(&dir)?;
    for entry in fs::read_dir(&dir)? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "json") {
            let existing: QueueRecord = serde_json::from_str(&fs::read_to_string(&path)?)?;
            if existing.status == "pending_review" && existing.draft.source_story_id == draft.source_story_id {
                return Ok(existing.candidate_id);
            }
        }
    }
    let id = Uuid::new_v4().to_string();
    let record = QueueRecord {
        candidate_id: id.clone(),
        status: "pending_review".into(),
        imported_at: chrono::Utc::now().to_rfc3339(),
        reviewer: None,
        review_note: None,
        draft,
    };
    let path = dir.join(format!("{id}.json"));
    fs::write(path, serde_json::to_string_pretty(&record)?)?;
    Ok(id)
}

pub fn list_candidates(c: &AppConfig) -> Result<()> {
    let dir = queue_dir(c);
    if !dir.exists() {
        println!("No candidate review queue exists yet.");
        return Ok(());
    }
    let mut files = fs::read_dir(dir)?.filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "json")).collect::<Vec<_>>();
    files.sort();
    let mut found = false;
    for path in files {
        let record: QueueRecord = serde_json::from_str(&fs::read_to_string(&path)?)?;
        if record.status == "pending_review" {
            found = true;
            println!("Candidate: {}\nIncident: {}\nSource story: {}\nActor: {}\nClaims: {} | Indicators: {}\nStatus: {}\n---",
                record.candidate_id, record.draft.incident.title, record.draft.source_story_id,
                record.draft.actor.as_ref().map(|a| a.canonical_name.as_str()).unwrap_or("Unattributed"),
                record.draft.claims.len(), record.draft.indicators.len(), record.status);
        }
    }
    if !found { println!("No candidates awaiting review."); }
    Ok(())
}

pub fn approve_candidate(id: &str, reviewer: &str, c: &AppConfig, db: &Database) -> Result<()> {
    if reviewer.trim().is_empty() { bail!("reviewer name is required"); }
    let path = queue_path(c, id)?;
    let mut record = read_record(&path)?;
    if record.status != "pending_review" { bail!("candidate is not pending review (status: {})", record.status); }
    validate_draft(&record.draft)?;
    if !db.story_exists(&record.draft.source_story_id)? {
        bail!("source story ID does not exist in the local database; candidate remains pending");
    }

    // Stable IDs make retries idempotent if the process stops before queue status is saved.
    let incident_id = format!("incident-{id}");
    let actor_id = record.draft.actor.as_ref().map(|_| format!("actor-{id}"));
    let i = &record.draft.incident;
    db.upsert_incident(&IncidentRecord {
        id: incident_id.clone(),
        title: i.title.clone(),
        summary: i.summary.clone(),
        incident_date: i.incident_date.clone(),
        disclosed_date: i.disclosed_date.clone(),
        status: i.status.clone().unwrap_or_else(|| "reported".into()),
        impact_summary: i.impact_summary.clone(),
        victim_count: i.victim_count,
        sector: i.sector.clone(),
        country: i.country.clone(),
        confidence: "unassessed".into(),
    })?;

    if let (Some(actor), Some(actor_id)) = (&record.draft.actor, actor_id.as_deref()) {
        db.upsert_actor(&ActorProfile {
            id: actor_id.into(),
            canonical_name: actor.canonical_name.clone(),
            description: actor.description.clone(),
            motivation: actor.motivation.clone(),
            first_seen: None,
            last_seen: None,
            attribution_notes: record.draft.attribution_rationale.clone(),
        })?;
        // AI attribution remains reported, never auto-confirmed.
        db.link_incident_actor(&incident_id, actor_id, "reported", "unassessed",
            record.draft.attribution_rationale.as_deref())?;
    }
    db.link_story_incident(&record.draft.source_story_id, &incident_id, "reports", true)?;

    for (index, claim) in record.draft.claims.iter().enumerate() {
        db.add_evidence(&EvidenceRecord {
            id: format!("{id}-evidence-{index}"),
            story_id: record.draft.source_story_id.clone(),
            incident_id: Some(incident_id.clone()),
            actor_id: actor_id.clone(),
            claim_type: claim.claim_type.clone(),
            claim_text: claim.claim_text.clone(),
            assessment_status: "reported".into(),
            confidence: "unassessed".into(),
            rationale: record.draft.analyst_notes.clone(),
        }, Some(reviewer))?;
    }
    for (index, ioc) in record.draft.indicators.iter().enumerate() {
        db.add_indicator(&IndicatorRecord {
            id: format!("{id}-indicator-{index}"),
            incident_id: incident_id.clone(),
            story_id: record.draft.source_story_id.clone(),
            indicator_type: ioc.indicator_type.clone(),
            value: ioc.value.clone(),
            context: ioc.context.clone(),
            confidence: "unassessed".into(),
            validation_status: "reported".into(),
        })?;
    }

    // The story becomes report-eligible only after an explicit human approval.
    db.mark_story_verified(&record.draft.source_story_id)?;
    record.status = "approved_and_ingested".into();
    record.reviewer = Some(reviewer.to_string());
    record.review_note = Some("Human-approved; extracted claims and attribution retain reported/unassessed status.".into());
    fs::write(&path, serde_json::to_string_pretty(&record)?)?;
    println!("Approved and ingested candidate {id}. Source story marked verified by reviewer {reviewer}.");
    Ok(())
}

pub fn reject_candidate(id: &str, reviewer: &str, reason: &str, c: &AppConfig) -> Result<()> {
    if reviewer.trim().is_empty() || reason.trim().is_empty() { bail!("reviewer and rejection reason are required"); }
    let path = queue_path(c, id)?;
    let mut record = read_record(&path)?;
    if record.status != "pending_review" { bail!("candidate is not pending review (status: {})", record.status); }
    record.status = "rejected".into();
    record.reviewer = Some(reviewer.into());
    record.review_note = Some(reason.into());
    fs::write(path, serde_json::to_string_pretty(&record)?)?;
    println!("Rejected candidate {id}; no intelligence records were ingested.");
    Ok(())
}

fn read_record(path: &Path) -> Result<QueueRecord> {
    let raw = fs::read_to_string(path).with_context(|| format!("read queue record {}", path.display()))?;
    Ok(serde_json::from_str(&raw)?)
}
