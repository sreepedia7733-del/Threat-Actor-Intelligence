use anyhow::{bail, Result};
use rusqlite::{params, Connection, OptionalExtension};
use std::{fs, path::Path, sync::{Arc, Mutex}};
use crate::sources::FeedItem;

#[derive(Clone)]
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

#[derive(Debug, Clone)]
pub struct ActorProfile {
    pub id: String,
    pub canonical_name: String,
    pub description: Option<String>,
    pub motivation: Option<String>,
    pub first_seen: Option<String>,
    pub last_seen: Option<String>,
    pub attribution_notes: Option<String>,
}

#[derive(Debug, Clone)]
pub struct IncidentRecord {
    pub id: String,
    pub title: String,
    pub summary: Option<String>,
    pub incident_date: Option<String>,
    pub disclosed_date: Option<String>,
    pub status: String,
    pub impact_summary: Option<String>,
    pub victim_count: Option<i64>,
    pub sector: Option<String>,
    pub country: Option<String>,
    pub confidence: String,
}

#[derive(Debug, Clone)]
pub struct EvidenceRecord {
    pub id: String,
    pub story_id: String,
    pub incident_id: Option<String>,
    pub actor_id: Option<String>,
    pub claim_type: String,
    pub claim_text: String,
    pub assessment_status: String,
    pub confidence: String,
    pub rationale: Option<String>,
}

#[derive(Debug, Clone)]
pub struct IndicatorRecord {
    pub id: String,
    pub incident_id: String,
    pub story_id: String,
    pub indicator_type: String,
    pub value: String,
    pub context: Option<String>,
    pub confidence: String,
    pub validation_status: String,
}

impl Database {
    pub fn open(p: &str) -> Result<Self> {
        if let Some(d) = Path::new(p).parent() {
            if !d.as_os_str().is_empty() { fs::create_dir_all(d)?; }
        }
        let c = Connection::open(p)?;
        c.pragma_update(None, "journal_mode", "WAL")?;
        c.pragma_update(None, "foreign_keys", "ON")?;
        Ok(Self { conn: Arc::new(Mutex::new(c)) })
    }

    /// Idempotent, additive schema migration. Existing stories and source records are preserved.
    pub fn initialize(&self) -> Result<()> {
        let c = self.conn.lock().unwrap();
        c.execute_batch(
            "CREATE TABLE IF NOT EXISTS stories(
                id TEXT PRIMARY KEY, title TEXT NOT NULL, url TEXT NOT NULL UNIQUE,
                source TEXT NOT NULL, published_at TEXT, summary TEXT NOT NULL,
                content_hash TEXT NOT NULL, status TEXT NOT NULL DEFAULT 'pending',
                actor TEXT, category TEXT, confidence TEXT DEFAULT 'unassessed',
                collected_at TEXT NOT NULL, updated_at TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS story_sources(
                story_id TEXT NOT NULL REFERENCES stories(id) ON DELETE CASCADE,
                url TEXT NOT NULL, source TEXT NOT NULL, PRIMARY KEY(story_id,url)
             );
             CREATE INDEX IF NOT EXISTS idx_stories_status ON stories(status);

             CREATE TABLE IF NOT EXISTS schema_migrations(
                version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
             );

             CREATE TABLE IF NOT EXISTS threat_actors(
                id TEXT PRIMARY KEY, canonical_name TEXT NOT NULL UNIQUE,
                description TEXT, motivation TEXT, first_seen TEXT, last_seen TEXT,
                attribution_notes TEXT, created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
             );
             CREATE TABLE IF NOT EXISTS actor_aliases(
                actor_id TEXT NOT NULL REFERENCES threat_actors(id) ON DELETE CASCADE,
                alias TEXT NOT NULL, source_story_id TEXT REFERENCES stories(id),
                confidence TEXT NOT NULL DEFAULT 'unassessed',
                notes TEXT, PRIMARY KEY(actor_id,alias)
             );
             CREATE TABLE IF NOT EXISTS incidents(
                id TEXT PRIMARY KEY, title TEXT NOT NULL, summary TEXT,
                incident_date TEXT, disclosed_date TEXT,
                status TEXT NOT NULL DEFAULT 'reported',
                impact_summary TEXT, victim_count INTEGER,
                sector TEXT, country TEXT,
                confidence TEXT NOT NULL DEFAULT 'unassessed',
                created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                CHECK(victim_count IS NULL OR victim_count >= 0),
                CHECK(confidence IN ('high','medium','low','unassessed'))
             );
             CREATE TABLE IF NOT EXISTS incident_actors(
                incident_id TEXT NOT NULL REFERENCES incidents(id) ON DELETE CASCADE,
                actor_id TEXT NOT NULL REFERENCES threat_actors(id) ON DELETE CASCADE,
                attribution_status TEXT NOT NULL DEFAULT 'unattributed',
                confidence TEXT NOT NULL DEFAULT 'unassessed',
                rationale TEXT,
                PRIMARY KEY(incident_id,actor_id),
                CHECK(attribution_status IN ('confirmed','reported','suspected','disputed','unattributed')),
                CHECK(confidence IN ('high','medium','low','unassessed'))
             );
             CREATE TABLE IF NOT EXISTS incident_sources(
                incident_id TEXT NOT NULL REFERENCES incidents(id) ON DELETE CASCADE,
                story_id TEXT NOT NULL REFERENCES stories(id) ON DELETE CASCADE,
                relationship TEXT NOT NULL DEFAULT 'reports',
                is_primary INTEGER NOT NULL DEFAULT 0 CHECK(is_primary IN (0,1)),
                PRIMARY KEY(incident_id,story_id)
             );
             CREATE TABLE IF NOT EXISTS incident_targets(
                id TEXT PRIMARY KEY, incident_id TEXT NOT NULL REFERENCES incidents(id) ON DELETE CASCADE,
                organization TEXT, sector TEXT, country TEXT,
                impact_description TEXT, victim_count INTEGER,
                CHECK(victim_count IS NULL OR victim_count >= 0)
             );
             CREATE TABLE IF NOT EXISTS campaigns(
                id TEXT PRIMARY KEY, name TEXT NOT NULL UNIQUE, summary TEXT,
                first_seen TEXT, last_seen TEXT, status TEXT NOT NULL DEFAULT 'reported'
             );
             CREATE TABLE IF NOT EXISTS campaign_actors(
                campaign_id TEXT NOT NULL REFERENCES campaigns(id) ON DELETE CASCADE,
                actor_id TEXT NOT NULL REFERENCES threat_actors(id) ON DELETE CASCADE,
                relationship TEXT NOT NULL DEFAULT 'attributed',
                confidence TEXT NOT NULL DEFAULT 'unassessed',
                PRIMARY KEY(campaign_id,actor_id)
             );
             CREATE TABLE IF NOT EXISTS campaign_incidents(
                campaign_id TEXT NOT NULL REFERENCES campaigns(id) ON DELETE CASCADE,
                incident_id TEXT NOT NULL REFERENCES incidents(id) ON DELETE CASCADE,
                PRIMARY KEY(campaign_id,incident_id)
             );
             CREATE TABLE IF NOT EXISTS evidence(
                id TEXT PRIMARY KEY,
                story_id TEXT NOT NULL REFERENCES stories(id) ON DELETE CASCADE,
                incident_id TEXT REFERENCES incidents(id) ON DELETE CASCADE,
                actor_id TEXT REFERENCES threat_actors(id) ON DELETE CASCADE,
                claim_type TEXT NOT NULL, claim_text TEXT NOT NULL,
                assessment_status TEXT NOT NULL DEFAULT 'unassessed',
                confidence TEXT NOT NULL DEFAULT 'unassessed',
                rationale TEXT, reviewer TEXT, reviewed_at TEXT,
                created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                CHECK(assessment_status IN ('confirmed','reported','assessed','disputed','unverified','unassessed')),
                CHECK(confidence IN ('high','medium','low','unassessed'))
             );
             CREATE INDEX IF NOT EXISTS idx_evidence_incident ON evidence(incident_id);
             CREATE INDEX IF NOT EXISTS idx_evidence_actor ON evidence(actor_id);
             CREATE TABLE IF NOT EXISTS indicators(
                id TEXT PRIMARY KEY,
                incident_id TEXT NOT NULL REFERENCES incidents(id) ON DELETE CASCADE,
                story_id TEXT NOT NULL REFERENCES stories(id) ON DELETE CASCADE,
                indicator_type TEXT NOT NULL, value TEXT NOT NULL,
                context TEXT, first_seen TEXT, last_seen TEXT,
                confidence TEXT NOT NULL DEFAULT 'unassessed',
                validation_status TEXT NOT NULL DEFAULT 'reported',
                created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                UNIQUE(incident_id,indicator_type,value),
                CHECK(confidence IN ('high','medium','low','unassessed')),
                CHECK(validation_status IN ('validated','reported','false_positive','unverified'))
             );
             CREATE TABLE IF NOT EXISTS incident_tools(
                incident_id TEXT NOT NULL REFERENCES incidents(id) ON DELETE CASCADE,
                tool_name TEXT NOT NULL, tool_type TEXT NOT NULL DEFAULT 'unknown',
                source_story_id TEXT REFERENCES stories(id),
                confidence TEXT NOT NULL DEFAULT 'unassessed',
                notes TEXT, PRIMARY KEY(incident_id,tool_name)
             );
             CREATE INDEX IF NOT EXISTS idx_incidents_date ON incidents(incident_date);
             CREATE INDEX IF NOT EXISTS idx_incident_sources_story ON incident_sources(story_id);

             INSERT OR IGNORE INTO schema_migrations(version) VALUES(1);"
        )?;
        Ok(())
    }

    pub fn upsert_item(&self, x: &FeedItem) -> Result<bool> {
        let c = self.conn.lock().unwrap();
        let old: Option<String> = c.query_row(
            "SELECT id FROM stories WHERE url=?1", [&x.url], |r| r.get(0)
        ).optional()?;
        if let Some(id) = old {
            c.execute("INSERT OR IGNORE INTO story_sources VALUES(?1,?2,?3)",
                params![id, x.url, x.source])?;
            return Ok(false);
        }
        c.execute(
            "INSERT INTO stories(id,title,url,source,published_at,summary,content_hash,status,collected_at,updated_at)
             VALUES(?1,?2,?3,?4,?5,?6,?7,'pending',?8,?8)",
            params![x.id,x.title,x.url,x.source,x.published_at,x.summary,x.content_hash,x.collected_at]
        )?;
        c.execute("INSERT OR IGNORE INTO story_sources VALUES(?1,?2,?3)",
            params![x.id,x.url,x.source])?;
        Ok(true)
    }

    pub fn count_status(&self, s: &str) -> Result<i64> {
        Ok(self.conn.lock().unwrap().query_row(
            "SELECT COUNT(*) FROM stories WHERE status=?1", [s], |r| r.get(0)
        )?)
    }

    pub fn pending(&self) -> Result<Vec<(String,String,String,String)>> {
        let c = self.conn.lock().unwrap();
        let mut q = c.prepare("SELECT id,title,url,source FROM stories WHERE status='pending' ORDER BY published_at DESC")?;
        let rows = q.query_map([], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    pub fn verified_week(&self) -> Result<Vec<(String,String,String,String,String)>> {
        let c = self.conn.lock().unwrap();
        let mut q = c.prepare(
            "SELECT id,title,url,source,summary FROM stories
             WHERE status='verified' AND COALESCE(published_at,collected_at)>=datetime('now','-7 days')
             ORDER BY published_at DESC"
        )?;
        let rows = q.query_map([], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    pub fn actors(&self) -> Result<Vec<(String,i64)>> {
        let c = self.conn.lock().unwrap();
        let mut q = c.prepare(
            "SELECT COALESCE(actor,'Unattributed'),COUNT(*) FROM stories
             WHERE status='verified' GROUP BY actor"
        )?;
        let rows = q.query_map([], |r| Ok((r.get(0)?,r.get(1)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }


    /// Pending stories with the original source metadata needed for AI extraction.
    pub fn pending_for_extraction(&self, limit: i64) -> Result<Vec<(String,String,String,String,Option<String>,String)>> {
        let c = self.conn.lock().unwrap();
        let mut q = c.prepare(
            "SELECT id,title,url,source,published_at,summary FROM stories
             WHERE status='pending' ORDER BY COALESCE(published_at,collected_at) DESC LIMIT ?1"
        )?;
        let rows = q.query_map([limit.max(1)], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    pub fn story_exists(&self, story_id: &str) -> Result<bool> {
        let c = self.conn.lock().unwrap();
        Ok(c.query_row("SELECT EXISTS(SELECT 1 FROM stories WHERE id=?1)", [story_id], |r| r.get(0))?)
    }

    /// Mark a source story verified only after the reviewer explicitly approves its candidate.
    pub fn mark_story_verified(&self, story_id: &str) -> Result<()> {
        let changed = self.conn.lock().unwrap().execute(
            "UPDATE stories SET status='verified',confidence='unassessed',updated_at=CURRENT_TIMESTAMP WHERE id=?1",
            [story_id]
        )?;
        if changed != 1 { bail!("source story not found: {story_id}"); }
        Ok(())
    }

    pub fn upsert_actor(&self, a: &ActorProfile) -> Result<()> {
        self.conn.lock().unwrap().execute(
            "INSERT INTO threat_actors(id,canonical_name,description,motivation,first_seen,last_seen,attribution_notes)
             VALUES(?1,?2,?3,?4,?5,?6,?7)
             ON CONFLICT(id) DO UPDATE SET canonical_name=excluded.canonical_name,
             description=excluded.description,motivation=excluded.motivation,
             first_seen=excluded.first_seen,last_seen=excluded.last_seen,
             attribution_notes=excluded.attribution_notes,updated_at=CURRENT_TIMESTAMP",
            params![a.id,a.canonical_name,a.description,a.motivation,a.first_seen,a.last_seen,a.attribution_notes]
        )?;
        Ok(())
    }

    pub fn add_actor_alias(&self, actor_id: &str, alias: &str, source_story_id: Option<&str>, confidence: &str, notes: Option<&str>) -> Result<()> {
        validate_confidence(confidence)?;
        self.conn.lock().unwrap().execute(
            "INSERT INTO actor_aliases(actor_id,alias,source_story_id,confidence,notes)
             VALUES(?1,?2,?3,?4,?5)
             ON CONFLICT(actor_id,alias) DO UPDATE SET source_story_id=excluded.source_story_id,
             confidence=excluded.confidence,notes=excluded.notes",
            params![actor_id,alias,source_story_id,confidence,notes]
        )?;
        Ok(())
    }

    pub fn upsert_incident(&self, i: &IncidentRecord) -> Result<()> {
        validate_confidence(&i.confidence)?;
        if i.victim_count.is_some_and(|n| n < 0) { bail!("victim_count cannot be negative"); }
        self.conn.lock().unwrap().execute(
            "INSERT INTO incidents(id,title,summary,incident_date,disclosed_date,status,impact_summary,victim_count,sector,country,confidence)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)
             ON CONFLICT(id) DO UPDATE SET title=excluded.title,summary=excluded.summary,
             incident_date=excluded.incident_date,disclosed_date=excluded.disclosed_date,
             status=excluded.status,impact_summary=excluded.impact_summary,
             victim_count=excluded.victim_count,sector=excluded.sector,country=excluded.country,
             confidence=excluded.confidence,updated_at=CURRENT_TIMESTAMP",
            params![i.id,i.title,i.summary,i.incident_date,i.disclosed_date,i.status,i.impact_summary,i.victim_count,i.sector,i.country,i.confidence]
        )?;
        Ok(())
    }

    pub fn link_incident_actor(&self, incident_id: &str, actor_id: &str, attribution_status: &str, confidence: &str, rationale: Option<&str>) -> Result<()> {
        if !["confirmed","reported","suspected","disputed","unattributed"].contains(&attribution_status) {
            bail!("invalid attribution_status");
        }
        validate_confidence(confidence)?;
        self.conn.lock().unwrap().execute(
            "INSERT INTO incident_actors(incident_id,actor_id,attribution_status,confidence,rationale)
             VALUES(?1,?2,?3,?4,?5)
             ON CONFLICT(incident_id,actor_id) DO UPDATE SET attribution_status=excluded.attribution_status,
             confidence=excluded.confidence,rationale=excluded.rationale",
            params![incident_id,actor_id,attribution_status,confidence,rationale]
        )?;
        Ok(())
    }

    pub fn link_story_incident(&self, story_id: &str, incident_id: &str, relationship: &str, is_primary: bool) -> Result<()> {
        self.conn.lock().unwrap().execute(
            "INSERT INTO incident_sources(incident_id,story_id,relationship,is_primary)
             VALUES(?1,?2,?3,?4)
             ON CONFLICT(incident_id,story_id) DO UPDATE SET relationship=excluded.relationship,is_primary=excluded.is_primary",
            params![incident_id,story_id,relationship,is_primary as i64]
        )?;
        Ok(())
    }

    pub fn add_evidence(&self, e: &EvidenceRecord, reviewer: Option<&str>) -> Result<()> {
        validate_confidence(&e.confidence)?;
        if !["confirmed","reported","assessed","disputed","unverified","unassessed"].contains(&e.assessment_status.as_str()) {
            bail!("invalid evidence assessment_status");
        }
        self.conn.lock().unwrap().execute(
            "INSERT INTO evidence(id,story_id,incident_id,actor_id,claim_type,claim_text,assessment_status,confidence,rationale,reviewer,reviewed_at)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,CASE WHEN ?10 IS NULL THEN NULL ELSE CURRENT_TIMESTAMP END)
             ON CONFLICT(id) DO UPDATE SET story_id=excluded.story_id,incident_id=excluded.incident_id,
             actor_id=excluded.actor_id,claim_type=excluded.claim_type,claim_text=excluded.claim_text,
             assessment_status=excluded.assessment_status,confidence=excluded.confidence,
             rationale=excluded.rationale,reviewer=excluded.reviewer,reviewed_at=excluded.reviewed_at",
            params![e.id,e.story_id,e.incident_id,e.actor_id,e.claim_type,e.claim_text,e.assessment_status,e.confidence,e.rationale,reviewer]
        )?;
        Ok(())
    }

    pub fn add_indicator(&self, i: &IndicatorRecord) -> Result<()> {
        validate_confidence(&i.confidence)?;
        if !["validated","reported","false_positive","unverified"].contains(&i.validation_status.as_str()) {
            bail!("invalid indicator validation_status");
        }
        self.conn.lock().unwrap().execute(
            "INSERT INTO indicators(id,incident_id,story_id,indicator_type,value,context,confidence,validation_status)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8)
             ON CONFLICT(incident_id,indicator_type,value) DO UPDATE SET context=excluded.context,
             confidence=excluded.confidence,validation_status=excluded.validation_status",
            params![i.id,i.incident_id,i.story_id,i.indicator_type,i.value,i.context,i.confidence,i.validation_status]
        )?;
        Ok(())
    }

    pub fn structured_incidents(&self) -> Result<Vec<(String,String,Option<String>,Option<String>,Option<String>,Option<String>,Option<i64>,Option<String>,Option<String>,String)>> {
        let c = self.conn.lock().unwrap();
        let mut q = c.prepare(
            "SELECT DISTINCT i.id,i.title,i.incident_date,i.summary,i.impact_summary,i.sector,i.victim_count,i.country,i.status,i.confidence
             FROM incidents i JOIN incident_sources x ON x.incident_id=i.id
             JOIN stories s ON s.id=x.story_id
             WHERE s.status='verified' AND COALESCE(s.published_at,s.collected_at)>=datetime('now','-7 days')
             ORDER BY i.incident_date DESC"
        )?;
        let rows = q.query_map([], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?,r.get(7)?,r.get(8)?,r.get(9)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    pub fn structured_actors(&self) -> Result<Vec<(String,String,Option<String>,Option<String>,String,String,Option<String>)>> {
        let c = self.conn.lock().unwrap();
        let mut q = c.prepare(
            "SELECT DISTINCT a.id,a.canonical_name,a.description,a.motivation,ia.attribution_status,ia.confidence,ia.rationale
             FROM threat_actors a JOIN incident_actors ia ON ia.actor_id=a.id
             JOIN incidents i ON i.id=ia.incident_id
             JOIN incident_sources x ON x.incident_id=i.id
             JOIN stories s ON s.id=x.story_id
             WHERE s.status='verified' AND COALESCE(s.published_at,s.collected_at)>=datetime('now','-7 days')
             ORDER BY a.canonical_name"
        )?;
        let rows = q.query_map([], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    pub fn evidence_for_incident(&self, incident_id: &str) -> Result<Vec<(String,String,String,String,Option<String>)>> {
        let c = self.conn.lock().unwrap();
        let mut q = c.prepare(
            "SELECT e.claim_type,e.claim_text,e.assessment_status,e.confidence,s.url
             FROM evidence e JOIN stories s ON s.id=e.story_id
             WHERE e.incident_id=?1 AND s.status='verified' ORDER BY e.created_at"
        )?;
        let rows = q.query_map([incident_id], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    pub fn indicators_for_incident(&self, incident_id: &str) -> Result<Vec<(String,String,Option<String>,String,String)>> {
        let c = self.conn.lock().unwrap();
        let mut q = c.prepare(
            "SELECT i.indicator_type,i.value,i.context,i.confidence,i.validation_status
             FROM indicators i JOIN stories s ON s.id=i.story_id
             WHERE i.incident_id=?1 AND s.status='verified' ORDER BY i.indicator_type,i.value"
        )?;
        let rows = q.query_map([incident_id], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }
}

fn validate_confidence(value: &str) -> Result<()> {
    if !["high","medium","low","unassessed"].contains(&value) {
        bail!("confidence must be high, medium, low or unassessed");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn initializes_additive_schema_and_is_idempotent() {
        let db = Database::open(":memory:").unwrap();
        db.initialize().unwrap();
        db.initialize().unwrap();
        let c = db.conn.lock().unwrap();
        let count: i64 = c.query_row("SELECT COUNT(*) FROM schema_migrations WHERE version=1", [], |r| r.get(0)).unwrap();
        assert_eq!(count, 1);
    }

    #[test]
    fn stores_structured_actor_and_incident_records() {
        let db = Database::open(":memory:").unwrap();
        db.initialize().unwrap();
        db.upsert_actor(&ActorProfile {
            id: "actor-1".into(), canonical_name: "Example Actor".into(),
            description: Some("Test profile".into()), motivation: None,
            first_seen: None, last_seen: None, attribution_notes: None,
        }).unwrap();
        db.upsert_incident(&IncidentRecord {
            id: "incident-1".into(), title: "Example incident".into(),
            summary: None, incident_date: None, disclosed_date: None,
            status: "reported".into(), impact_summary: None, victim_count: None,
            sector: None, country: None, confidence: "unassessed".into(),
        }).unwrap();
        db.link_incident_actor("incident-1", "actor-1", "suspected", "low", Some("Test rationale")).unwrap();
        db.link_incident_actor("incident-1", "actor-1", "confirmed", "high", Some("Reviewed evidence")).unwrap();
    }
}
