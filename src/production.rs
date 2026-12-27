use anyhow::{bail, Context, Result};
use std::{fs, path::PathBuf, process::Command};
use crate::{config::AppConfig, db::Database, report};

pub fn plan_episode(c: &AppConfig, d: &Database) -> Result<PathBuf> {
    let report_path = report::build_weekly(c, d)?;
    let report_text = fs::read_to_string(&report_path)?;
    let path = PathBuf::from(format!("{}/episode-plan.md", c.app.output_dir));
    let body = format!(
        "# Episode plan\n\nTarget: {}–{} minutes, based on evidence density.\nOpening: preview only verified actors and behaviours.\nVisual style: whiteboard, white background, black line art, red attacker highlights, blue defence.\n\nEditorial gate: no invented attribution, dates, victim counts, quotes or impacts. Label facts and assessments. Shorten or defer rather than pad. No MITRE ATT&CK mapping.\n\nSource report: {}\n\n{}",
        c.weekly.minimum_documentary_minutes,
        c.weekly.maximum_documentary_minutes,
        report_path.display(),
        report_text
    );
    fs::write(&path, body)?;
    Ok(path)
}

pub fn narration_batches(c: &AppConfig, d: &Database, batch_size: usize) -> Result<()> {
    c.ensure_dirs()?;
    let rows = d.verified_week()?;
    let size = batch_size.max(1);
    let directory = format!("{}/narration-batches", c.app.output_dir);
    fs::create_dir_all(&directory)?;
    for (index, batch) in rows.chunks(size).enumerate() {
        let mut content = format!("# Narration batch {}\n\n", index + 1);
        for (_, title, url, source, summary) in batch {
            content.push_str(&format!(
                "## {title}\n{source}: {url}\n\n{summary}\n\nExpand only with sourced facts; label assessments.\n\n"
            ));
        }
        fs::write(format!("{directory}/batch-{:02}.md", index + 1), content)?;
    }
    println!("Created {} batches; review manually.", rows.chunks(size).len());
    Ok(())
}

pub fn storyboard(c: &AppConfig, d: &Database) -> Result<()> {
    let mut content = String::from(
        "# Whiteboard storyboard\n\nWhite background; black hand-drawn outlines; red attacker actions; blue defence.\n\n"
    );
    for (index, (_, title, url, _, summary)) in d.verified_week()?.iter().enumerate() {
        content.push_str(&format!(
            "## Scene {} — {title}\nVisual: only source-supported elements.\nNarration: {summary}\nSource: {url}\n\n",
            index + 1
        ));
    }
    fs::write(format!("{}/storyboard.md", c.app.output_dir), content)?;
    Ok(())
}

pub fn illustrations(c: &AppConfig, batch_size: usize) -> Result<()> {
    let storyboard_text = fs::read_to_string(format!("{}/storyboard.md", c.app.output_dir))
        .context("run storyboard first")?;
    let directory = format!("{}/illustrations", c.app.output_dir);
    fs::create_dir_all(&directory)?;
    for (index, scene) in storyboard_text.split("## Scene ").skip(1).take(batch_size.max(1)).enumerate() {
        let title = scene.lines().next().unwrap_or("Scene")
            .replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        let svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1920\" height=\"1080\"><rect width=\"100%\" height=\"100%\" fill=\"white\"/><rect x=\"700\" y=\"350\" width=\"500\" height=\"300\" rx=\"25\" fill=\"none\" stroke=\"#111\" stroke-width=\"8\"/><path d=\"M300 500h300\" stroke=\"#c62828\" stroke-width=\"12\"/><path d=\"M1300 500h300\" stroke=\"#1565c0\" stroke-width=\"12\"/><text x=\"150\" y=\"180\" font-size=\"42\" fill=\"#111\">{} — DRAFT {}</text><text x=\"150\" y=\"950\" font-size=\"28\" fill=\"#555\">Replace generic shapes with reviewed source-accurate artwork.</text></svg>",
            title, index + 1
        );
        fs::write(format!("{directory}/scene-{:02}.svg", index + 1), svg)?;
    }
    Ok(())
}

pub fn render(c: &AppConfig) -> Result<()> {
    let directory = format!("{}/illustrations", c.app.output_dir);
    let mut files = fs::read_dir(&directory).context("run illustrations first")?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|extension| extension == "svg"))
        .collect::<Vec<_>>();
    files.sort();
    if files.is_empty() { bail!("no SVG scenes"); }
    let list_path = format!("{}/concat.txt", c.app.output_dir);
    let mut list = String::new();
    for path in files {
        list.push_str(&format!("file '{}'\nduration 5\n", path.display()));
    }
    fs::write(&list_path, list)?;
    let output = format!("{}/documentary-draft.mp4", c.app.output_dir);
    let status = Command::new(&c.production.ffmpeg_binary)
        .args(["-y", "-f", "concat", "-safe", "0", "-i", &list_path,
            "-pix_fmt", "yuv420p", "-vf", "scale=1920:1080", "-r", "30", &output])
        .status().context("FFmpeg not installed")?;
    if !status.success() { bail!("FFmpeg failed: {status}"); }
    Ok(())
}

pub fn validate(c: &AppConfig) -> Result<()> {
    let path = format!("{}/documentary-draft.mp4", c.app.output_dir);
    let metadata = fs::metadata(path).context("draft video missing")?;
    if metadata.len() < 1024 { bail!("video too small"); }
    println!("Draft exists; human factual and full-playback review is required.");
    Ok(())
}

pub fn resume(c: &AppConfig, d: &Database) -> Result<()> {
    println!(
        "Pending: {}; verified in seven days: {}; output: {}",
        d.count_status("pending")?, d.verified_week()?.len(), c.app.output_dir
    );
    Ok(())
}
