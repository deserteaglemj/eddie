mod check;
mod directory;
mod hooks;
mod policy;
mod route;

use std::env;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn find_root() -> PathBuf {
    let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if cwd.join("catalog.json").is_file() {
        return cwd;
    }
    if let Ok(exe) = env::current_exe() {
        for ancestor in exe.ancestors() {
            if ancestor.join("catalog.json").is_file() {
                return ancestor.to_path_buf();
            }
        }
    }
    cwd
}

fn usage() {
    eprintln!(
        "Usage:\n  \
         eddie route <task> [--system ootto|creative-claw|eddie] [--area AREA] [--local] [--json] [--deps]\n  \
         eddie route --browse <stage> [--system ...] [--area ...] [--local] [--json] [--deps]\n  \
         eddie directory\n  \
         eddie check\n  \
         eddie hooks <csv_path> --text <col> --metric <col>"
    );
}

fn next_flag_value(args: &[String], i: &mut usize, flag: &str) -> Result<String, ExitCode> {
    *i += 1;
    match args.get(*i) {
        Some(v) if !v.starts_with('-') && !v.trim().is_empty() => Ok(v.clone()),
        _ => {
            eprintln!("missing value for {flag}");
            usage();
            Err(ExitCode::from(2))
        }
    }
}

fn run_route(root: &Path, args: &[String]) -> ExitCode {
    let rows = match route::load_catalog(root) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(2);
        }
    };
    let votes = match policy::load_votes(root) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(2);
        }
    };
    let deps = match policy::load_deps(root) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(2);
        }
    };

    let mut task: Option<String> = None;
    let mut browse_stage: Option<String> = None;
    let mut system: Option<String> = None;
    let mut area: Option<String> = None;
    let mut local = false;
    let mut as_json = false;
    let mut with_deps = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--browse" if browse_stage.is_none() => match next_flag_value(args, &mut i, "--browse")
            {
                Ok(v) => browse_stage = Some(v),
                Err(code) => return code,
            },
            "--system" if system.is_none() => match next_flag_value(args, &mut i, "--system") {
                Ok(v) => system = Some(v),
                Err(code) => return code,
            },
            "--area" if area.is_none() => match next_flag_value(args, &mut i, "--area") {
                Ok(v) => area = Some(v),
                Err(code) => return code,
            },
            "--local" => local = true,
            "--json" => as_json = true,
            "--deps" => with_deps = true,
            flag if flag.starts_with('-') => {
                eprintln!("unknown flag: {flag}");
                usage();
                return ExitCode::from(2);
            }
            val => {
                if task.is_some() {
                    eprintln!("unexpected argument: {val}");
                    return ExitCode::from(2);
                }
                task = Some(val.to_string());
            }
        }
        i += 1;
    }

    if task.as_ref().is_some_and(|s| s.trim().is_empty())
        || browse_stage.is_some() == task.is_some()
    {
        usage();
        return ExitCode::from(2);
    }

    if system
        .as_ref()
        .is_some_and(|s| !rows.iter().any(|r| r.system == *s))
        || area
            .as_ref()
            .is_some_and(|a| !rows.iter().any(|r| r.area == *a))
    {
        eprintln!("unknown system or area");
        return ExitCode::from(2);
    }
    if let Some(stage) = browse_stage {
        let valid_stages = match directory::load_stages(root) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::from(2);
            }
        };
        if !valid_stages.iter().any(|(s, _)| s == &stage) {
            eprintln!("unknown stage: {stage}");
            return ExitCode::from(2);
        }
        let results = route::browse(&stage, &rows, system.as_deref(), area.as_deref(), local);
        if as_json || with_deps {
            let values: Vec<serde_json::Value> = results
                .iter()
                .map(|r| {
                    let mut v = serde_json::to_value(r).unwrap();
                    if with_deps && let Some(d) = deps.get(&r.source) {
                        v["dependencies"] = serde_json::to_value(d).unwrap();
                    }
                    v
                })
                .collect();
            println!("{}", serde_json::to_string_pretty(&values).unwrap());
        } else if results.is_empty() {
            println!("No skills match these filters.");
        } else {
            for r in &results {
                println!("{} | {} | {} | {}", r.group, r.job, r.id, r.area);
            }
        }
        return if results.is_empty() {
            ExitCode::from(1)
        } else {
            ExitCode::SUCCESS
        };
    }

    let mut results = route::plan(
        task.as_deref().unwrap(),
        &rows,
        &votes,
        &deps,
        system.as_deref(),
        area.as_deref(),
        local,
    );
    if as_json || with_deps {
        if with_deps {
            for r in &mut results {
                r.dependencies = deps.get(&r.row.source).cloned();
            }
        }
        println!("{}", serde_json::to_string_pretty(&results).unwrap());
    } else if results.is_empty() {
        println!("No direct match. Try a catalog ID or split the request into tasks.");
    } else {
        for r in &results {
            let ev = if r.evidence.is_empty() {
                "unscored".to_string()
            } else {
                r.evidence.join(", ")
            };
            println!("{} | {} | {} | {}", r.row.id, r.reason, ev, r.selected);
            println!("   {} {}", r.needs, r.note);
        }
    }
    if results.is_empty() {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn run_hooks(args: &[String]) -> ExitCode {
    let mut csv_path: Option<String> = None;
    let mut text_col: Option<String> = None;
    let mut metric_col: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--text" if text_col.is_none() => match next_flag_value(args, &mut i, "--text") {
                Ok(v) => text_col = Some(v),
                Err(code) => return code,
            },
            "--metric" if metric_col.is_none() => match next_flag_value(args, &mut i, "--metric") {
                Ok(v) => metric_col = Some(v),
                Err(code) => return code,
            },
            val if !val.starts_with('-') && csv_path.is_none() => {
                csv_path = Some(val.to_string());
            }
            other => {
                eprintln!("unexpected argument: {other}");
                usage();
                return ExitCode::from(2);
            }
        }
        i += 1;
    }
    let (Some(path), Some(text), Some(metric)) = (csv_path, text_col, metric_col) else {
        usage();
        return ExitCode::from(2);
    };
    // Opening a named pipe can block before file.metadata() gets a chance to reject it.
    if !Path::new(&path).is_file() {
        eprintln!("Expected an existing regular CSV file");
        return ExitCode::from(2);
    }
    let file = match File::open(&path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("error opening {path}: {e}");
            return ExitCode::from(2);
        }
    };
    if !file
        .metadata()
        .is_ok_and(|m| m.is_file() && m.len() <= 32 * 1024 * 1024)
    {
        eprintln!("Expected a regular CSV up to 32 MiB");
        return ExitCode::from(2);
    }
    match hooks::analyze(file, &text, &metric) {
        Ok(rows) => {
            println!("{}", serde_json::to_string_pretty(&rows).unwrap());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}

fn main() -> ExitCode {
    let Ok(args) = env::args_os()
        .skip(1)
        .map(|a| a.into_string())
        .collect::<Result<Vec<_>, _>>()
    else {
        eprintln!("Expected UTF-8 arguments");
        return ExitCode::from(2);
    };
    let root = find_root();
    match args.first().map(String::as_str) {
        Some("route") => run_route(&root, &args[1..]),
        Some("check") if args.len() == 1 => match check::run_all(&root) {
            Ok(lines) => {
                for line in lines {
                    println!("{line}");
                }
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("FAIL: {e}");
                ExitCode::from(1)
            }
        },
        Some("directory") if args.len() == 1 && Path::new("catalog.json").is_file() => {
            let rows = match route::load_catalog(&root) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::from(2);
                }
            };
            match directory::generate(&root, &rows) {
                Ok(n) => {
                    println!("Generated {n} workflow files.");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::from(1)
                }
            }
        }
        Some("hooks") => run_hooks(&args[1..]),
        _ => {
            usage();
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_integrity_and_routing_suite() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let report = check::run_all(&root).expect("integrity suite should pass");
        assert_eq!(report.len(), 4);
    }

    #[test]
    fn hook_classifier_matches_expected_patterns() {
        assert_eq!(hooks::pattern_of("You're using Claude wrong"), "contrarian");
        assert_eq!(hooks::pattern_of("5 skills nobody is using"), "listicle");
        assert_eq!(
            hooks::power_words("5 skills nobody is using"),
            vec!["nobody".to_string()]
        );
    }
}
