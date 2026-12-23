use regex::Regex;
use serde::Serialize;
use std::collections::BTreeSet;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::sync::LazyLock;

const MAX_CSV_BYTES: u64 = 32 * 1024 * 1024;

const PATTERNS: &[(&str, &str)] = &[
    (
        "result-proof",
        r"^\bi\b.*\b(?:made|built|got|hit|earned|grew|went from|turned)\b|\b\d[\d,.]*(?:k|m)?\+?\s*(?:views|followers|subs|leads|sales|\$)",
    ),
    (
        "time-bound",
        r"\bin\s+\d+\s*(?:second|minute|hour|day|week|month|year)s?\b|\bfor\s+\d+\s*(?:day|week|month)s?\b",
    ),
    (
        "contrarian",
        r"\byou'?re\s+(?:doing|using|making)\b.*\bwrong\b|\bstop\s+\w+ing\b|\bnobody\s+tells\b|\bunpopular\b",
    ),
    (
        "secret-gap",
        r"\b(?:nobody|no one|99%|most people)\b.*\b(?:knows?|talks?|realiz)|\bsecret\b|\bhidden\b|\bnever\s+told\b",
    ),
    ("listicle", r"^\d+\s+\w+|\b(?:these|top)\s+\d+\b"),
    (
        "how-to",
        r"^\bhow\s+(?:to|i)\b|\bthis is how\b|\bhere'?s how\b",
    ),
    (
        "warning-fear",
        r"\b(?:don'?t|never|stop|avoid|warning|mistake|killing|ruining|before you)\b",
    ),
    (
        "newsjack",
        r"\bjust\s+(?:shipped|dropped|launched|released|announced)\b|\bnew\b.*\b(?:update|feature|model)\b",
    ),
    (
        "comparison",
        r"\bvs\.?\b|\bversus\b|\binstead of\b|\bbetter than\b",
    ),
    (
        "question",
        r"^\b(?:what|why|how|who|when|can|do|did|is|are|should)\b.*\?",
    ),
    (
        "curiosity-tease",
        r"\bthis\s+(?:one|is)\b|\bwatch\s+this\b|\bwait\b|\buntil\b",
    ),
];

const POWER_WORDS: &[&str] = &[
    "free",
    "secret",
    "hidden",
    "proven",
    "instantly",
    "instant",
    "actually",
    "literally",
    "nobody",
    "everyone",
    "crazy",
    "insane",
    "illegal",
    "hack",
    "ultimate",
    "brutal",
    "exact",
    "stop",
    "never",
    "always",
    "worst",
    "best",
    "broken",
    "dead",
    "killing",
    "ruining",
    "genius",
    "stupid",
    "obsessed",
    "addictive",
    "unfair",
    "weird",
    "dirty",
    "banned",
    "forbidden",
    "shocking",
    "wild",
    "real",
    "truth",
    "lie",
    "mistake",
    "fastest",
    "easiest",
    "only",
];

#[derive(Debug, Clone, Serialize)]
pub struct HookRow {
    pub hook: String,
    pub value: f64,
    pub pattern: String,
    pub power_words: Vec<String>,
}

fn to_num(raw: &str) -> Option<f64> {
    static SCORE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:[0-9]+|[0-9]{1,3}(?:,[0-9]{3})+)(?:\.[0-9]+)?[kKmM]?$").unwrap()
    });
    if !SCORE.is_match(raw) {
        return None;
    }
    // Parse once so abbreviated and full counts tie even for values like 1.001K.
    let mut number = raw.replace(',', "");
    if number.ends_with(['k', 'K', 'm', 'M']) {
        let exponent = match number.pop()? {
            'k' | 'K' => "e3",
            _ => "e6",
        };
        number.push_str(exponent);
    }
    let value = number.parse::<f64>().ok()?;
    value.is_finite().then_some(value)
}

fn pattern_of(hook: &str) -> &'static str {
    let lower = hook.to_lowercase();
    static CLASSIFIERS: LazyLock<Vec<(&str, Regex)>> = LazyLock::new(|| {
        PATTERNS
            .iter()
            .map(|(name, rx)| (*name, Regex::new(rx).unwrap()))
            .collect()
    });
    for (name, rx) in CLASSIFIERS.iter() {
        if rx.is_match(&lower) {
            return name;
        }
    }
    "plain-statement"
}

fn power_words(hook: &str) -> Vec<String> {
    static WORDS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[a-z']+").unwrap());
    let lower = hook.to_lowercase();
    let mut set = BTreeSet::new();
    for m in WORDS.find_iter(&lower) {
        if POWER_WORDS.contains(&m.as_str()) {
            set.insert(m.as_str().to_string());
        }
    }
    set.into_iter().collect()
}

pub fn analyze_path(path: &Path, text_col: &str, metric_col: &str) -> Result<Vec<HookRow>, String> {
    // Opening a named pipe can block before file.metadata() gets a chance to reject it.
    if !path.is_file() {
        return Err("Expected an existing regular CSV file".to_string());
    }
    let file = File::open(path).map_err(|e| format!("failed to open {}: {e}", path.display()))?;
    if !file
        .metadata()
        .is_ok_and(|m| m.is_file() && m.len() <= MAX_CSV_BYTES)
    {
        return Err("Expected a regular CSV up to 32 MiB".to_string());
    }
    analyze(file, text_col, metric_col)
}

pub fn analyze<R: Read>(
    reader: R,
    text_col: &str,
    metric_col: &str,
) -> Result<Vec<HookRow>, String> {
    let mut rdr = csv::ReaderBuilder::new().from_reader(reader);
    let headers = rdr
        .headers()
        .map_err(|e| format!("failed to read CSV headers: {e}"))?
        .clone();

    let text_matches: Vec<usize> = headers
        .iter()
        .enumerate()
        .filter(|(_, h)| h.trim_start_matches('\u{feff}') == text_col)
        .map(|(i, _)| i)
        .collect();
    let metric_matches: Vec<usize> = headers
        .iter()
        .enumerate()
        .filter(|(_, h)| h.trim_start_matches('\u{feff}') == metric_col)
        .map(|(i, _)| i)
        .collect();

    if text_col.trim().is_empty()
        || metric_col.trim().is_empty()
        || text_col == metric_col
        || text_matches.len() != 1
        || metric_matches.len() != 1
    {
        return Err("Choose distinct, unique text and metric columns".to_string());
    }

    static ID_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\b(?:id|url|link)\b").unwrap());
    if ID_RE.is_match(&text_col.replace('_', " ")) {
        return Err("Expected an opening line, not an identifier".to_string());
    }

    let text_idx = text_matches[0];
    let metric_idx = metric_matches[0];
    static BAD_HOOK_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)https?://|www\.|^[a-z0-9_-]*[0-9]{10,}[a-z0-9_-]*$").unwrap()
    });

    let mut out = Vec::new();
    for (idx, record) in rdr.records().enumerate() {
        let row_num = idx + 2;
        let rec = record.map_err(|e| format!("CSV parse error at row {row_num}: {e}"))?;
        let hook = rec.get(text_idx).unwrap_or("").trim();
        let score = rec.get(metric_idx).unwrap_or("").trim();

        if !hook.chars().any(char::is_alphabetic) || BAD_HOOK_RE.is_match(hook) {
            return Err(format!("Check opening text at row {row_num}"));
        }
        let value = to_num(score)
            .ok_or_else(|| format!("Expected a finite numeric metric at row {row_num}"))?;

        out.push(HookRow {
            hook: hook.to_string(),
            value,
            pattern: pattern_of(hook).to_string(),
            power_words: power_words(hook),
        });
    }

    if out.is_empty() {
        return Err("No data".to_string());
    }

    out.sort_by(|a, b| b.value.total_cmp(&a.value));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_export_with_bom_thousands_and_stable_ties() {
        let rows = analyze(
            "\u{feff}Line,Views\nTea?,0\nWhich wins?,1.2K\nOther?,\"1,200\"\nFinal?,3.1M"
                .as_bytes(),
            "Line",
            "Views",
        )
        .unwrap();
        assert_eq!(
            rows.iter().map(|r| r.hook.as_str()).collect::<Vec<_>>(),
            ["Final?", "Which wins?", "Other?", "Tea?"]
        );
        assert_eq!(rows[0].value, 3100000.0);
        assert_eq!(rows[1].value, 1200.0);
        assert_eq!(to_num("64.8k"), Some(64800.0));
        assert_eq!(to_num("1.000001m"), Some(1000001.0));
        let tied = analyze(
            b"Line,Views\nFirst,1.001K\nSecond,1001".as_slice(),
            "Line",
            "Views",
        )
        .unwrap();
        assert_eq!(tied[0].hook, "First");
        assert_eq!(tied[0].value, tied[1].value);
    }

    #[test]
    fn rejects_invalid_rows_and_headers() {
        assert!(analyze("Line,Views\nUnbelievable!!!,1".as_bytes(), "Line", "Views").is_ok());
        assert!(
            analyze(
                "Line,Views\npost_123456789012,1".as_bytes(),
                "Line",
                "Views"
            )
            .is_err()
        );
        for csv in [
            "Line,Views\n",
            "Line,Line,Views\nTea?,Coffee?,1",
            "Line,Views\nhttps://a.b,1",
            "Line,Views\n12345678901234567,40",
            "Line,Views\nTea?,",
            "Line,Views\nTea?,unknown",
            "Line,Views\nTea?,٣",
            "Line,Views\nTea?,\"1,20\"",
            "Line,Views\nTea?,1,2",
            "Line,Views\nTea?,NaN",
        ] {
            assert!(analyze(csv.as_bytes(), "Line", "Views").is_err(), "{csv}");
        }
        assert!(analyze("Post ID,Views\nexample,1".as_bytes(), "Post ID", "Views").is_err());
        assert!(to_num(&"9".repeat(400)).is_none());
    }

    #[test]
    fn hook_classifier_matches_expected_patterns() {
        assert_eq!(pattern_of("You're using Claude wrong"), "contrarian");
        assert_eq!(pattern_of("5 skills nobody is using"), "listicle");
        assert_eq!(
            power_words("5 skills nobody is using"),
            vec!["nobody".to_string()]
        );
    }

    #[test]
    fn analyze_path_rejects_missing_file() {
        let missing =
            std::env::temp_dir().join(format!("eddie-missing-{}.csv", std::process::id()));
        assert_eq!(
            analyze_path(&missing, "Line", "Views").unwrap_err(),
            "Expected an existing regular CSV file"
        );
    }
}
