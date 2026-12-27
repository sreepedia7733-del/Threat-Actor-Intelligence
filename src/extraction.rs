use anyhow::Result;
use crate::db::Database;

/// Deterministic candidate extraction only. It never assigns actor attribution or verifies a claim.
pub fn extract_candidates(database: &Database) -> Result<usize> {
    let stories = database.stories_for_extraction()?;
    let mut inserted = 0;
    for (story_id, title, summary) in stories {
        let text = format!("{title}\n{summary}");
        for cve in find_cves(&text) {
            if database.save_candidate(&story_id, "vulnerability_id", &cve, &cve)? {
                inserted += 1;
            }
        }
        let lower = text.to_lowercase();
        for (kind, terms) in [
            ("topic", &["ransomware", "data breach", "phishing", "malware", "botnet", "zero-day", "zero day"][..]),
            ("activity", &["exploitation", "credential theft", "data extortion", "supply-chain attack"][..]),
        ] {
            for term in terms {
                if lower.contains(term) && database.save_candidate(&story_id, kind, term, term)? {
                    inserted += 1;
                }
            }
        }
    }
    Ok(inserted)
}

fn find_cves(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut index = 0;
    while index + 13 <= bytes.len() {
        if bytes[index..index + 4].eq_ignore_ascii_case(b"CVE-")
            && bytes.get(index + 4..index + 8).is_some_and(|part| part.iter().all(u8::is_ascii_digit))
            && bytes.get(index + 8) == Some(&b'-')
        {
            let mut end = index + 9;
            while end < bytes.len() && bytes[end].is_ascii_digit() { end += 1; }
            if end - (index + 9) >= 4 {
                let value = text[index..end].to_ascii_uppercase();
                if !found.contains(&value) { found.push(value); }
            }
            index = end;
        } else {
            index += 1;
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::find_cves;

    #[test]
    fn extracts_unique_cve_identifiers() {
        assert_eq!(
            find_cves("CVE-2025-12345 and cve-2025-12345; CVE-2024-9876"),
            vec!["CVE-2025-12345".to_string(), "CVE-2024-9876".to_string()]
        );
    }

    #[test]
    fn ignores_short_or_malformed_identifiers() {
        assert!(find_cves("CVE-25-123 CVE-2025-X123").is_empty());
    }
}
