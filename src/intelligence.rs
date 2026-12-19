use anyhow::Result;
use crate::{config::AppConfig,db::Database};
pub fn show_pending(d:&Database)->Result<()>{let rows=d.pending()?;if rows.is_empty(){println!("No pending stories.");}for(id,title,url,source)in rows{println!("ID: {id}\nTitle: {title}\nSource: {source}\nURL: {url}\nVerify primary evidence and attribution manually.\n---");}Ok(())}
pub fn build_profiles(c:&AppConfig,d:&Database)->Result<()>{c.ensure_dirs()?;let mut s=String::from("# Verified threat actor index\n\nAttribution is analyst-entered, not inferred automatically.\n\n");for(actor,n)in d.actors()?{s.push_str(&format!("## {actor}\n\nVerified stories: {n}\n\n"));}std::fs::write(format!("{}/actor-profiles.md",c.app.output_dir),s)?;Ok(())}
