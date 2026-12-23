use crate::route::CatalogRow;
use serde::Deserialize;
use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const START: &str = "<!-- workflow:start -->";
const END: &str = "<!-- workflow:end -->";

// Positions are part of published workflow URLs.
const STAGES: [&str; 9] = [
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

#[derive(Debug, Deserialize)]
pub struct StageInfo {
    title: String,
    featured: String,
    question: String,
    description: String,
    handoff: String,
}

pub fn load_stages(root: &Path) -> Result<Vec<(String, StageInfo)>, String> {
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

fn skill_link(row: &CatalogRow, prefix: &str) -> String {
    format!("[`{}`]({}{})", row.id, prefix, row.target)
}

fn stage_page(info: &StageInfo, items: &[&CatalogRow]) -> Result<String, String> {
    let mut page = vec![
        "[Eddie](../../README.md) / [Workflow](../README.md)".into(),
        format!("# {}", info.title),
        format!("**{}**\n\n{}", info.question, info.description),
        "Every skill starts locally. [Check tools and optional connections](../../docs/compatibility.md).".into(),
    ];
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
        page.push(guide_table(group, members, "../../"));
    }
    page.push(format!("## Handoff\n\n{}\n", info.handoff));
    Ok(page.join("\n\n"))
}

fn guide_table<'a>(
    heading: &str,
    rows: impl IntoIterator<Item = &'a CatalogRow>,
    prefix: &str,
) -> String {
    let mut table =
        format!("## {heading}\n\n| Deliverable | Eddie skill | Mode |\n| --- | --- | --- |");
    for row in rows {
        table.push_str(&format!(
            "\n| {} | {} | `{}` |",
            row.job,
            skill_link(row, prefix),
            row.mode
        ));
    }
    table
}

fn provider_page(title: &str, items: &[&CatalogRow]) -> String {
    let mut page = format!(
        "[Eddie](../README.md) / [Sources](sources.md)\n\n# {title}\n\n\
         {} Eddie guides grouped by primary use. Open a skill to work locally, or check [tool requirements](compatibility.md).\n",
        items.len()
    );
    for area in ["Organic", "Paid ads", "Shared creative", "Specialized"] {
        let members = items.iter().copied().filter(|r| r.area == area);
        page.push_str(&format!("\n{}\n", guide_table(area, members, "../")));
    }
    page
}

const COMPATIBILITY: &str = "\
[Eddie](../README.md) / [Workflow](../workflow/README.md)

# Compatibility

Every guide has a local path. Some produce a script, plan or prompt that needs a separate editor or renderer to become a media file. The Rust router recommends guides without running them.

## Open a skill

Open this checkout as the workspace in **Claude Code**, **Codex** or **Antigravity**. Ask the agent to read [the router](../skills/eddie-router/SKILL.md) or a specific `skills/<id>/SKILL.md` from the repository root. Keep the surrounding folders intact so relative links work. This path uses file access and plain Markdown. Automatic discovery, shell access and model availability depend on the host.

## Tool requirements

| Job | Local requirements |
| --- | --- |
| Browse or follow a guide | Markdown reader or a file-capable agent and the inputs specified in the guide |
| Run Eddie | Current stable Rust and Cargo. The first build may need network access to download crates. |
| [Mine hooks](../skills/eddie-ootto-hook-mining/SKILL.md) | Eddie and a CSV with separate opening and metric columns |
| [Cut a timeline](../skills/eddie-ffmpeg-timeline/SKILL.md) or [export files](../skills/eddie-platform-export/SKILL.md) | FFprobe and FFmpeg with libx264 and AAC encoders |
| [Check the render](../skills/eddie-rendered-video-qc/SKILL.md) | FFprobe, FFmpeg with the ebur128 filter, local playback, human review and a destination preview for safe zones |

Run `ffprobe -version`, `ffmpeg -encoders` and `ffmpeg -filters` to check your build. Media tools are separate from Eddie. If one is missing, report the unverified step and hand off the plan.

## Skill matrix

`local` uses supplied material and the tools specified by the guide. `optional-mcp` adds an optional Model Context Protocol connection. The `--local` flag still includes these guides because their instructions are on disk. A local guide says nothing about where your agent processes data. Confirm permission, rights and costs before sending anything to a service.

";

fn replace_router(readme: &str, router: &str) -> Result<String, String> {
    for marker in [START, END] {
        if readme.matches(marker).count() != 1 || !readme.lines().any(|line| line == marker) {
            return Err(format!("README.md needs exactly one {marker} line"));
        }
    }
    let (before, rest) = readme.split_once(START).unwrap();
    let (_, after) = rest
        .split_once(END)
        .ok_or("README.md workflow markers reversed")?;
    Ok(format!("{before}{START}\n{router}\n{END}{after}"))
}

pub fn pages(root: &Path, rows: &[CatalogRow]) -> Result<Vec<(PathBuf, String)>, String> {
    let stages = load_stages(root)?;
    if rows.iter().any(|r| !STAGES.contains(&r.stage.as_str())) {
        return Err("unknown catalog stage".into());
    }

    let mut outputs = Vec::new();
    let mut index = format!(
        "**{} task skills** · `local` uses supplied inputs · `optional-mcp` also supports a connector\n\n\
        | Stage | Try this first | Eddie skill | Mode |\n| --- | --- | --- | --- |\n",
        rows.len()
    );
    let mut matrix = COMPATIBILITY.to_string();
    for (idx, (slug, info)) in stages.iter().enumerate() {
        let i = idx + 1;
        let file = format!("workflow/{i:02}-{slug}/README.md");
        let items: Vec<_> = rows.iter().filter(|r| r.stage == *slug).collect();
        let pick = items
            .iter()
            .find(|r| r.id == info.featured)
            .ok_or_else(|| format!("featured skill {} must belong to {slug}", info.featured))?;
        index.push_str(&format!(
            "| [{i:02} · {}]({file}) ({}) | {} | {} | `{}` |\n",
            info.title,
            items.len(),
            pick.job,
            skill_link(pick, ""),
            pick.mode
        ));
        matrix.push_str(&format!("### [{}](../{file})\n\n", info.title));
        for mode in ["local", "optional-mcp"] {
            let links: Vec<_> = items
                .iter()
                .filter(|r| r.mode == mode)
                .map(|r| skill_link(r, "../"))
                .collect();
            if !links.is_empty() {
                matrix.push_str(&format!("**`{mode}`** · {}\n\n", links.join(" · ")));
            }
        }
        outputs.push((root.join(file), stage_page(info, &items)?));
    }
    outputs.push((
        root.join("docs/compatibility.md"),
        format!("{}\n", matrix.trim_end()),
    ));
    for (system, title) in [("ootto", "Ootto"), ("creative-claw", "Creative Claw")] {
        let items: Vec<_> = rows.iter().filter(|r| r.system == system).collect();
        outputs.push((
            root.join(format!("docs/{system}.md")),
            provider_page(title, &items),
        ));
    }
    outputs.push((
        root.join("workflow/README.md"),
        format!(
            "[Eddie](../README.md) / [Router](../skills/eddie-router/SKILL.md)\n\n# Workflow\n\n{}",
            index
                .replace("](workflow/", "](")
                .replace("](skills/", "](../skills/")
        ),
    ));

    let home = root.join("README.md");
    check_output(root, &home)?;
    let readme = fs::read_to_string(&home).map_err(|e| format!("failed to read README.md: {e}"))?;
    outputs.push((home, replace_router(&readme, index.trim_end())?));
    Ok(outputs)
}

fn check_output(root: &Path, path: &Path) -> Result<(), String> {
    for item in path.ancestors().take_while(|p| *p != root) {
        match fs::symlink_metadata(item) {
            Ok(m) if (item == path && m.is_file()) || (item != path && m.is_dir()) => {}
            Ok(_) => return Err(format!("unsafe output path: {}", item.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("cannot inspect {}: {e}", item.display())),
        }
    }
    Ok(())
}

pub fn generate(root: &Path, rows: &[CatalogRow]) -> Result<usize, String> {
    let generated = pages(root, rows)?;
    for (path, _) in &generated {
        check_output(root, path)?;
    }
    for (path, content) in &generated {
        fs::create_dir_all(path.parent().unwrap())
            .map_err(|e| format!("failed to create parent of {}: {e}", path.display()))?;
        // Replace each page without truncating hard links or leaving a partial file on error.
        let temp = path.with_extension(format!("md.{}.tmp", std::process::id()));
        let mut file = fs::File::create_new(&temp)
            .map_err(|e| format!("cannot create {}: {e}", temp.display()))?;
        if let Err(e) = file
            .write_all(content.as_bytes())
            .and_then(|_| fs::rename(&temp, path))
        {
            let _ = fs::remove_file(&temp);
            return Err(format!("failed to write {}: {e}", path.display()));
        }
    }
    Ok(generated.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_replace_a_single_ordered_pair_of_marker_lines() {
        let pair = format!("{START}\nold\n{END}");
        for bad in [
            format!("{END}\n{START}"),
            format!("{pair}\n{pair}"),
            format!("text {pair}"),
            START.to_string(),
        ] {
            assert!(replace_router(&bad, "new").is_err());
        }
        let readme = format!("top\n{pair}\nbottom\n");
        assert_eq!(
            replace_router(&readme, "new").unwrap(),
            readme.replace("old", "new")
        );
    }

    #[test]
    fn directory_regenerates_consistently_and_refuses_unsafe_destinations() {
        let source = Path::new(env!("CARGO_MANIFEST_DIR"));
        let rows = crate::route::load_catalog(source).unwrap();
        let dir = std::env::temp_dir().join(format!("eddie-pages-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        for name in ["README.md", "stages.json"] {
            fs::copy(source.join(name), dir.join(name)).unwrap();
        }
        let generated = pages(&dir, &rows).unwrap();
        generate(&dir, &rows).unwrap();
        assert_eq!(generated, pages(&dir, &rows).unwrap());
        for (path, content) in &generated {
            assert_eq!(&fs::read_to_string(path).unwrap(), content);
        }
        #[cfg(unix)]
        {
            let first = &generated[0].0;
            fs::write(first, "keep").unwrap();
            let last = dir.join("docs/creative-claw.md");
            fs::remove_file(&last).unwrap();
            std::os::unix::fs::symlink(first, &last).unwrap();
            assert!(generate(&dir, &rows).is_err());
            assert_eq!(fs::read_to_string(first).unwrap(), "keep");
            fs::remove_file(last).unwrap();
            fs::rename(dir.join("docs"), dir.join("saved")).unwrap();
            std::os::unix::fs::symlink(dir.join("saved"), dir.join("docs")).unwrap();
            assert!(generate(&dir, &rows).is_err());
        }
        let stages = dir.join("stages.json");
        let text = fs::read_to_string(&stages).unwrap();
        fs::write(stages, text.replacen("research", "../../escape", 1)).unwrap();
        assert!(load_stages(&dir).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
