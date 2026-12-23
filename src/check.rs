use crate::directory::{load_stages, pages};
use crate::hooks::analyze;
use crate::policy::{load_deps, load_votes};
use crate::route::{browse, load_catalog, lookup, plan};
use regex::Regex;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

fn walk_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries =
        fs::read_dir(dir).map_err(|e| format!("failed to read {}: {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("dir entry error: {e}"))?;
        let path = entry.path();
        if path.is_dir() {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name == ".git" || name == "target" {
                continue;
            }
            walk_files(&path, out)?;
        } else if path.is_file() {
            out.push(path);
        }
    }
    Ok(())
}

fn rel_posix(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn sha256_hex(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| format!("failed to read {}: {e}", path.display()))?;
    let digest = Sha256::digest(&bytes);
    Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}

pub fn run_all(root: &Path) -> Result<Vec<String>, String> {
    let rows = load_catalog(root)?;
    let votes = load_votes(root)?;
    let deps = load_deps(root)?;
    let stages = load_stages(root)?;

    let mut summary = Vec::new();

    // 1. Catalog counts, uniqueness, IDs, targets, provider docs
    let unique_ids: HashSet<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    let unique_targets: HashSet<&str> = rows.iter().map(|r| r.target.as_str()).collect();
    if rows.len() != 101 || unique_ids.len() != 101 || unique_targets.len() != 101 {
        return Err(format!(
            "catalog uniqueness mismatch: rows={}, ids={}, targets={}",
            rows.len(),
            unique_ids.len(),
            unique_targets.len()
        ));
    }

    let mut vendor_files = Vec::new();
    walk_files(&root.join("vendor"), &mut vendor_files)?;
    let local_skills: HashSet<String> = vendor_files
        .iter()
        .map(|p| rel_posix(root, p))
        .filter(|rel| {
            let parts: Vec<&str> = rel.split('/').collect();
            parts.len() == 5 && parts[0] == "vendor" && parts[2] == "skills" && parts[4] == "SKILL.md"
        })
        .collect();
    if local_skills.len() != 92 {
        return Err(format!("expected 92 local skills, got {}", local_skills.len()));
    }
    let catalog_local: HashSet<String> = rows
        .iter()
        .filter(|r| r.target.starts_with("vendor/"))
        .map(|r| r.target.clone())
        .collect();
    if local_skills != catalog_local {
        return Err("catalog local targets do not match vendor/*/skills/*/SKILL.md".to_string());
    }

    let id_re = Regex::new(r"^eddie-[a-z0-9-]+$").unwrap();
    let mut doc_cache: HashMap<String, String> = HashMap::new();
    for r in &rows {
        let by_id = lookup(&r.id, &rows, &votes, &deps, None, None);
        let by_source = lookup(&r.source, &rows, &votes, &deps, None, None);
        if by_id.as_slice() != [r.clone()] || by_source.as_slice() != [r.clone()] {
            return Err(format!("exact lookup failed for {} / {}", r.id, r.source));
        }
        if !id_re.is_match(&r.id) {
            return Err(format!("invalid Eddie ID: {}", r.id));
        }
        let valid_target =
            local_skills.contains(&r.target) || r.target == format!("creative-claw:{}", r.source);
        if !valid_target {
            return Err(format!("invalid target for {}: {}", r.id, r.target));
        }
        let doc = doc_cache.entry(r.system.clone()).or_insert_with(|| {
            fs::read_to_string(root.join("docs").join(format!("{}.md", r.system)))
                .unwrap_or_default()
        });
        let section_hdr = format!("## {}\n", r.area);
        let section = doc
            .split(&section_hdr)
            .nth(1)
            .and_then(|s| s.split("\n## ").next())
            .ok_or_else(|| format!("missing section {} in docs/{}.md", r.area, r.system))?;
        let found = section
            .lines()
            .any(|line| line.contains(&r.id) && line.contains(&r.target) && line.contains(&r.job));
        if !found {
            return Err(format!("missing index entry for {} in docs/{}.md", r.id, r.system));
        }
    }

    // 2. Vendor SHA-256 manifest
    let mut actual_hashes: HashMap<String, String> = HashMap::new();
    for p in &vendor_files {
        actual_hashes.insert(rel_posix(root, p), sha256_hex(p)?);
    }
    let manifest = fs::read_to_string(root.join("vendor.sha256"))
        .map_err(|e| format!("failed to read vendor.sha256: {e}"))?;
    let mut expected_hashes: HashMap<String, String> = HashMap::new();
    for line in manifest.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let (h, p) = line
            .split_once("  ")
            .ok_or_else(|| format!("malformed vendor.sha256 line: {line}"))?;
        expected_hashes.insert(p.to_string(), h.to_string());
    }
    if actual_hashes != expected_hashes {
        return Err("vendor.sha256 mismatch: vendored files were altered".to_string());
    }

    // 3. Markdown links, anchors, and backticked Eddie IDs outside vendor/
    let mut all_files = Vec::new();
    walk_files(root, &mut all_files)?;
    let link_re = Regex::new(r"\]\(([^)]+)\)").unwrap();
    let heading_re = Regex::new(r"(?m)^#+ (.+)$").unwrap();
    let id_ref_re = Regex::new(r"`(eddie-[a-z0-9-]+)`").unwrap();

    for page in all_files.iter().filter(|p| {
        p.extension().and_then(|e| e.to_str()) == Some("md")
            && !rel_posix(root, p).starts_with("vendor/")
    }) {
        let body =
            fs::read_to_string(page).map_err(|e| format!("failed to read {}: {e}", page.display()))?;
        for cap in link_re.captures_iter(&body) {
            let link = &cap[1];
            if link.starts_with("https://") || link.starts_with("http://") {
                continue;
            }
            let (path_part, anchor) = match link.split_once('#') {
                Some((p, a)) => (p, Some(a)),
                None => (link, None),
            };
            let dest = if path_part.is_empty() {
                page.clone()
            } else {
                page.parent().unwrap_or(root).join(path_part)
            };
            if !dest.is_file() {
                return Err(format!(
                    "broken link in {}: {link}",
                    rel_posix(root, page)
                ));
            }
            if let Some(a) = anchor {
                let dest_body = fs::read_to_string(&dest).unwrap_or_default();
                let anchors: Vec<String> = heading_re
                    .captures_iter(&dest_body)
                    .map(|c| c[1].to_lowercase().replace(' ', "-"))
                    .collect();
                if !anchors.iter().any(|h| h == a) {
                    return Err(format!(
                        "broken anchor #{a} in {} -> {link}",
                        rel_posix(root, page)
                    ));
                }
            }
        }
        for cap in id_ref_re.captures_iter(&body) {
            let key = &cap[1];
            if !unique_ids.contains(key) {
                return Err(format!(
                    "unknown Eddie ID `{key}` in {}",
                    rel_posix(root, page)
                ));
            }
        }
    }

    // 4. Lookup regression cases
    let lookup_cases: &[(&str, &[&str])] = &[
        ("mine comments for content ideas", &["comment-mining"]),
        ("reply to comments", &["comment-responder"]),
        ("analyze historical hooks", &["hook-mining"]),
        ("write new hooks", &["viral-hook-writer"]),
        (
            "edit existing footage and add subtitles",
            &["creativeclaw-edit-media", "creativeclaw-captions"],
        ),
        ("opening titles", &["on-screen-text-writer"]),
        ("post caption", &["creativeclaw-post-copy"]),
        ("organic retention", &["analytics-readout"]),
        ("organic report", &["social-analytics-report"]),
        ("review Meta ads ROAS", &["creativeclaw-meta-ads-analyst"]),
        ("paid social brief", &["paid-social-brief"]),
        ("plan an ad test", &["creativeclaw-creative-test-planner"]),
        ("launch a campaign and increase spend", &[]),
        ("weather tomorrow", &[]),
    ];
    for (query, expected) in lookup_cases {
        let actual: Vec<String> = lookup(query, &rows, &votes, &deps, None, None)
            .into_iter()
            .map(|r| r.source)
            .collect();
        let exp: Vec<String> = expected.iter().map(|s| (*s).to_string()).collect();
        if actual != exp {
            return Err(format!(
                "lookup mismatch for `{query}`: expected {exp:?}, got {actual:?}"
            ));
        }
    }
    if !lookup("meta ads", &rows, &votes, &deps, Some("ootto"), None).is_empty() {
        return Err("expected empty result for meta ads with system=ootto".to_string());
    }
    if !lookup("historical hooks", &rows, &votes, &deps, None, Some("Paid ads")).is_empty() {
        return Err("expected empty result for historical hooks with area=Paid ads".to_string());
    }
    summary.push(format!(
        "PASS: 101 IDs and sources, {} file hashes, index entries, links, {} prompts and 2 filters",
        actual_hashes.len(),
        lookup_cases.len()
    ));

    // 5. Dependency & audit verification
    let row_sources: HashSet<&str> = rows.iter().map(|r| r.source.as_str()).collect();
    let dep_sources: HashSet<&str> = deps.keys().map(String::as_str).collect();
    if row_sources != dep_sources {
        return Err("dependencies.json keys do not match catalog sources".to_string());
    }
    let wf_re = Regex::new(r#""name": "([\w-]+)""#).unwrap();
    for r in &rows {
        let dep = &deps[&r.source];
        if dep.needs.is_empty() {
            return Err(format!("empty needs for {}", r.source));
        }
        if !dep.related.iter().all(|rel| deps.contains_key(rel)) {
            return Err(format!("unknown related skill in {}", r.source));
        }
        if !dep.files.iter().all(|f| root.join(f).is_file()) {
            return Err(format!("missing dependency file for {}", r.source));
        }
        if r.system == "creative-claw" && dep.plugin_refs.is_empty() {
            return Err(format!("missing plugin_refs for {}", r.source));
        }
        if r.target.starts_with("vendor/") {
            let p = root.join(&r.target);
            let content = fs::read_to_string(&p)
                .map_err(|e| format!("failed to read {}: {e}", p.display()))?;
            let name_re = Regex::new(&format!(r"(?m)^name: *{} *$", regex::escape(&r.source))).unwrap();
            if !name_re.is_match(&content) {
                return Err(format!("frontmatter name mismatch in {}", r.target));
            }
            for cap in link_re.captures_iter(&content) {
                let mut loc = cap[1].to_string();
                if loc.starts_with("http") || loc.starts_with('#') || loc.starts_with("mailto:") {
                    continue;
                }
                if r.source == "competitor-teardown" {
                    loc = loc.replace("agent-\nreach", "agent-reach");
                }
                if !p.parent().unwrap().join(&loc).is_file() {
                    return Err(format!("broken vendor link in {}: {loc}", r.source));
                }
            }
            for cap in wf_re.captures_iter(&content) {
                let wf = &cap[1];
                let ok = dep.workflow.as_deref() == Some(wf)
                    || dep.if_singing.as_deref() == Some(wf);
                if !ok {
                    return Err(format!("undeclared workflow `{wf}` in {}", r.source));
                }
            }
        }
    }
    let total_guides: HashSet<&str> = deps
        .values()
        .flat_map(|d| d.guides.iter().map(String::as_str))
        .collect();
    let total_tools: HashSet<&str> = deps
        .values()
        .flat_map(|d| d.tools.iter().map(String::as_str))
        .collect();
    if total_guides.len() != 204 || total_tools.len() != 92 {
        return Err(format!(
            "guide/tool count mismatch: guides={}, tools={}",
            total_guides.len(),
            total_tools.len()
        ));
    }

    let vote_cases: HashSet<&str> = votes.iter().map(|v| v.case.as_str()).collect();
    if votes.len() != 15 || vote_cases.len() != 15 {
        return Err(format!("expected 15 unique votes, got {}", votes.len()));
    }
    for v in &votes {
        if !deps.contains_key(&v.winner)
            || !v.other.split(" + ").all(|n| deps.contains_key(n))
            || !matches!(v.margin.as_str(), "slightly" | "significantly")
        {
            return Err(format!("invalid vote entry: {}", v.case));
        }
    }

    let expected_votes: &[(&str, &str, &[&str])] = &[
        (
            "write five alternative opening titles",
            "creativeclaw-ad-copy",
            &["LAB-001", "LAB-29ce3b67", "LAB-R03"],
        ),
        (
            "design a cover concept",
            "cover-thumbnail-brief",
            &["LAB-PLAY-01", "TEN-01"],
        ),
        (
            "make subtitles easy to read on mute",
            "creativeclaw-captions",
            &["LAB-PLAY-02", "TEN-03"],
        ),
        (
            "one opening title to guess the winner",
            "viral-hook-writer",
            &["TEN-02"],
        ),
        (
            "make a four-card carousel",
            "creativeclaw-static-ads",
            &["TEN-04"],
        ),
        ("sequence Instagram stories", "story-sequencer", &["TEN-05"]),
        ("write a TikTok caption", "creativeclaw-post-copy", &["TEN-06"]),
        ("draft a pinned comment", "cta-writer", &["TEN-07"]),
        (
            "plan a twelve-second storyboard",
            "creativeclaw-plan-video",
            &["TEN-08"],
        ),
        (
            "draft a creator script",
            "creativeclaw-create-ugc-ad",
            &["TEN-09"],
        ),
        (
            "plan the next experiment",
            "creativeclaw-creative-test-planner",
            &["TEN-10"],
        ),
    ];
    let mut seen_cases: HashSet<String> = HashSet::new();
    for (task, winner, ids) in expected_votes {
        let res = plan(task, &rows, &votes, &deps, None, None, false);
        let exp_ids: Vec<String> = ids.iter().map(|s| (*s).to_string()).collect();
        if res.len() != 1 || res[0].row.source != *winner || res[0].evidence != exp_ids {
            return Err(format!("preference regression failed for `{task}`: {res:?}"));
        }
        seen_cases.extend(res[0].evidence.iter().cloned());
    }
    if seen_cases.len() != vote_cases.len() {
        return Err("not all preference cases were exercised".to_string());
    }

    let adjacent: &[(&str, &[&str])] = &[
        ("script a TikTok Shop video", &["creativeclaw-create-ugc-ad"]),
        ("plan the next A/B test", &["creativeclaw-creative-test-planner"]),
        ("make a content calendar", &["content-calendar"]),
        ("plan scenes and shots", &["creativeclaw-plan-video"]),
        ("write a game-show hook", &["viral-hook-writer"]),
        ("sales focused hook", &["creativeclaw-ad-copy"]),
        ("render a cover", &["creativeclaw-thumbnail"]),
        ("write an editorial cue", &["on-screen-text-writer"]),
        ("make a carousel outline", &["carousel-builder"]),
        ("write a TikTok caption and hashtags", &["caption-and-hashtags"]),
        ("reply to comments", &["comment-responder"]),
        ("analyze historical hooks", &["hook-mining"]),
        ("mine my comments", &["comment-mining"]),
        ("review organic performance", &["analytics-readout"]),
        ("brief a creator", &["ugc-creator-brief"]),
        ("analyze meta performance", &["creativeclaw-meta-ads-analyst"]),
        ("launch the campaign", &[]),
        ("tell me the time", &[]),
        (
            "add subtitles then write a post caption",
            &["creativeclaw-captions", "creativeclaw-post-copy"],
        ),
        (
            "analyze organic performance and plan the next experiment",
            &["analytics-readout", "creativeclaw-creative-test-planner"],
        ),
        (
            "write a game hook then storyboard the cut",
            &["viral-hook-writer", "creativeclaw-plan-video"],
        ),
        (
            "mine comments and analyze historical hooks",
            &["comment-mining", "hook-mining"],
        ),
    ];
    for (task, expected) in adjacent {
        let actual: Vec<String> = plan(task, &rows, &votes, &deps, None, None, false)
            .into_iter()
            .map(|r| r.row.source)
            .collect();
        let exp: Vec<String> = expected.iter().map(|s| (*s).to_string()).collect();
        if actual != exp {
            return Err(format!(
                "adjacent mismatch for `{task}`: expected {exp:?}, got {actual:?}"
            ));
        }
    }

    // 6. Overrides and local fallback checks
    let first_source = |res: &[crate::route::RouteResult], label: &str| -> Result<String, String> {
        res.first()
            .map(|r| r.row.source.clone())
            .ok_or_else(|| format!("{label}: expected a match, got empty"))
    };
    assert_eq_err(
        &first_source(
            &plan("write a TikTok caption", &rows, &votes, &deps, None, None, true),
            "local caption fallback",
        )?,
        "caption-and-hashtags",
        "local caption fallback",
    )?;
    assert_eq_err(
        &first_source(
            &plan("design a cover", &rows, &votes, &deps, Some("creative-claw"), None, false),
            "creative-claw cover filter",
        )?,
        "creativeclaw-thumbnail",
        "creative-claw cover filter",
    )?;
    if !plan("eddie-claw-post-copy", &rows, &votes, &deps, None, None, true).is_empty() {
        return Err("plugin-only ID should be excluded under --local".to_string());
    }
    let explicit_id = plan("eddie-ootto-carousel-builder", &rows, &votes, &deps, None, None, false);
    assert_eq_err(
        explicit_id
            .first()
            .ok_or("explicit ID returned empty")?
            .reason
            .as_str(),
        "explicit",
        "explicit ID reason",
    )?;
    let explicit_path = plan(
        "vendor/ootto/skills/carousel-builder/SKILL.md",
        &rows,
        &votes,
        &deps,
        None,
        None,
        false,
    );
    assert_eq_err(
        explicit_path
            .first()
            .ok_or("explicit vendor path returned empty")?
            .reason
            .as_str(),
        "explicit",
        "explicit vendor path reason",
    )?;
    if !plan("make a carousel", &rows, &votes, &deps, None, None, true)
        .first()
        .ok_or("local carousel returned empty")?
        .selected
        .starts_with("vendor/")
    {
        return Err("local carousel should select vendor path".to_string());
    }
    if !plan("make a carousel", &rows, &votes, &deps, None, None, false)
        .first()
        .ok_or("connected carousel returned empty")?
        .selected
        .starts_with("creative-claw:")
    {
        return Err("connected carousel should select creative-claw plugin".to_string());
    }

    // 7. Hook CSV adapter checks
    let ok_csv = "Line,Plays\nTea?,44\nWhich wins?,1.2K\n";
    let parsed = analyze(Cursor::new(ok_csv), "Line", "Plays")?;
    if (parsed[0].value - 1200.0).abs() > f64::EPSILON {
        return Err(format!("expected 1200.0, got {}", parsed[0].value));
    }
    for bad in [
        "Post ID,Views\n12345678901234567,40",
        "Line,Views\n12345678901234567,40",
        "Line,Views\nGuess who?,",
        "Line,Views\nGuess who?,unknown",
    ] {
        let col = if bad.starts_with("Post ID") {
            "Post ID"
        } else {
            "Line"
        };
        if analyze(Cursor::new(bad), col, "Views").is_ok() {
            return Err(format!("expected CSV rejection for: {bad}"));
        }
    }
    summary.push(
        "PASS: 101 dependency entries, 15 reviews, 11 task groups, 22 adjacent prompts, 6 overrides, 5 CSV cases"
            .to_string(),
    );

    // 8. Generated workflow pages in sync
    for (page, expected) in pages(root, &rows)? {
        let actual = fs::read_to_string(&page)
            .map_err(|e| format!("missing generated page {}: {e}", page.display()))?;
        if actual != expected {
            return Err(format!(
                "Out of date: {}. Regenerate with `cargo run -- directory`",
                rel_posix(root, &page)
            ));
        }
    }
    summary.push("PASS: workflow navigation and generated pages".to_string());

    // 9. Browse completeness and filters
    let mut listed: Vec<String> = stages
        .iter()
        .flat_map(|(stage, _)| {
            browse(stage, &rows, None, None, false)
                .into_iter()
                .map(|r| r.id)
        })
        .collect();
    listed.sort();
    let mut all_ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
    all_ids.sort();
    if listed != all_ids {
        return Err("browse does not list all 101 skills exactly once".to_string());
    }
    for r in browse("editing", &rows, Some("creative-claw"), None, true) {
        if r.system != "creative-claw" || !r.target.starts_with("vendor/") {
            return Err(format!("browse filter failed on {}", r.id));
        }
    }
    let paid_perf: HashSet<String> = browse("performance", &rows, None, Some("Paid ads"), false)
        .into_iter()
        .map(|r| r.source)
        .collect();
    let exp_paid: HashSet<String> = [
        "creativeclaw-creative-test-planner",
        "creativeclaw-ad-variations",
        "creativeclaw-meta-ads-analyst",
        "creativeclaw-weekly-ad-optimizer",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    if paid_perf != exp_paid {
        return Err(format!("paid performance filter mismatch: {paid_perf:?}"));
    }
    summary.push(
        "PASS: browse lists all 101 skills exactly once and respects provider, local and area filters"
            .to_string(),
    );

    Ok(summary)
}

fn assert_eq_err(actual: &str, expected: &str, label: &str) -> Result<(), String> {
    if actual != expected {
        return Err(format!("{label}: expected `{expected}`, got `{actual}`"));
    }
    Ok(())
}
