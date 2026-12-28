use anyhow::Result;
use chrono::{Datelike, Utc};
use std::{fs, path::PathBuf};
use crate::{config::AppConfig, db::Database};

/// Generate the weekly intelligence report using only verified source records.
pub fn build_weekly(config: &AppConfig, db: &Database) -> Result<PathBuf> {
    config.ensure_dirs()?;
    let items = db.verified_week()?;
    let actors = db.structured_actors()?;
    let incidents = db.structured_incidents()?;
    let now = Utc::now();
    let path = PathBuf::from(format!("{}/weekly-intelligence-{}-{:02}.md", config.app.output_dir, now.year(), now.iso_week().week()));
    let mut out = format!(
        "# Weekly Threat Actor Intelligence Report\n\n**Generated:** {}  \n**Reporting window:** Previous seven days  \n**Verified source records:** {}  \n**Structured incidents:** {}  \n**Editorial status:** Human-verified records only\n\n> Confirmed facts, reported claims and analyst assessments are kept distinct. Missing details are marked unavailable. Attribution is not inferred. No MITRE ATT&CK mappings are included.\n\n",
        now.to_rfc3339(), items.len(), incidents.len()
    );

    out.push_str("## 1. Global cyber threat overview\n\n");
    if items.is_empty() {
        out.push_str("No verified stories are available for this reporting window. The report is not padded with unverified material.\n\n");
    } else {
        out.push_str("### Verified developments\n\n");
        for (i, (_, title, url, source, summary)) in items.iter().enumerate() {
            out.push_str(&format!("{}. **{}** — {}  \n   {}  \n   {}\n\n", i + 1, title, source, summary, url));
        }
    }

    out.push_str("## 2. Threat actor investigations\n\n");
    if actors.is_empty() {
        out.push_str("No structured threat actor attribution is linked to verified incidents in this reporting window. Unattributed activity remains unattributed.\n\n");
    } else {
        for (id, name, description, motivation, attribution, confidence, rationale) in &actors {
            out.push_str(&format!(
                "### {}\n\n**Attribution status:** {}  \n**Attribution confidence:** {}  \n**Profile ID:** {}\n\n**Behaviour and profile**\n\n{}\n\n**Motivation**\n\n{}\n\n**Attribution rationale**\n\n{}\n\n",
                name, attribution, confidence, id,
                description.as_deref().unwrap_or("Not available in the structured record."),
                motivation.as_deref().unwrap_or("Not established by the available evidence."),
                rationale.as_deref().unwrap_or("No rationale recorded.")
            ));
        }
    }

    out.push_str("## 3. Detailed incident investigations\n\n");
    if incidents.is_empty() {
        out.push_str("No structured incident records are linked to verified source stories yet. Verified source summaries are listed in the global overview; do not infer missing incident details from headlines.\n\n");
    } else {
        for (index, (id, title, date, summary, impact, sector, victims, country, status, confidence)) in incidents.iter().enumerate() {
            out.push_str(&format!(
                "### 3.{} {}\n\n**Incident ID:** {}  \n**Incident date:** {}  \n**Status:** {}  \n**Assessment confidence:** {}\n\n**What happened**\n\n{}\n\n**Targets and geography**\n\n**Sector:** {}  \n**Country/region:** {}  \n**Victim count:** {}\n\n**Impact**\n\n{}\n\n",
                index + 1, title, id,
                date.as_deref().unwrap_or("Not established"), status.as_deref().unwrap_or("Unknown"), confidence,
                summary.as_deref().unwrap_or("No incident summary recorded."),
                sector.as_deref().unwrap_or("Not available"),
                country.as_deref().unwrap_or("Not available"),
                victims.map(|v| v.to_string()).unwrap_or_else(|| "Not disclosed / not available".into()),
                impact.as_deref().unwrap_or("Impact details are not available in the structured record.")
            ));

            out.push_str("**Evidence and claim assessment**\n\n");
            let evidence = db.evidence_for_incident(id)?;
            if evidence.is_empty() {
                out.push_str("No claim-level evidence records have been added. See the source register.\n\n");
            } else {
                for (claim_type, claim, assessment, conf, source_url) in evidence {
                    out.push_str(&format!(
                        "- **{}** — {}  \n  Assessment: {}; confidence: {}{}\n",
                        claim_type, claim, assessment, conf,
                        source_url.map(|u| format!("; source: {}", u)).unwrap_or_default()
                    ));
                }
                out.push('\n');
            }

            out.push_str("**Indicators of compromise**\n\n");
            let indicators = db.indicators_for_incident(id)?;
            if indicators.is_empty() {
                out.push_str("No IOCs are recorded for this incident.\n\n");
            } else {
                for (kind, value, context, conf, validation) in indicators {
                    out.push_str(&format!(
                        "- **{}:** {} — validation: {}; confidence: {}. {}\n",
                        kind, value, validation, conf,
                        context.unwrap_or_else(|| "No additional context.".into())
                    ));
                }
                out.push('\n');
            }
        }
    }

    out.push_str("## 4. Global threat landscape\n\nCross-incident trends should be described only when multiple independent, relevant records support the comparison. Syndicated copies are not independent corroboration. The current report does not calculate trend statistics; avoid unsupported claims about increases, rankings or prevalence.\n\n");
    out.push_str("## 5. SOC analyst intelligence\n\n### What SOC teams should monitor\n\nBase monitoring priorities on behaviours and indicators explicitly present in the verified incident records.\n\n### Detection and threat-hunting opportunities\n\nUse recorded IOCs and observed behaviours as starting points. Clearly label proposed hunts as hypotheses; do not present them as observed attacker activity.\n\n### Defensive recommendations\n\nPrioritise prevention, detection, containment and recovery actions relevant to the documented activity. Where evidence is insufficient, state the limitation.\n\n");
    out.push_str("## 6. Weekly intelligence conclusion\n\nSummarise the most significant verified developments, attribution caveats, important evidence gaps and defensible priorities for security teams. Do not rank threats unless the available evidence supports a clear comparison.\n\n");

    out.push_str("## 7. Sources and evidence register\n\n");
    for (i, (id, title, url, source, _)) in items.iter().enumerate() {
        out.push_str(&format!("{}. **{}** — {} — {} (record: {})\n", i + 1, title, source, url, id));
    }
    out.push_str("\n---\n\n**Editorial safeguards:** Only human-verified source records are included. Distinguish confirmed facts, reported claims and analyst assessments. Preserve publication dates separately from incident dates. Never fabricate attribution, aliases, victim counts, impacts, quotes or IOCs. No MITRE ATT&CK mappings. Shorten or defer the report when verified evidence is insufficient.\n");

    fs::write(&path, out)?;
    Ok(path)
}
