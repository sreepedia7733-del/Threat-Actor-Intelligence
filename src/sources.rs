use anyhow::{bail, Context, Result};
use chrono::{DateTime, Utc};
use feed_rs::parser;
use reqwest::Client;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{fs, time::Duration};
use uuid::Uuid;
use crate::{config::AppConfig, db::Database};

#[derive(Deserialize)]
struct SourceFile {
    source: Vec<Source>,
}
#[derive(Deserialize)]
struct Source {
    name: String,
    url: String,
    enabled: bool,
}

pub struct FeedItem {
    pub id: String,
    pub title: String,
    pub url: String,
    pub source: String,
    pub published_at: Option<String>,
    pub summary: String,
    pub content_hash: String,
    pub collected_at: String,
}

pub async fn collect(config: &AppConfig, database: &Database, days: i64) -> Result<usize> {
    config.ensure_dirs()?;
    let source_file: SourceFile = toml::from_str(
        &fs::read_to_string("config/sources.toml").context("missing config/sources.toml")?
    )?;
    let sources = source_file.source.into_iter().filter(|source| source.enabled)
        .take(config.collection.max_sources_per_run).collect::<Vec<_>>();
    if sources.is_empty() {
        bail!("no enabled feed sources found in config/sources.toml");
    }

    let client = Client::builder()
        .timeout(Duration::from_secs(config.collection.request_timeout_seconds))
        .user_agent(&config.app.user_agent)
        .build()?;
    let backfill_days = days.max(1);
    let delay = Duration::from_millis((60_000 / config.collection.requests_per_minute.max(1)).max(1));
    let mut saved = 0;
    let mut successful_feeds = 0;

    for source in sources {
        let mut response = None;
        for attempt in 0..3 {
            match client.get(&source.url).send().await {
                Ok(result) if result.status().is_success() => {
                    response = Some(result);
                    break;
                }
                Ok(result) => {
                    tracing::warn!(source=%source.name, status=%result.status(), attempt=attempt + 1, "feed request failed");
                }
                Err(error) => {
                    tracing::warn!(source=%source.name, error=%error, attempt=attempt + 1, "feed request failed");
                }
            }
            if attempt < 2 {
                tokio::time::sleep(Duration::from_millis(500 * (1_u64 << attempt))).await;
            }
        }
        tokio::time::sleep(delay).await;
        let Some(response) = response else { continue };
        let body = match response.text().await {
            Ok(body) => body,
            Err(error) => {
                tracing::warn!(source=%source.name, error=%error, "could not read feed body");
                continue;
            }
        };
        let feed = match parser::parse(body.as_bytes()) {
            Ok(feed) => feed,
            Err(error) => {
                tracing::warn!(source=%source.name, error=%error, "feed parse failed");
                continue;
            }
        };
        successful_feeds += 1;

        for entry in feed.entries.into_iter().take(config.collection.max_items_per_source) {
            let Some(link) = entry.links.iter()
                .find(|link| link.rel.as_deref().unwrap_or("alternate") == "alternate")
                .or_else(|| entry.links.first())
            else {
                continue;
            };
            let url = link.href.clone();
            let title = entry.title.map(|value| value.content)
                .unwrap_or_else(|| "Untitled item".to_string());
            let summary = entry.summary.map(|value| value.content)
                .or_else(|| entry.content.and_then(|value| value.body))
                .unwrap_or_default();
            let published = entry.published.or(entry.updated).map(|value| value.to_rfc3339());
            if let Some(timestamp) = &published {
                if let Ok(parsed) = DateTime::parse_from_rfc3339(timestamp) {
                    if parsed.with_timezone(&Utc) < Utc::now() - chrono::Duration::days(backfill_days) {
                        continue;
                    }
                }
            }
            let digest_input = format!("{title}\n{summary}");
            let content_hash = hex::encode(Sha256::digest(digest_input.as_bytes()));
            let item = FeedItem {
                id: Uuid::new_v4().to_string(),
                title,
                url,
                source: source.name.clone(),
                published_at: published,
                summary: summary.chars().take(4_000).collect(),
                content_hash,
                collected_at: Utc::now().to_rfc3339(),
            };
            if database.upsert_item(&item)? {
                saved += 1;
            }
        }
    }

    if successful_feeds == 0 {
        bail!("all configured feeds failed to download or parse; no collection run was completed");
    }
    tracing::info!(successful_feeds, saved, "feed collection completed");
    Ok(saved)
}
