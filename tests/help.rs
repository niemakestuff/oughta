mod common;

use common::oughta;
use predicates::str::contains;

#[test]
fn help_lists_topics_and_prints_them() {
    let dir = tempfile::tempdir().unwrap();
    oughta(dir.path())
        .arg("help")
        .assert()
        .success()
        .stdout(contains("`contract`"));
    oughta(dir.path())
        .args(["help", "contract"])
        .assert()
        .success()
        .stdout(contains("oughta` hashes your rig folder"));
    oughta(dir.path())
        .args(["help", "e0101"])
        .assert()
        .success()
        .stdout(contains("# E0101"));
    oughta(dir.path())
        .args(["help", "run"])
        .assert()
        .success()
        .stdout(contains("--skip-cue"));
    oughta(dir.path())
        .args(["help", "nope"])
        .assert()
        .code(2)
        .stderr(contains("E0105"));
}

#[test]
fn json_errors_include_the_code() {
    let dir = common::project();
    let out = oughta(dir.path())
        .args(["status", "nope", "--format", "json"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["error"]["code"], "E0102");
    assert!(v["error"]["message"].as_str().unwrap().contains("nope"));
}

/// Every `oughta COMMAND --flag` mentioned in the README and docs exists in the CLI.
#[test]
fn help_mentions_only_real_commands_and_flags() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = tempfile::tempdir().unwrap();
    let mut help: std::collections::HashMap<String, String> = Default::default();
    let commands = ["init", "run", "drill", "status", "lock", "history", "help"];
    let mut files = vec![root.join("README.md")];
    let mut stack = vec![root.join("docs")];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "md") {
                files.push(p);
            }
        }
    }
    let mut problems = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        for line in text.lines() {
            let mut rest = line;
            while let Some(at) = rest.find("oughta ") {
                let after = &rest[at + 7..];
                rest = after;
                let words: Vec<&str> = after
                    .split(['`', '"', ')', '|', ';'])
                    .next()
                    .unwrap_or("")
                    .split_whitespace()
                    .collect();
                let Some(cmd) = words.first() else { continue };
                if !cmd.chars().all(|c| c.is_ascii_lowercase()) || cmd.len() < 3 {
                    continue;
                }
                let looks_like_command =
                    words.len() > 1 || line.contains(&format!("`oughta {cmd}"));
                if !commands.contains(cmd) {
                    if looks_like_command && line.contains(&format!("`oughta {cmd}")) {
                        problems.push(format!("{}: unknown command `{cmd}`", file.display()));
                    }
                    continue;
                }
                let h = help.entry(cmd.to_string()).or_insert_with(|| {
                    let out = oughta(dir.path()).args(["help", cmd]).output().unwrap();
                    String::from_utf8_lossy(&out.stdout).into_owned()
                });
                for w in &words[1..] {
                    let flag = w
                        .split('=')
                        .next()
                        .unwrap()
                        .trim_end_matches([',', '.', ':']);
                    if flag.starts_with("--") && !h.contains(flag) {
                        problems.push(format!("{}: `oughta {cmd}` has no {flag}", file.display()));
                    }
                }
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// Agents are reminded they can report feedback on oughta itself, wherever they start.
#[test]
fn agents_are_reminded_to_leave_feedback() {
    let dir = tempfile::tempdir().unwrap();
    for topic in [None, Some("agents")] {
        let mut cmd = oughta(dir.path());
        cmd.arg("help");
        if let Some(t) = topic {
            cmd.arg(t);
        }
        cmd.assert()
            .success()
            .stdout(contains("oughta help feedback"));
    }
    oughta(dir.path())
        .args(["init", "--agents-md", "yes", "--ci-setup", "none"])
        .assert()
        .success();
    let agents_md = std::fs::read_to_string(dir.path().join("AGENTS.md")).unwrap();
    assert!(agents_md.contains("`oughta help feedback`"), "{agents_md}");
    oughta(dir.path())
        .args(["help", "feedback"])
        .assert()
        .success()
        .stdout(contains("https://github.com/niemakestuff/oughta"));
}
