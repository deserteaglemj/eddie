use crate::directory::pages;
use crate::route::Catalog;
use regex::Regex;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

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
    #[allow(dead_code)]
    local: bool,
}

fn files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let kind = entry.file_type().map_err(|e| e.to_string())?;
        if kind.is_dir() {
            if !matches!(
                entry.file_name().to_str(),
                Some(".git" | "target" | ".worktrees" | ".scratch")
            ) {
                files(&path, out)?;
            }
        } else if kind.is_file() {
            if path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("py"))
            {
                return Err(format!("unexpected Python helper in {}", path.display()));
            }
            out.push(path);
        } else {
            return Err(format!(
                "unexpected link or special file {}",
                path.display()
            ));
        }
    }
    Ok(())
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn notices(root: &Path, paths: &[PathBuf]) -> Result<(), String> {
    let mut manifest = String::new();
    let mut licenses: Vec<_> = paths
        .iter()
        .filter(|p| p.starts_with(root.join("vendor")))
        .collect();
    licenses.sort();
    if licenses.len() != 4 {
        return Err("expected four upstream license files".into());
    }
    for p in licenses {
        let hash = Sha256::digest(read(p)?);
        let rel = p
            .strip_prefix(root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        manifest.push_str(&format!("{hash:x}  {rel}\n"));
    }
    if read(&root.join("vendor.sha256"))? != manifest {
        return Err("vendor.sha256 differs from upstream notices".into());
    }
    Ok(())
}

fn guide(path: &Path, id: &str) -> Result<(), String> {
    let body = read(path)?;
    let mut lines = body.lines();
    if lines.next() != Some("---")
        || lines.next() != Some(&format!("name: {id}"))
        || !lines
            .next()
            .and_then(|l| l.strip_prefix("description: "))
            .is_some_and(|d| !d.trim().is_empty() && d.len() <= 1024 && !d.contains(": "))
        || lines.next() != Some("---")
        || !lines.any(|l| l.starts_with("# "))
    {
        return Err(format!("invalid skill header or missing body in {id}"));
    }
    for token in [
        "$ARGUMENTS",
        "CLAUDE_SKILL_DIR",
        "CLAUDE_PLUGIN_ROOT",
        "CLAUDE_SESSION_ID",
        "CLAUDE_PROJECT_DIR",
    ] {
        if body.contains(token) {
            return Err(format!("host-specific variable in {id}"));
        }
    }
    Ok(())
}

fn links(root: &Path, paths: &[PathBuf], ids: &HashSet<&str>) -> Result<(), String> {
    let link = Regex::new(r"\]\(([^)]*)\)").unwrap();
    let heading = Regex::new(r"(?m)^#+ (.+)$").unwrap();
    let reference = Regex::new(r"`(eddie-[a-z0-9-]+)`").unwrap();
    for path in paths
        .iter()
        .filter(|p| p.extension().is_some_and(|ext| ext == "md"))
    {
        let body = read(path)?;
        for cap in link.captures_iter(&body) {
            let url = &cap[1];
            if url.starts_with("https://") {
                continue;
            }
            let (file, anchor) = url
                .split_once('#')
                .map_or((url, None), |(f, a)| (f, Some(a)));
            let dest = if file.is_empty() {
                path.clone()
            } else {
                path.parent().unwrap().join(file)
            };
            if url.is_empty()
                || Path::new(file).is_absolute()
                || !dest.is_file()
                || !dest.canonicalize().is_ok_and(|p| p.starts_with(root))
            {
                return Err(format!(
                    "broken or external file link in {}: {url}",
                    path.display()
                ));
            }
            if let Some(a) = anchor {
                let content = read(&dest)?;
                if !heading
                    .captures_iter(&content)
                    .any(|h| h[1].to_lowercase().replace(' ', "-") == a)
                {
                    return Err(format!("broken anchor in {}: {url}", path.display()));
                }
            }
        }
        for c in reference.captures_iter(&body) {
            if !ids.contains(&c[1]) {
                return Err(format!("unknown skill {} in {}", &c[1], path.display()));
            }
        }
    }
    Ok(())
}

fn run_evals(root: &Path, catalog: &Catalog) -> Result<String, String> {
    let text = read(&root.join("evals/routing.json"))
        .map_err(|e| format!("cannot read routing fixtures: {e}"))?;
    let cases: Vec<Case> =
        serde_json::from_str(&text).map_err(|e| format!("invalid routing fixture: {e}"))?;
    let mut covered = HashSet::new();
    for case in &cases {
        let results = catalog.plan(
            &case.query,
            case.system.as_deref(),
            case.area.as_deref(),
            false,
        )?;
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
    if cases.is_empty() || catalog.votes().iter().any(|v| !covered.contains(&v.case)) {
        return Err("empty routing suite or untested preference".into());
    }
    Ok(format!(
        "PASS: {} routing cases and {} preference votes",
        cases.len(),
        catalog.votes().len()
    ))
}

pub fn run_all(root: &Path) -> Result<Vec<String>, String> {
    let root = &root.canonicalize().map_err(|e| e.to_string())?;
    let catalog = Catalog::load(root)?;
    let mut paths = Vec::new();
    files(root, &mut paths)?;
    notices(root, &paths)?;
    let mut ids = HashSet::from(["eddie-router"]);
    let router = "skills/eddie-router/SKILL.md";
    guide(&root.join(router), "eddie-router")?;
    let mut targets = HashSet::from([root.join(router)]);
    for r in catalog.rows() {
        ids.insert(&r.id);
        let path = root.join(&r.target);
        guide(&path, &r.id)?;
        targets.insert(path);
        for key in [&r.id, &r.source, &r.target] {
            let result = catalog.plan(key, None, None, false)?;
            if result.len() != 1 || result[0].selected != r.target || result[0].row != *r {
                return Err(format!("incorrect local route for {key}"));
            }
        }
    }
    for p in &paths {
        if p.file_name().is_some_and(|n| n == "SKILL.md") && !targets.contains(p) {
            return Err(format!("unlisted skill {}", p.display()));
        }
    }
    links(root, &paths, &ids)?;
    let mut listed = HashSet::new();
    for (stage, _) in catalog.stages() {
        listed.extend(
            catalog
                .browse(stage, None, None, false)?
                .into_iter()
                .map(|r| r.row.id),
        );
    }
    if listed.len() != catalog.rows().len() {
        return Err("missing local browse entries".into());
    }
    let eval = run_evals(root, &catalog)?;
    for (page, expected) in pages(root, &catalog)? {
        if read(&page)? != expected {
            return Err(format!(
                "stale {}: run cargo run -q -- directory",
                page.display()
            ));
        }
    }
    Ok(vec![
        format!(
            "PASS: {} native routes, router, requirements and exact local lookups",
            catalog.rows().len()
        ),
        eval,
        "PASS: local links, skill headers and license checksums".into(),
        "PASS: browse and generated directory".into(),
    ])
}
