use crate::policy::{DepEntry, Vote, aliases, decide};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogRow {
    pub id: String,
    pub system: String,
    pub area: String,
    pub job: String,
    pub terms: Vec<String>,
    pub source: String,
    pub target: String,
    pub mode: String,
    pub stage: String,
    pub group: String,
    pub order: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct RouteResult {
    #[serde(flatten)]
    pub row: CatalogRow,
    pub selected: String,
    pub reason: String,
    pub evidence: Vec<String>,
    pub note: String,
    pub needs: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dependencies: Option<DepEntry>,
}

pub fn load_catalog(root: &Path) -> Result<Vec<CatalogRow>, String> {
    let text = fs::read_to_string(root.join("catalog.json"))
        .map_err(|e| format!("failed to read catalog.json: {e}"))?;
    let rows: Vec<CatalogRow> =
        serde_json::from_str(&text).map_err(|e| format!("failed to parse catalog.json: {e}"))?;
    let id = Regex::new(r"^eddie-[a-z0-9]+(-[a-z0-9]+)*$").unwrap();
    for row in &rows {
        if !id.is_match(&row.id)
            || row.id.len() > 64
            || row.target != format!("skills/{}/SKILL.md", row.id)
            || !matches!(row.mode.as_str(), "local" | "optional-mcp")
            || !matches!(
                row.area.as_str(),
                "Organic" | "Paid ads" | "Shared creative" | "Specialized"
            )
        {
            return Err(format!(
                "invalid native target, mode or area for {}",
                row.id
            ));
        }
    }
    Ok(rows)
}

pub fn normalize(s: &str) -> String {
    let lower = s.to_lowercase();
    let tokens: Vec<&str> = lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|t| !t.is_empty())
        .collect();
    format!(" {} ", tokens.join(" "))
}

fn candidates<'a>(query: &str, rows: &'a [&CatalogRow]) -> Vec<&'a CatalogRow> {
    let mut hits: Vec<(String, &'a CatalogRow)> = Vec::new();
    for row in rows {
        let name = row
            .source
            .strip_prefix("creativeclaw-")
            .unwrap_or(&row.source);
        let terms = row
            .terms
            .iter()
            .map(String::as_str)
            .chain([row.job.as_str(), name])
            .chain(aliases(&row.source).iter().copied());
        for phrase in terms {
            let key = normalize(phrase);
            if !key.trim().is_empty() && query.contains(&key) {
                hits.push((key, *row));
            }
        }
    }
    hits.sort_by_key(|(term, _)| query.find(term).unwrap_or(usize::MAX));
    let mut matches: Vec<&'a CatalogRow> = Vec::new();
    for (term, row) in &hits {
        let shadowed = hits
            .iter()
            .any(|(other, _)| other != term && other.contains(term.as_str()));
        if !shadowed && !matches.iter().any(|m| m.id == row.id) {
            matches.push(*row);
        }
    }
    matches
}

fn split_task(task: &str, rows: &[CatalogRow]) -> Vec<String> {
    static TAGS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(?:captions? and (?:hashtags|tags)|(?:hashtags|tags) and captions?)\b")
            .unwrap()
    });
    static BREAK: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)[,;+]\s*(?:(?:and(?:\s+then)?|after\s+that|then|also)\s+)?|\s+(?:and\s+then|after\s+that|then|also)\s+").unwrap()
    });
    let mut parts = vec![];
    for chunk in BREAK.split(task) {
        let chunk = chunk
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        if chunk.is_empty() {
            continue;
        }
        if !chunk.contains(" and ") {
            parts.push(chunk);
            continue;
        }
        // A job such as "plan scenes and shots" can occur anywhere in a chain.
        let mut protected: Vec<_> = TAGS.find_iter(&chunk).map(|m| m.range()).collect();
        for phrase in rows.iter().flat_map(|r| r.terms.iter().chain([&r.job])) {
            let phrase = phrase.to_lowercase();
            if phrase.contains(" and ") {
                protected.extend(
                    chunk
                        .match_indices(&phrase)
                        .map(|(i, _)| i..i + phrase.len()),
                );
            }
        }
        // A suffix of an explicit skill ID is never the start of a phrase.
        let in_word = |c: char| c.is_alphanumeric() || matches!(c, '-' | '_');
        protected.retain(|span| {
            !chunk[..span.start].ends_with(in_word) && !chunk[span.end..].starts_with(in_word)
        });
        let mut start = 0;
        for (i, sep) in chunk.match_indices(" and ") {
            if !protected.iter().any(|span| span.contains(&i)) {
                parts.push(chunk[start..i].to_owned());
                start = i + sep.len();
            }
        }
        parts.push(chunk[start..].to_owned());
    }
    parts
}

pub fn plan(
    task: &str,
    rows: &[CatalogRow],
    votes: &[Vote],
    deps: &HashMap<String, DepEntry>,
    system: Option<&str>,
    area: Option<&str>,
    _local: bool,
) -> Vec<RouteResult> {
    let allowed: Vec<&CatalogRow> = rows
        .iter()
        .filter(|r| system.is_none_or(|s| r.system == s) && area.is_none_or(|a| r.area == a))
        .collect();

    let mut out: Vec<RouteResult> = Vec::new();
    let mut add = |row: &CatalogRow, reason: String, cases: Vec<String>, note: String| {
        if out.iter().any(|item| item.row.id == row.id) {
            return;
        }
        let needs = deps
            .get(&row.source)
            .map(|d| d.needs.clone())
            .unwrap_or_default();
        out.push(RouteResult {
            row: row.clone(),
            selected: row.target.clone(),
            reason,
            evidence: cases,
            note,
            needs,
            dependencies: None,
        });
    };

    for part in split_task(task, rows) {
        let part = part.trim_matches(['.', '!', '?', '"', '\'', '`']);
        if let Some(row) = rows
            .iter()
            .find(|r| part == r.id || part == r.source || part.eq_ignore_ascii_case(&r.target))
        {
            if allowed.contains(&row) {
                add(row, "explicit".into(), vec![], String::new());
            }
            continue;
        }
        if part.starts_with("eddie-") || part.starts_with("skills/") {
            continue;
        }
        if let Some(row) = rows.iter().find(|r| r.job.eq_ignore_ascii_case(part)) {
            if allowed.contains(&row) {
                add(row, "catalog job".into(), vec![], String::new());
            }
            continue;
        }
        let query = normalize(part);
        if let Some(choice) = decide(&query, votes, |name| {
            allowed.iter().any(|r| r.source == name)
        }) {
            if let Some(row) = allowed.iter().find(|r| r.source == choice.source) {
                add(row, choice.reason, choice.cases, choice.note.into());
            }
            continue;
        }
        for row in candidates(&query, &allowed) {
            add(row, "task fit".into(), vec![], String::new());
        }
    }
    out
}

pub fn browse(
    stage: &str,
    rows: &[CatalogRow],
    system: Option<&str>,
    area: Option<&str>,
    _local: bool,
) -> Vec<CatalogRow> {
    let mut results: Vec<CatalogRow> = rows
        .iter()
        .filter(|r| {
            r.stage == stage
                && system.is_none_or(|s| r.system == s)
                && area.is_none_or(|a| r.area == a)
        })
        .cloned()
        .collect();
    results.sort_by(|a, b| a.group.cmp(&b.group).then_with(|| a.order.cmp(&b.order)));
    results
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    query: String,
    expected: Vec<String>,
    evidence: Option<Vec<String>>,
    reason: Option<String>,
    system: Option<String>,
    area: Option<String>,
    #[serde(default)]
    local: bool,
}

pub fn run_evals(
    root: &Path,
    rows: &[CatalogRow],
    votes: &[Vote],
    deps: &HashMap<String, DepEntry>,
) -> Result<String, String> {
    let text = fs::read_to_string(root.join("evals/routing.json"))
        .map_err(|e| format!("cannot read routing fixtures: {e}"))?;
    let cases: Vec<Case> =
        serde_json::from_str(&text).map_err(|e| format!("invalid routing fixture: {e}"))?;
    let mut covered = HashSet::new();
    for case in &cases {
        let results = plan(
            &case.query,
            rows,
            votes,
            deps,
            case.system.as_deref(),
            case.area.as_deref(),
            case.local,
        );
        let actual: Vec<_> = results.iter().map(|r| r.row.source.as_str()).collect();
        if actual != case.expected
            || results.iter().any(|r| r.selected != r.row.target)
            || case
                .reason
                .as_ref()
                .is_some_and(|reason| results.first().is_none_or(|r| &r.reason != reason))
        {
            return Err(format!(
                "route {:?}: expected {:?} ({:?}), got {actual:?}",
                case.query, case.expected, case.reason
            ));
        }
        if let Some(ids) = &case.evidence {
            let returned: Vec<_> = results
                .iter()
                .flat_map(|r| r.evidence.iter().cloned())
                .collect();
            if returned != *ids {
                return Err(format!(
                    "evidence for {:?}: expected {ids:?}, got {returned:?}",
                    case.query
                ));
            }
            covered.extend(returned);
        }
    }
    if cases.is_empty()
        || votes.iter().any(|v| {
            !covered.contains(&v.case)
                || !deps.contains_key(&v.winner)
                || !v.other.split(" + ").all(|s| deps.contains_key(s))
        })
    {
        return Err("empty routing suite or untested preference or missing source".into());
    }
    Ok(format!(
        "PASS: {} routing cases and {} preference votes",
        cases.len(),
        votes.len()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routing_fixtures_and_browse_filters() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let rows = load_catalog(root).unwrap();
        let votes = crate::policy::load_votes(root).unwrap();
        let deps = crate::policy::load_deps(root).unwrap();
        run_evals(root, &rows, &votes, &deps).unwrap();
        let editing = browse("editing", &rows, Some("creative-claw"), None, true);
        assert!(!editing.is_empty());
        assert!(
            editing
                .iter()
                .all(|r| r.system == "creative-claw" && r.target.starts_with("skills/"))
        );
        let paid = browse("performance", &rows, None, Some("Paid ads"), false);
        assert_eq!(
            paid.iter()
                .map(|r| r.source.as_str())
                .collect::<HashSet<_>>(),
            HashSet::from([
                "creativeclaw-creative-test-planner",
                "creativeclaw-ad-variations",
                "creativeclaw-meta-ads-analyst",
                "creativeclaw-weekly-ad-optimizer"
            ])
        );
    }
}
