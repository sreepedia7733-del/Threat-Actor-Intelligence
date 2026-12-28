use anyhow::Result;
use chrono::{Datelike, Utc};
use std::{fs, path::PathBuf};

use crate::{config::AppConfig, db::Database};

/// Generate the standard weekly intelligence briefing from verified records only.
/// The current story schema is intentionally not expanded here: unavailable actor,
/// victim, IOC and impact details must not be guessed or fabricated.
pub fn build_weekly(config: &AppConfig, db: &Database) -> Result<PathBuf> {
    config.ensure_dirs()?;
    let items = db.verified_week()?;
    let now = Utc::now();
    let path = PathBuf::from(format!(
        "{}/weekly-intelligence-{}-{:02}.md",
        config.app.output_dir,
        now.year(),
        now.iso_week().week()
    ));

    let mut output = format!(
        "# Weekly Threat Actor Intelligence Report\n\n         **Generated:** {}  \n         **Reporting window:** Previous seven days  \n         **Verified stories:** {}  \n         **Editorial status:** Human-verified records only\n\n         > Separate sourced facts from analyst assessments. Mark missing details as          unavailable rather than guessing. No MITRE ATT&CK mappings.\n\n",
        now.to_rfc3339(),
        items.len()
    );

    output.push_str("## 1. Global cyber threat overview\n\n");
    if items.is_empty() {
        output.push_str(
            "No verified stories are available for this reporting window.              Do not pad the report with unverified material.\n\n",
        );
    } else {
        output.push_str(
            "The following verified developments form the factual basis of this week's              briefing. Do not infer broader trends from this index alone.\n\n",
        );
        for (index, (_, title, _, source, _)) in items.iter().enumerate() {
            output.push_str(&format!("{}. **{}** — {}\n", index + 1, title, source));
        }
        output.push('\n');
    }

    output.push_str("## 2. Threat actor investigations\n\n");
    output.push_str(
        "Actor names, aliases, motivations and attribution confidence must be added          only when supported by the evidence. The current report data model does not          expose these as separate structured fields; do not infer them from headlines.\n\n",
    );

    output.push_str("## 3. Detailed incident investigations\n\n");
    for (index, (id, title, url, source, summary)) in items.iter().enumerate() {
        output.push_str(&format!(
            "### 3.{} {}\n\n             **Record ID:** {}  \n             **Source/publisher:** {}  \n             **Evidence URL:** {}\n\n             **What happened**\n\n{}\n\n             **Threat actor and attribution**\n\n             Include attribution only when explicitly supported by the cited evidence.              Otherwise record it as unknown, disputed or not established.\n\n             **Targets and impact**\n\n             Include only victims, sectors, geography and impact confirmed by the source.              Details not present in the evidence are unavailable.\n\n             **Attack methods and tools**\n\n             Summarise only methods and tools described by the source; do not invent              an intrusion sequence.\n\n             **Assessment and confidence**\n\n             Separate sourced facts from analyst assessment. Explain uncertainty and              the evidence basis; do not assign unsupported confidence.\n\n",
            index + 1,
            title,
            id,
            source,
            url,
            summary
        ));
    }
    if items.is_empty() {
        output.push_str("No verified incidents are available for investigation.\n\n");
    }

    output.push_str("## 4. Global threat landscape\n\n");
    output.push_str(
        "Compare cross-incident patterns only when multiple independent, relevant          records support the comparison. Syndicated copies do not count as independent          corroboration. Do not infer a trend from a single incident.\n\n",
    );

    output.push_str("## 5. SOC analyst intelligence\n\n");
    output.push_str(
        "### What SOC teams should monitor\n\n         Derive monitoring priorities from verified behaviours and indicators in the          incident investigations. Do not invent IOCs or telemetry.\n\n         ### Detection and threat-hunting opportunities\n\n         Recommend log sources, behaviours and hunt hypotheses only where the evidence          provides a defensible basis. Label hypotheses as hypotheses.\n\n         ### Defensive recommendations\n\n         Prioritise prevention, detection, containment and recovery actions relevant          to the verified activity.\n\n",
    );

    output.push_str("## 6. Weekly intelligence conclusion\n\n");
    output.push_str(
        "Summarise the most significant verified development, key uncertainties and          defensible priorities for security teams. If the evidence does not support          ranking threats, do not create a ranking.\n\n",
    );

    output.push_str("## 7. Sources and evidence register\n\n");
    for (index, (id, title, url, source, _)) in items.iter().enumerate() {
        output.push_str(&format!(
            "{}. **{}** — {} — {} (record: {})\n",
            index + 1,
            title,
            source,
            url,
            id
        ));
    }

    output.push_str(
        "\n---\n\n         **Editorial safeguards:** Human verification is required before inclusion.          Distinguish confirmed facts, reported claims and analyst assessments. Preserve          publication dates separately from incident dates. Never fabricate quotes,          numbers, victims, dates, motives, impacts or IOCs. No MITRE ATT&CK mappings.          If verified material is insufficient, shorten or defer the report rather          than padding it.\n",
    );

    fs::write(&path, output)?;
    Ok(path)
}
