use anyhow::{bail, Context, Result};
use serde::Deserialize;
use std::{fs, path::Path};

#[derive(Debug, Deserialize)]
pub struct AppConfig {
    pub app: App,
    pub collection: Collection,
    pub weekly: Weekly,
    pub production: Production,
    #[serde(default)]
    pub gemini: Option<Gemini>,
}
#[derive(Debug, Deserialize)]
pub struct Gemini {
    pub enabled: bool,
    pub model: String,
    pub max_stories_per_run: usize,
    pub timeout_seconds: u64,
}
#[derive(Debug, Deserialize)]
pub struct App {
    pub timezone: String,
    pub database: String,
    pub output_dir: String,
    pub user_agent: String,
}
#[derive(Debug, Deserialize)]
pub struct Collection {
    pub request_timeout_seconds: u64,
    pub max_sources_per_run: usize,
    pub max_items_per_source: usize,
    pub requests_per_minute: u64,
    pub backfill_days: i64,
}
#[derive(Debug, Deserialize)]
pub struct Weekly {
    pub report_day: String,
    pub publish_day: String,
    pub publish_time: String,
    pub minimum_documentary_minutes: u32,
    pub maximum_documentary_minutes: u32,
}
#[derive(Debug, Deserialize)]
pub struct Production {
    pub ffmpeg_binary: String,
}

impl AppConfig {
    pub fn load(path: &str) -> Result<Self> {
        let content = fs::read_to_string(path).with_context(|| format!("read config {path}"))?;
        let config: Self = toml::from_str(&content).with_context(|| format!("parse config {path}"))?;
        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<()> {
        if self.app.database.trim().is_empty() || self.app.output_dir.trim().is_empty() {
            bail!("app.database and app.output_dir must not be empty");
        }
        if self.app.user_agent.trim().is_empty() {
            bail!("app.user_agent must not be empty");
        }
        if self.collection.request_timeout_seconds == 0
            || self.collection.max_sources_per_run == 0
            || self.collection.max_items_per_source == 0
            || self.collection.requests_per_minute == 0
        {
            bail!("collection timeout, limits and request rate must be greater than zero");
        }
        if self.weekly.minimum_documentary_minutes == 0
            || self.weekly.minimum_documentary_minutes > self.weekly.maximum_documentary_minutes
        {
            bail!("weekly documentary duration range is invalid");
        }
        if let Some(gemini) = &self.gemini {
            if gemini.enabled && (gemini.model.trim().is_empty() || gemini.max_stories_per_run == 0 || gemini.timeout_seconds == 0) {
                bail!("enabled Gemini configuration requires a model, positive story limit and positive timeout");
            }
        }
        if self.production.ffmpeg_binary.trim().is_empty() {
            bail!("production.ffmpeg_binary must not be empty");
        }
        Ok(())
    }

    pub fn ensure_dirs(&self) -> Result<()> {
        for directory in [&self.app.output_dir, "data", "work"] {
            fs::create_dir_all(Path::new(directory))?;
        }
        Ok(())
    }
}
