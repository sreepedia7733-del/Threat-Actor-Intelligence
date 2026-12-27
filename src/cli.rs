use anyhow::Result;
use clap::{Parser, Subcommand};
use crate::{config::AppConfig, db::Database, extraction, gemini, intelligence, production, report, sources};

#[derive(Parser)]
#[command(name = "tai", version, about = "Threat Actor Intelligence pipeline")]
pub struct Cli {
    #[arg(long, default_value = "config/default.toml")]
    pub config: String,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    Collect { #[arg(long, default_value_t = 3)] backfill_days: i64 },
    Extract,
    Verify,
    Analyze,
    Review {
        id: String,
        #[arg(long, value_parser = ["verified", "rejected", "needs_review", "pending"])]
        status: String,
        #[arg(long)]
        actor: Option<String>,
        #[arg(long)]
        category: Option<String>,
        #[arg(long, default_value = "unassessed", value_parser = ["unassessed", "low", "medium", "high"])]
        confidence: String,
    },
    Profiles,
    Report,
    PlanEpisode,
    Narration { #[arg(long, default_value_t = 2)] batch_size: usize },
    Storyboard,
    Illustrations { #[arg(long, default_value_t = 3)] batch_size: usize },
    Render,
    Validate,
    Resume,
    Status,
}

pub async fn dispatch(command: Command, config: AppConfig, database: Database) -> Result<()> {
    match command {
        Command::Collect { backfill_days } => {
            println!("New records: {}", sources::collect(&config, &database, backfill_days).await?);
        }
        Command::Extract => {
            println!("New extraction candidates: {}", extraction::extract_candidates(&database)?);
        }
        Command::Verify => intelligence::show_pending(&database)?,
        Command::Analyze => gemini::analyze_pending(&config, &database).await?,
        Command::Review { id, status, actor, category, confidence } => {
            if database.set_review(&id, &status, actor.as_deref(), category.as_deref(), &confidence)? {
                println!("Updated {id}: {status} (confidence: {confidence}).");
            } else {
                anyhow::bail!("story ID not found: {id}");
            }
        }
        Command::Profiles => intelligence::build_profiles(&config, &database)?,
        Command::Report => println!("{}", report::build_weekly(&config, &database)?.display()),
        Command::PlanEpisode => println!("{}", production::plan_episode(&config, &database)?.display()),
        Command::Narration { batch_size } => production::narration_batches(&config, &database, batch_size)?,
        Command::Storyboard => production::storyboard(&config, &database)?,
        Command::Illustrations { batch_size } => production::illustrations(&config, batch_size)?,
        Command::Render => production::render(&config)?,
        Command::Validate => production::validate(&config)?,
        Command::Resume => production::resume(&config, &database)?,
        Command::Status => println!(
            "DB: {}; pending: {}; needs review: {}; verified: {}; rejected: {}; extraction candidates: {}",
            config.app.database,
            database.count_status("pending")?,
            database.count_status("needs_review")?,
            database.count_status("verified")?,
            database.count_status("rejected")?,
            database.candidate_count()?
        ),
    }
    Ok(())
}
