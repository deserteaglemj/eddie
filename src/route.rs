#[path = "policy.rs"]
mod policy;

pub use policy::{DepEntry, Vote};

use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

// Positions are part of published workflow URLs.
pub const STAGES: [&str; 9] = [
    "research",
    "ideation",
    "planning",
    "production",
    "editing",
    "review",
    "publishing",
    "performance",
    "operations",
];

#[derive(Debug, Clone, Deserialize)]
pub struct StageInfo {
    pub title: String,
    pub featured: String,
    pub question: String,
    pub description: String,
    pub handoff: String,
}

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

#[derive(Debug, Clone, Serialize)]
pub struct BrowseResult {
    #[serde(flatten)]
    pub row: CatalogRow,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dependencies: Option<DepEntry>,
}

#[derive(Debug, Clone)]
pub struct Catalog {
    rows: Vec<CatalogRow>,
    stages: Vec<(String, StageInfo)>,
    votes: Vec<Vote>,
    deps: HashMap<String, DepEntry>,
}

impl Catalog {
    pub fn load(root: &Path) -> Result<Self, String> {
        let rows = load_catalog_rows(root)?;
        let stages = load_stages(root)?;
        let votes = policy::load_votes(root)?;
        let deps = policy::load_deps(root)?;
        validate_invariants(&rows, &stages, &votes, &deps)?;
        Ok(Self {
            rows,
            stages,
            votes,
            deps,
        })
    }

    pub fn rows(&self) -> &[CatalogRow] {
        &self.rows
    }

    pub fn stages(&self) -> &[(String, StageInfo)] {
        &self.stages
    }

    pub fn votes(&self) -> &[Vote] {
        &self.votes
    }

    fn validate_filters(&self, system: Option<&str>, area: Option<&str>) -> Result<(), String> {
        if system.is_some_and(|s| !self.rows.iter().any(|r| r.system == s))
            || area.is_some_and(|a| !self.rows.iter().any(|r| r.area == a))
        {
            return Err("unknown system or area".into());
        }
        Ok(())
    }

    pub fn plan(
        &self,
        task: &str,
        system: Option<&str>,
        area: Option<&str>,
        with_deps: bool,
    ) -> Result<Vec<RouteResult>, String> {
        self.validate_filters(system, area)?;
        let allowed: Vec<&CatalogRow> = self
            .rows
            .iter()
            .filter(|r| system.is_none_or(|s| r.system == s) && area.is_none_or(|a| r.area == a))
            .collect();

        let mut out: Vec<RouteResult> = Vec::new();
        let mut add = |row: &CatalogRow, reason: String, cases: Vec<String>, note: String| {
            if out.iter().any(|item| item.row.id == row.id) {
                return;
            }
            let dep = self.deps.get(&row.source);
            let needs = dep.map(|d| d.needs.clone()).unwrap_or_default();
            out.push(RouteResult {
                row: row.clone(),
                selected: row.target.clone(),
                reason,
                evidence: cases,
                note,
                needs,
                dependencies: with_deps.then(|| dep.cloned()).flatten(),
            });
        };

        for part in split_task(task, &self.rows) {
            let part = part.trim_matches(['.', '!', '?', '"', '\'', '`']);
            if let Some(row) = self
                .rows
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
            if let Some(row) = self.rows.iter().find(|r| r.job.eq_ignore_ascii_case(part)) {
                if allowed.contains(&row) {
                    add(row, "catalog job".into(), vec![], String::new());
                }
                continue;
            }
            let query = normalize(part);
            if let Some(choice) = policy::decide(&query, &self.votes, |name| {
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
        Ok(out)
    }

    pub fn browse(
        &self,
        stage: &str,
        system: Option<&str>,
        area: Option<&str>,
        with_deps: bool,
    ) -> Result<Vec<BrowseResult>, String> {
        self.validate_filters(system, area)?;
        if !self.stages.iter().any(|(s, _)| s == stage) {
            return Err(format!("unknown stage: {stage}"));
        }
        let mut results: Vec<&CatalogRow> = self
            .rows
            .iter()
            .filter(|r| {
                r.stage == stage
                    && system.is_none_or(|s| r.system == s)
                    && area.is_none_or(|a| r.area == a)
            })
            .collect();
        results.sort_by(|a, b| a.group.cmp(&b.group).then_with(|| a.order.cmp(&b.order)));
        Ok(results
            .into_iter()
            .map(|row| BrowseResult {
                row: row.clone(),
                dependencies: with_deps
                    .then(|| self.deps.get(&row.source).cloned())
                    .flatten(),
            })
            .collect())
    }
}

fn load_catalog_rows(root: &Path) -> Result<Vec<CatalogRow>, String> {
    let text = fs::read_to_string(root.join("catalog.json"))
        .map_err(|e| format!("failed to read catalog.json: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("failed to parse catalog.json: {e}"))
}

fn load_stages(root: &Path) -> Result<Vec<(String, StageInfo)>, String> {
    let text = fs::read_to_string(root.join("stages.json"))
        .map_err(|e| format!("failed to read stages.json: {e}"))?;
    let map: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(&text).map_err(|e| format!("failed to parse stages.json: {e}"))?;
    if map.keys().map(String::as_str).ne(STAGES) {
        return Err("stages.json must preserve the published stage keys and order".into());
    }
    map.into_iter()
        .map(|(slug, value)| {
            let info =
                serde_json::from_value(value).map_err(|e| format!("invalid stage {slug}: {e}"))?;
            Ok((slug, info))
        })
        .collect()
}

fn validate_invariants(
    rows: &[CatalogRow],
    stages: &[(String, StageInfo)],
    votes: &[Vote],
    deps: &HashMap<String, DepEntry>,
) -> Result<(), String> {
    static ID: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^eddie-[a-z0-9]+(-[a-z0-9]+)*$").unwrap());
    let mut ids = HashSet::from(["eddie-router"]);
    let mut sources = HashSet::new();
    for row in rows {
        if !ID.is_match(&row.id)
            || row.id.len() > 64
            || row.target != format!("skills/{}/SKILL.md", row.id)
            || !matches!(row.mode.as_str(), "local" | "optional-mcp")
            || !matches!(
                row.area.as_str(),
                "Organic" | "Paid ads" | "Shared creative" | "Specialized"
            )
            || !matches!(row.system.as_str(), "ootto" | "creative-claw" | "eddie")
            || !STAGES.contains(&row.stage.as_str())
            || row.job.trim().is_empty()
            || row.terms.is_empty()
            || row.terms.iter().any(|t| t.trim().is_empty())
            || !ids.insert(row.id.as_str())
            || !sources.insert(row.source.as_str())
            || !deps
                .get(&row.source)
                .is_some_and(|d| !d.needs.trim().is_empty())
        {
            return Err(format!(
                "invalid or duplicate route or missing requirements: {}",
                row.id
            ));
        }
    }
    if sources.len() != deps.len() {
        return Err("extra entries in dependencies.json".into());
    }
    policy::validate_sources(&sources)?;
    for vote in votes {
        if !sources.contains(vote.winner.as_str())
            || !vote.other.split(" + ").all(|s| sources.contains(s))
        {
            return Err(format!(
                "preference references unknown source: {}",
                vote.case
            ));
        }
    }
    for (slug, info) in stages {
        let items: Vec<_> = rows.iter().filter(|r| r.stage == *slug).collect();
        if !items.iter().any(|r| r.id == info.featured) {
            return Err(format!(
                "featured skill {} must belong to {slug}",
                info.featured
            ));
        }
        let mut seen = HashSet::new();
        for group in items.iter().map(|r| &r.group).filter(|g| seen.insert(*g)) {
            let mut members: Vec<_> = items
                .iter()
                .copied()
                .filter(|r| &r.group == group)
                .collect();
            members.sort_by_key(|r| r.order);
            for (index, row) in members.iter().enumerate() {
                if row.order != index {
                    return Err(format!("non-contiguous order for {} in {group}", row.id));
                }
            }
        }
    }
    Ok(())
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
            .chain(policy::aliases(&row.source).iter().copied());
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_loads_and_filters_browse_and_plan() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let catalog = Catalog::load(root).unwrap();
        let editing = catalog
            .browse("editing", Some("creative-claw"), None, true)
            .unwrap();
        assert!(!editing.is_empty());
        assert!(editing.iter().all(|r| {
            r.row.system == "creative-claw"
                && r.row.target.starts_with("skills/")
                && r.dependencies.is_some()
        }));
        let paid = catalog
            .browse("performance", None, Some("Paid ads"), false)
            .unwrap();
        assert_eq!(
            paid.iter()
                .map(|r| r.row.source.as_str())
                .collect::<HashSet<_>>(),
            HashSet::from([
                "creativeclaw-creative-test-planner",
                "creativeclaw-ad-variations",
                "creativeclaw-meta-ads-analyst",
                "creativeclaw-weekly-ad-optimizer"
            ])
        );
        assert!(catalog.browse("bogus", None, None, false).is_err());
        assert!(catalog.plan("hooks", Some("bogus"), None, false).is_err());
    }

    #[test]
    fn rejects_invalid_stage_keys() {
        let source = Path::new(env!("CARGO_MANIFEST_DIR"));
        let dir = std::env::temp_dir().join(format!("eddie-stages-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        for name in [
            "catalog.json",
            "stages.json",
            "preferences.json",
            "dependencies.json",
        ] {
            fs::copy(source.join(name), dir.join(name)).unwrap();
        }
        let stages = dir.join("stages.json");
        let text = fs::read_to_string(&stages).unwrap();
        fs::write(&stages, text.replacen("research", "../../escape", 1)).unwrap();
        assert!(Catalog::load(&dir).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
