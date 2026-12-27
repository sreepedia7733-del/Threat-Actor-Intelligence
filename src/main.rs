mod cli;
mod config;
mod db;
mod sources;
mod intelligence;
mod extraction;
mod report;
mod production;
mod gemini;

use anyhow::Result;
use clap::Parser;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .init();
    let args = cli::Cli::parse();
    let config = config::AppConfig::load(&args.config)?;
    config.ensure_dirs()?;
    let database = db::Database::open(&config.app.database)?;
    database.initialize()?;
    cli::dispatch(args.command, config, database).await
}
