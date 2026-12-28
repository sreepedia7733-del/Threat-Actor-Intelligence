use anyhow::{Context,Result};
use serde::Deserialize;
use std::{fs,path::Path};
#[derive(Debug,Deserialize)] pub struct AppConfig{pub app:App,pub collection:Collection,pub weekly:Weekly,pub production:Production,#[serde(default)]pub gemini:GeminiConfig}
#[derive(Debug,Deserialize)] pub struct App{pub timezone:String,pub database:String,pub output_dir:String,pub user_agent:String}
#[derive(Debug,Deserialize)] pub struct Collection{pub request_timeout_seconds:u64,pub max_sources_per_run:usize,pub max_items_per_source:usize,pub requests_per_minute:u64,pub backfill_days:i64}
#[derive(Debug,Deserialize)] pub struct Weekly{pub report_day:String,pub publish_day:String,pub publish_time:String,pub minimum_documentary_minutes:u32,pub maximum_documentary_minutes:u32}
#[derive(Debug,Deserialize)] pub struct Production{pub ffmpeg_binary:String}
impl AppConfig{pub fn load(p:&str)->Result<Self>{Ok(toml::from_str(&fs::read_to_string(p).with_context(||format!("read config {p}"))?)?)}pub fn ensure_dirs(&self)->Result<()>{for p in [&self.app.output_dir,"data","work"]{fs::create_dir_all(Path::new(p))?;}Ok(())}}

#[derive(Debug,Deserialize)]
#[serde(default)]
pub struct GeminiConfig{pub enabled:bool,pub model:String,pub max_stories_per_run:usize}
impl Default for GeminiConfig{
    fn default()->Self{Self{enabled:false,model:"gemini-3.8-flash".into(),max_stories_per_run:3}}
}
