use crate::route::CatalogRow;
use regex::Regex;
use serde::Deserialize;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

const START: &str = "<!-- workflow:start -->";
const END: &str = "<!-- workflow:end -->";

#[derive(Debug, Clone, Deserialize)]
pub struct StageInfo {
    pub title: String,
    pub question: String,
    pub description: String,
    pub handoff: String,
}

pub fn load_stages(root: &Path) -> Result<Vec<(String, StageInfo)>, String> {
    let text = fs::read_to_string(root.join("stages.json"))
        .map_err(|e| format!("failed to read stages.json: {e}"))?;
    let map: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(&text).map_err(|e| format!("failed to parse stages.json: {e}"))?;
    let mut out = Vec::with_capacity(map.len());
    for (k, v) in map {
        let info: StageInfo =
            serde_json::from_value(v).map_err(|e| format!("invalid stage {k}: {e}"))?;
        out.push((k, info));
    }
    Ok(out)
}

pub fn pages(root: &Path, rows: &[CatalogRow]) -> Result<Vec<(PathBuf, String)>, String> {
    let stages = load_stages(root)?;
    let row_stages: HashSet<&str> = rows.iter().map(|r| r.stage.as_str()).collect();
    let cfg_stages: HashSet<&str> = stages.iter().map(|(k, _)| k.as_str()).collect();
    if row_stages != cfg_stages {
        return Err("catalog stages do not match stages.json".to_string());
    }

    let handoff_re = Regex::new(r"(\.\./\d\d-[a-z]+/)\)").unwrap();
    let mut index = vec![
        "| Section | Start here when you’re asking… | Skills |".to_string(),
        "| --- | --- | ---: |".to_string(),
    ];
    let mut outputs: Vec<(PathBuf, String)> = Vec::new();

    for (idx, (slug, info)) in stages.iter().enumerate() {
        let i = idx + 1;
        let folder = format!("workflow/{i:02}-{slug}");
        let items: Vec<&CatalogRow> = rows.iter().filter(|r| r.stage == *slug).collect();
        let label = if slug != "operations" {
            format!("{i:02} · {}", info.title)
        } else {
            info.title.clone()
        };
        index.push(format!(
            "| [{label}]({folder}/README.md) | {} | {} |",
            info.question,
            items.len()
        ));

        let mut page = vec![
            "[Eddie](../../README.md) / [All sections](../README.md)".to_string(),
            String::new(),
            format!("# {}", info.title),
            String::new(),
            format!("**{}**", info.question),
            String::new(),
            info.description.clone(),
            String::new(),
        ];

        let mut seen_groups: Vec<&str> = Vec::new();
        for r in &items {
            if !seen_groups.contains(&r.group.as_str()) {
                seen_groups.push(r.group.as_str());
            }
        }
        for group in seen_groups {
            let mut members: Vec<&CatalogRow> =
                items.iter().copied().filter(|r| r.group == group).collect();
            members.sort_by_key(|r| r.order);
            for (expected_order, m) in members.iter().enumerate() {
                if m.order != expected_order {
                    return Err(format!(
                        "non-contiguous order in stage {slug}, group {group}: expected {expected_order}, got {}",
                        m.order
                    ));
                }
            }
            page.push(format!("## {group}"));
            page.push(String::new());
            page.push("| Task | System | Primary use | Eddie ID |".to_string());
            page.push("| --- | --- | --- | --- |".to_string());
            for r in members {
                let task = if r.target.starts_with("vendor/") {
                    format!("[{}](../../{})", r.job, r.target)
                } else {
                    format!("{} · plugin", r.job)
                };
                let provider = if r.system == "ootto" {
                    "Ootto"
                } else {
                    "Creative Claw"
                };
                page.push(format!(
                    "| {task} | {provider} | {} | `{}` |",
                    r.area, r.id
                ));
            }
            page.push(String::new());
        }

        let handoff = handoff_re.replace_all(&info.handoff, "${1}README.md)");
        page.push("## Handoff".to_string());
        page.push(String::new());
        page.push(handoff.into_owned());
        page.push(String::new());
        page.push(
            "Use the exact ID to select a guide. Plugin entries require a connected installation. For a recommendation, describe the task to the [router](../../skills/eddie-router/SKILL.md)."
                .to_string(),
        );
        page.push(String::new());

        outputs.push((root.join(&folder).join("README.md"), page.join("\n")));
    }

    let table = index.join("\n");
    outputs.push((
        root.join("workflow/README.md"),
        format!(
            "# [Eddie](../README.md) / Workflow\n\n{}\n",
            table.replace("](workflow/", "](")
        ),
    ));

    let home = root.join("README.md");
    let readme = fs::read_to_string(&home).map_err(|e| format!("failed to read README.md: {e}"))?;
    let (before, rest) = readme
        .split_once(START)
        .ok_or_else(|| "README.md missing <!-- workflow:start -->".to_string())?;
    let (_, after) = rest
        .split_once(END)
        .ok_or_else(|| "README.md missing <!-- workflow:end -->".to_string())?;
    outputs.push((home, format!("{before}{START}\n{table}\n{END}{after}")));

    Ok(outputs)
}

pub fn generate(root: &Path, rows: &[CatalogRow]) -> Result<usize, String> {
    let generated = pages(root, rows)?;
    let count = generated.len();
    for (path, content) in generated {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
        }
        fs::write(&path, content)
            .map_err(|e| format!("failed to write {}: {e}", path.display()))?;
    }
    Ok(count)
}
