use anyhow::Result;
use rusqlite::{params, Connection, OptionalExtension};
use std::{fs, path::Path, sync::{Arc, Mutex}};
use crate::sources::FeedItem;

#[derive(Clone)]
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn open(path: &str) -> Result<Self> {
        if let Some(parent) = Path::new(path).parent() {
            if !parent.as_os_str().is_empty() { fs::create_dir_all(parent)?; }
        }
        let connection = Connection::open(path)?;
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        Ok(Self { conn: Arc::new(Mutex::new(connection)) })
    }

    pub fn initialize(&self) -> Result<()> {
        self.conn.lock().map_err(|_| anyhow::anyhow!("database mutex poisoned"))?.execute_batch(
            "CREATE TABLE IF NOT EXISTS stories (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                url TEXT NOT NULL UNIQUE,
                source TEXT NOT NULL,
                published_at TEXT,
                summary TEXT NOT NULL,
                content_hash TEXT NOT NULL,
                status TEXT NOT NULL DEFAULT 'pending'
                    CHECK(status IN ('pending','verified','rejected','needs_review')),
                actor TEXT,
                category TEXT,
                confidence TEXT NOT NULL DEFAULT 'unassessed',
                collected_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS story_sources (
                story_id TEXT NOT NULL REFERENCES stories(id) ON DELETE CASCADE,
                url TEXT NOT NULL,
                source TEXT NOT NULL,
                PRIMARY KEY(story_id,url)
            );
            CREATE TABLE IF NOT EXISTS ai_assessments (
                story_id TEXT PRIMARY KEY REFERENCES stories(id) ON DELETE CASCADE,
                model TEXT NOT NULL,
                assessment_json TEXT NOT NULL,
                assessed_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
            );
            CREATE TABLE IF NOT EXISTS extracted_candidates (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                story_id TEXT NOT NULL REFERENCES stories(id) ON DELETE CASCADE,
                candidate_type TEXT NOT NULL,
                value TEXT NOT NULL,
                evidence TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                UNIQUE(story_id,candidate_type,value)
            );
            CREATE INDEX IF NOT EXISTS idx_stories_status ON stories(status);
            CREATE INDEX IF NOT EXISTS idx_stories_published ON stories(published_at);
            CREATE INDEX IF NOT EXISTS idx_stories_actor ON stories(actor);
            CREATE INDEX IF NOT EXISTS idx_candidates_story ON extracted_candidates(story_id);"
        )?;
        Ok(())
    }

    pub fn upsert_item(&self, item: &FeedItem) -> Result<bool> {
        let connection = self.conn.lock().map_err(|_| anyhow::anyhow!("database mutex poisoned"))?;
        let existing: Option<String> = connection.query_row(
            "SELECT id FROM stories WHERE url=?1", [&item.url], |row| row.get(0)
        ).optional()?;
        if let Some(id) = existing {
            connection.execute(
                "INSERT OR IGNORE INTO story_sources(story_id,url,source) VALUES(?1,?2,?3)",
                params![id, item.url, item.source],
            )?;
            return Ok(false);
        }
        connection.execute(
            "INSERT INTO stories
             (id,title,url,source,published_at,summary,content_hash,status,collected_at,updated_at)
             VALUES(?1,?2,?3,?4,?5,?6,?7,'pending',?8,?8)",
            params![item.id,item.title,item.url,item.source,item.published_at,item.summary,item.content_hash,item.collected_at],
        )?;
        connection.execute(
            "INSERT OR IGNORE INTO story_sources(story_id,url,source) VALUES(?1,?2,?3)",
            params![item.id,item.url,item.source],
        )?;
        Ok(true)
    }

    pub fn count_status(&self, status: &str) -> Result<i64> {
        let connection = self.conn.lock().map_err(|_| anyhow::anyhow!("database mutex poisoned"))?;
        Ok(connection.query_row("SELECT COUNT(*) FROM stories WHERE status=?1", [status], |row| row.get(0))?)
    }

    pub fn pending(&self) -> Result<Vec<(String,String,String,String)>> {
        let connection = self.conn.lock().map_err(|_| anyhow::anyhow!("database mutex poisoned"))?;
        let mut statement = connection.prepare(
            "SELECT id,title,url,source FROM stories WHERE status IN ('pending','needs_review')
             ORDER BY COALESCE(published_at,collected_at) DESC"
        )?;
        let rows = statement.query_map([], |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?)))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn set_review(&self, id: &str, status: &str, actor: Option<&str>, category: Option<&str>, confidence: &str) -> Result<bool> {
        if !matches!(status, "verified" | "rejected" | "needs_review" | "pending") {
            anyhow::bail!("invalid review status: {status}");
        }
        if !matches!(confidence, "unassessed" | "low" | "medium" | "high") {
            anyhow::bail!("invalid confidence: {confidence}");
        }
        let connection = self.conn.lock().map_err(|_| anyhow::anyhow!("database mutex poisoned"))?;
        let changed = connection.execute(
            "UPDATE stories SET status=?2,actor=?3,category=?4,confidence=?5,
             updated_at=strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE id=?1",
            params![id,status,actor,category,confidence],
        )?;
        Ok(changed == 1)
    }

    pub fn verified_week(&self) -> Result<Vec<(String,String,String,String,String)>> {
        let connection = self.conn.lock().map_err(|_| anyhow::anyhow!("database mutex poisoned"))?;
        let mut statement = connection.prepare(
            "SELECT id,title,url,source,summary FROM stories WHERE status='verified'
             AND julianday(COALESCE(published_at,collected_at)) >= julianday('now','-7 days')
             ORDER BY COALESCE(published_at,collected_at) DESC"
        )?;
        let rows = statement.query_map([], |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?,row.get(4)?)))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn actors(&self) -> Result<Vec<(String,i64)>> {
        let connection = self.conn.lock().map_err(|_| anyhow::anyhow!("database mutex poisoned"))?;
        let mut statement = connection.prepare(
            "SELECT COALESCE(actor,'Unattributed'),COUNT(*) FROM stories
             WHERE status='verified' GROUP BY actor ORDER BY COUNT(*) DESC"
        )?;
        let rows = statement.query_map([], |row| Ok((row.get(0)?,row.get(1)?)))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn stories_for_extraction(&self) -> Result<Vec<(String,String,String)>> {
        let connection = self.conn.lock().map_err(|_| anyhow::anyhow!("database mutex poisoned"))?;
        let mut statement = connection.prepare("SELECT id,title,summary FROM stories")?;
        let rows = statement.query_map([], |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?)))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn pending_for_ai(&self, limit: usize) -> Result<Vec<(String,String,String,String,String)>> {
        let connection = self.conn.lock().map_err(|_| anyhow::anyhow!("database mutex poisoned"))?;
        let mut statement = connection.prepare(
            "SELECT id,title,url,source,summary FROM stories WHERE status IN ('pending','needs_review')
             ORDER BY COALESCE(published_at,collected_at) DESC LIMIT ?1"
        )?;
        let rows = statement.query_map([limit as i64], |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?,row.get(4)?)))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn save_ai_assessment(&self, story_id: &str, model: &str, assessment_json: &str) -> Result<()> {
        let connection = self.conn.lock().map_err(|_| anyhow::anyhow!("database mutex poisoned"))?;
        connection.execute(
            "INSERT INTO ai_assessments(story_id,model,assessment_json) VALUES(?1,?2,?3)
             ON CONFLICT(story_id) DO UPDATE SET model=excluded.model, assessment_json=excluded.assessment_json, assessed_at=CURRENT_TIMESTAMP",
            params![story_id,model,assessment_json],
        )?;
        Ok(())
    }

    pub fn save_candidate(&self, story_id: &str, kind: &str, value: &str, evidence: &str) -> Result<bool> {
        let connection = self.conn.lock().map_err(|_| anyhow::anyhow!("database mutex poisoned"))?;
        let changed = connection.execute(
            "INSERT OR IGNORE INTO extracted_candidates(story_id,candidate_type,value,evidence) VALUES(?1,?2,?3,?4)",
            params![story_id,kind,value,evidence],
        )?;
        Ok(changed == 1)
    }

    pub fn candidate_count(&self) -> Result<i64> {
        let connection = self.conn.lock().map_err(|_| anyhow::anyhow!("database mutex poisoned"))?;
        Ok(connection.query_row("SELECT COUNT(*) FROM extracted_candidates", [], |row| row.get(0))?)
    }
}

#[cfg(test)]
mod tests {
    use super::Database;
    use crate::sources::FeedItem;
    use chrono::Utc;
    use uuid::Uuid;

    fn test_database() -> (Database, String) {
        let path = std::env::temp_dir().join(format!("tai-test-{}.sqlite", Uuid::new_v4()));
        let path_string = path.to_string_lossy().to_string();
        let database = Database::open(&path_string).expect("open test database");
        database.initialize().expect("initialize test database");
        (database, path_string)
    }

    #[test]
    fn persists_deduplicates_and_reviews_story() {
        let (database, path) = test_database();
        let item = FeedItem {
            id: Uuid::new_v4().to_string(),
            title: "Test advisory".into(),
            url: "https://example.test/advisory".into(),
            source: "Test Source".into(),
            published_at: Some(Utc::now().to_rfc3339()),
            summary: "A test story".into(),
            content_hash: "test-hash".into(),
            collected_at: Utc::now().to_rfc3339(),
        };
        assert!(database.upsert_item(&item).expect("insert story"));
        assert!(!database.upsert_item(&item).expect("deduplicate story"));
        assert_eq!(database.count_status("pending").expect("count pending"), 1);
        assert!(database.set_review(&item.id,"verified",Some("Test Actor"),Some("ransomware"),"medium").expect("review"));
        assert_eq!(database.count_status("verified").expect("count verified"), 1);
        assert_eq!(database.verified_week().expect("weekly verified").len(), 1);
        drop(database);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn rejects_invalid_review_values() {
        let (database, path) = test_database();
        assert!(database.set_review("missing","approved",None,None,"high").is_err());
        assert!(database.set_review("missing","verified",None,None,"certain").is_err());
        drop(database);
        let _ = std::fs::remove_file(path);
    }
}
