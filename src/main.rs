mod cli; mod config; mod db; mod sources; mod intelligence; mod report; mod production; mod ingestion; mod gemini;
use anyhow::Result; use clap::Parser; use tracing_subscriber::EnvFilter;
#[tokio::main]
async fn main()->Result<()> { tracing_subscriber::fmt().with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_|EnvFilter::new("info"))).init(); let args=cli::Cli::parse(); let cfg=config::AppConfig::load(&args.config)?; let db=db::Database::open(&cfg.app.database)?; db.initialize()?; cli::dispatch(args.command,cfg,db).await }
