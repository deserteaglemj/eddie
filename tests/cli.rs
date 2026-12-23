use std::process::{Command, Output};

fn run(args: &[&str], code: i32) -> Output {
    let out = Command::new(env!("CARGO_BIN_EXE_eddie"))
        .args(args)
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(code),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    out
}

#[test]
fn rejects_malformed_commands() {
    for args in [
        &["check", "extra"][..],
        &["directory", "--dry-run"],
        &["route", "--browse", "bogus"],
        &["route", "--system"],
        &["route", ""],
        &["route", "hooks", "--area", "bogus"],
        &["route", "hooks", "--browse", "review"],
        &[
            "hooks",
            "missing.csv",
            "--text",
            "Line",
            "--metric",
            "Views",
        ],
        &[
            "hooks",
            "missing.csv",
            "--text",
            "Line",
            "--text",
            "Line",
            "--metric",
            "Views",
        ],
    ] {
        run(args, 2);
    }
}

#[test]
fn local_route_returns_real_guide_and_requirements() {
    let out = run(&["route", "write a TikTok caption", "--local", "--deps"], 0);
    let rows: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(rows[0]["selected"], "skills/eddie-claw-post-copy/SKILL.md");
    assert!(
        rows[0]["dependencies"]["needs"]
            .as_str()
            .is_some_and(|v| !v.is_empty())
    );
    assert_eq!(
        run(&["route", "weather tomorrow", "--json"], 1).stdout,
        b"[]\n"
    );
}

#[test]
fn hooks_reads_only_named_columns() {
    let file = std::env::temp_dir().join(format!("eddie-test-{}.csv", std::process::id()));
    let mut csv = std::fs::File::create_new(&file).unwrap();
    std::io::Write::write_all(&mut csv, b"Line,Views,Other\nWhy now?,2K,unused\n").unwrap();
    drop(csv);
    let out = run(
        &[
            "hooks",
            file.to_str().unwrap(),
            "--text",
            "Line",
            "--metric",
            "Views",
        ],
        0,
    );
    std::fs::remove_file(file).unwrap();
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value[0]["value"], 2000.0);
    assert!(!String::from_utf8(out.stdout).unwrap().contains("unused"));
}

#[cfg(unix)]
#[test]
fn rejects_fifo_without_waiting_for_a_writer() {
    use std::time::{Duration, Instant};
    let pipe = std::env::temp_dir().join(format!("eddie-{}.fifo", std::process::id()));
    assert!(
        Command::new("mkfifo")
            .arg(&pipe)
            .status()
            .unwrap()
            .success()
    );
    let mut child = Command::new(env!("CARGO_BIN_EXE_eddie"))
        .arg("hooks")
        .arg(&pipe)
        .args(["--text", "Line", "--metric", "Views"])
        .spawn()
        .unwrap();
    let start = Instant::now();
    while child.try_wait().unwrap().is_none() && start.elapsed() < Duration::from_secs(3) {
        std::thread::sleep(Duration::from_millis(10));
    }
    let _ = child.kill();
    let result = child.wait().unwrap();
    std::fs::remove_file(pipe).unwrap();
    assert_eq!(result.code(), Some(2));
}
