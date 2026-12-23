use crate::policy::{aliases, evidence, DepEntry, Vote};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogRow {
    pub id: String,
    pub system: String,
    pub area: String,
    pub job: String,
    pub terms: Vec<String>,
    pub source: String,
    pub target: String,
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
    serde_json::from_str(&text).map_err(|e| format!("failed to parse catalog.json: {e}"))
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
        let mut terms: Vec<String> = row.terms.clone();
        terms.push(row.job.clone());
        terms.push(
            row.source
                .strip_prefix("creativeclaw-")
                .unwrap_or(&row.source)
                .to_string(),
        );
        for a in aliases(&row.source) {
            terms.push((*a).to_string());
        }
        for phrase in terms {
            let key = normalize(&phrase);
            if query.contains(&key) {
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

fn split_task(task: &str) -> Vec<String> {
    let protect = Regex::new(r"(?i)\band hashtags\b").unwrap();
    let protected = protect.replace_all(task, "with hashtags");
    let punct_re = Regex::new(r"\s*[,;+]\s*").unwrap();
    let conn_re = Regex::new(r"(?i)\s+(?:and then|after that|then|and|also)\s+").unwrap();

    let mut parts = Vec::new();
    for chunk in punct_re.split(&protected) {
        for sub in conn_re.split(chunk) {
            let trimmed = sub.trim();
            if !trimmed.is_empty() {
                parts.push(trimmed.to_string());
            }
        }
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
    local: bool,
) -> Vec<RouteResult> {
    let allowed: Vec<&CatalogRow> = rows
        .iter()
        .filter(|r| {
            system.is_none_or(|s| r.system == s)
                && area.is_none_or(|a| r.area == a)
                && (!local || r.target.starts_with("vendor/"))
        })
        .collect();

    let mut out: Vec<RouteResult> = Vec::new();
    let mut add = |row: &CatalogRow, reason: String, cases: Vec<String>, note: String| {
        if out.iter().any(|item| item.row.id == row.id) {
            return;
        }
        let mut target = row.target.clone();
        if !cases.is_empty() && row.system == "creative-claw" && !local {
            target = format!("creative-claw:{}", row.source);
        }
        let needs = deps
            .get(&row.source)
            .map(|d| d.needs.clone())
            .unwrap_or_default();
        out.push(RouteResult {
            row: row.clone(),
            selected: target,
            reason,
            evidence: cases,
            note,
            needs,
            dependencies: None,
        });
    };

    let task_lower = task.trim().to_lowercase();
    if task_lower.contains(" and ")
        && let Some(whole) = allowed.iter().find(|r| r.job.to_lowercase() == task_lower)
    {
        add(whole, "catalog job".to_string(), vec![], String::new());
        return out;
    }

    for part in split_task(task) {
        let part_lower = part.to_lowercase();
        let explicit = rows.iter().find(|r| {
            part_lower == r.id
                || part_lower == r.source
                || part_lower.eq_ignore_ascii_case(&r.target)
        });
        let looks_explicit = part_lower.starts_with("eddie-")
            || part_lower.starts_with("creativeclaw")
            || part_lower.starts_with("creative-claw:")
            || part_lower.starts_with("vendor/")
            || part_lower.contains('-')
            || part_lower.contains('/')
            || part_lower == "virality";

        if let Some(row) = explicit
            && looks_explicit
        {
            if allowed.iter().any(|a| a.id == row.id) {
                add(row, "explicit".to_string(), vec![], String::new());
            }
            continue;
        }

        let restored = part.replace("with hashtags", "and hashtags");
        let query = normalize(&restored);

        if let Some((label, name, case_ids)) = evidence(&query, votes) {
            if let Some(selected) = allowed.iter().find(|r| r.source == name) {
                let mut note = match label.as_str() {
                    "hook-set" => "Three comparisons on one brief, including one hybrid. Sales preference comes from LAB-001.",
                    "game" => "Single opening. Earlier five-option sets favored Creative Claw.",
                    "script" => "Script only. Preserve unscripted reactions.",
                    "storyboard" => "Use the game hook when requested. Keep the selected close.",
                    "carousel" => "Design only. No generation or paid campaign implied.",
                    "experiment" => "Plan the next test. Require actual data to assess results.",
                    _ => "",
                }
                .to_string();
                if local && selected.system == "creative-claw" {
                    if !note.is_empty() {
                        note.push(' ');
                    }
                    note.push_str("Local guide differs from connected version.");
                }
                add(selected, format!("preference/{label}"), case_ids, note);
                continue;
            }
            let case_set: HashSet<&str> = case_ids.iter().map(String::as_str).collect();
            let others: HashSet<&str> = votes
                .iter()
                .filter(|v| case_set.contains(v.case.as_str()))
                .map(|v| v.other.as_str())
                .collect();
            if let Some(alt) = allowed.iter().find(|r| {
                others.contains(r.source.as_str())
                    && (label != "hook-set" || r.source == "viral-hook-writer")
            }) {
                add(
                    alt,
                    "filtered alternative".to_string(),
                    vec![],
                    "Preferred route excluded. Check deliverable fit.".to_string(),
                );
            }
            continue;
        }

        let mut choices = candidates(&query, &allowed);
        let source_set: HashSet<&str> = choices.iter().map(|r| r.source.as_str()).collect();
        if source_set.len() == 2
            && source_set.contains("content-calendar")
            && source_set.contains("creativeclaw-content-calendar")
        {
            let target_sys = if query.contains(" production ") {
                "creative-claw"
            } else {
                "ootto"
            };
            choices.retain(|r| r.system == target_sys);
        }
        for row in choices {
            add(row, "task fit".to_string(), vec![], String::new());
        }
    }

    out
}

pub fn lookup(
    task: &str,
    rows: &[CatalogRow],
    votes: &[Vote],
    deps: &HashMap<String, DepEntry>,
    system: Option<&str>,
    area: Option<&str>,
) -> Vec<CatalogRow> {
    plan(task, rows, votes, deps, system, area, false)
        .into_iter()
        .map(|r| r.row)
        .collect()
}

pub fn browse(
    stage: &str,
    rows: &[CatalogRow],
    system: Option<&str>,
    area: Option<&str>,
    local: bool,
) -> Vec<CatalogRow> {
    let mut results: Vec<CatalogRow> = rows
        .iter()
        .filter(|r| {
            r.stage == stage
                && system.is_none_or(|s| r.system == s)
                && area.is_none_or(|a| r.area == a)
                && (!local || r.target.starts_with("vendor/"))
        })
        .cloned()
        .collect();
    results.sort_by(|a, b| a.group.cmp(&b.group).then_with(|| a.order.cmp(&b.order)));
    results
}
