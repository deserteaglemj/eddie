use regex::Regex;
use serde::Serialize;
use std::collections::BTreeSet;
use std::io::Read;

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
    ("how-to", r"^\bhow\s+(?:to|i)\b|\bthis is how\b|\bhere'?s how\b"),
    (
        "warning-fear",
        r"\b(?:don'?t|never|stop|avoid|warning|mistake|killing|ruining|before you)\b",
    ),
    (
        "newsjack",
        r"\bjust\s+(?:shipped|dropped|launched|released|announced)\b|\bnew\b.*\b(?:update|feature|model)\b",
    ),
    ("comparison", r"\bvs\.?\b|\bversus\b|\binstead of\b|\bbetter than\b"),
    (
        "question",
        r"^\b(?:what|why|how|who|when|can|do|did|is|are|should)\b.*\?",
    ),
    ("curiosity-tease", r"\bthis\s+(?:one|is)\b|\bwatch\s+this\b|\bwait\b|\buntil\b"),
];

const POWER_WORDS: &[&str] = &[
    "free", "secret", "hidden", "proven", "instantly", "instant", "actually", "literally",
    "nobody", "everyone", "crazy", "insane", "illegal", "hack", "ultimate", "brutal", "exact",
    "stop", "never", "always", "worst", "best", "broken", "dead", "killing", "ruining", "genius",
    "stupid", "obsessed", "addictive", "unfair", "weird", "dirty", "banned", "forbidden",
    "shocking", "wild", "real", "truth", "lie", "mistake", "fastest", "easiest", "only",
];

#[derive(Debug, Clone, Serialize)]
pub struct HookRow {
    pub hook: String,
    pub value: f64,
    pub pattern: String,
    pub power_words: Vec<String>,
}

pub fn to_num(raw: &str) -> f64 {
    let cleaned: String = raw
        .chars()
        .filter(|c| c.is_ascii_digit() || matches!(c, '.' | 'k' | 'K' | 'm' | 'M'))
        .collect();
    if cleaned.is_empty() {
        return 0.0;
    }
    let mult = match cleaned.chars().last() {
        Some('m' | 'M') => 1_000_000.0,
        Some('k' | 'K') => 1_000.0,
        _ => 1.0,
    };
    let num_part: String = cleaned
        .chars()
        .filter(|c| !matches!(c, 'k' | 'K' | 'm' | 'M'))
        .collect();
    num_part.parse::<f64>().unwrap_or(0.0) * mult
}

pub fn pattern_of(hook: &str) -> &'static str {
    let lower = hook.to_lowercase();
    for (name, rx) in PATTERNS {
        if Regex::new(rx).unwrap().is_match(&lower) {
            return name;
        }
    }
    "plain-statement"
}

pub fn power_words(hook: &str) -> Vec<String> {
    let re = Regex::new(r"[a-z']+").unwrap();
    let lower = hook.to_lowercase();
    let mut set = BTreeSet::new();
    for m in re.find_iter(&lower) {
        if POWER_WORDS.contains(&m.as_str()) {
            set.insert(m.as_str().to_string());
        }
    }
    set.into_iter().collect()
}

pub fn analyze<R: Read>(reader: R, text_col: &str, metric_col: &str) -> Result<Vec<HookRow>, String> {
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

    if text_col == metric_col || text_matches.len() != 1 || metric_matches.len() != 1 {
        return Err("Choose distinct, unique text and metric columns".to_string());
    }

    let id_re = Regex::new(r"(?i)\b(?:id|url|link)\b").unwrap();
    if id_re.is_match(&text_col.replace('_', " ")) {
        return Err("Expected an opening line, not an identifier".to_string());
    }

    let text_idx = text_matches[0];
    let metric_idx = metric_matches[0];
    let bad_hook_re = Regex::new(r"(?i)^(?:https?://|\S{14,})$").unwrap();
    let score_re = Regex::new(r"^(?:\d+|\d{1,3}(?:,\d{3})+)(?:\.\d+)?[kKmM]?$").unwrap();

    let mut out = Vec::new();
    for (idx, record) in rdr.records().enumerate() {
        let row_num = idx + 2;
        let rec = record.map_err(|e| format!("CSV parse error at row {row_num}: {e}"))?;
        let hook = rec.get(text_idx).unwrap_or("").trim();
        let score = rec.get(metric_idx).unwrap_or("").trim();

        if !hook.chars().any(char::is_alphabetic) || bad_hook_re.is_match(hook) {
            return Err(format!("Check opening text at row {row_num}"));
        }
        if !score_re.is_match(score) {
            return Err(format!("Expected a numeric metric at row {row_num}"));
        }

        out.push(HookRow {
            hook: hook.to_string(),
            value: to_num(score),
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
