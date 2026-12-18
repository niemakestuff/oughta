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
    for command in ["run", "drill", "status", "history"] {
        let out = oughta(dir.path())
            .args([command, "nope", "--format", "json"])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2));
        // One line on stdout: the code, and the message after it.
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert_eq!(stdout.lines().count(), 1, "{command}: {stdout}");
        let v: serde_json::Value = serde_json::from_str(&stdout).unwrap();
        let message = "`nope` is not an ought in the spec. Run `oughta status` to list the oughts";
        assert_eq!(
            v,
            serde_json::json!({ "error": { "code": "E0102", "message": message } }),
            "{command}"
        );
        // The whole message on stderr.
        assert_eq!(
            String::from_utf8_lossy(&out.stderr),
            format!("E0102: {message}\n"),
            "{command}"
        );
    }
}

/// Every `oughta COMMAND --flag` mentioned in the README and docs exists in the CLI.
#[test]
fn help_mentions_only_real_commands_and_flags() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = tempfile::tempdir().unwrap();
    let mut help: std::collections::HashMap<String, Vec<String>> = Default::default();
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
        let mut in_code = false;
        for line in text.lines() {
            if line.trim_start().starts_with("```") {
                in_code = !in_code;
                continue;
            }
            // In a code block, a line that starts with `oughta WORD` is a command.
            if in_code
                && let Some(cmd) = line
                    .trim_start()
                    .strip_prefix("oughta ")
                    .and_then(|r| r.split_whitespace().next())
                && cmd.chars().all(|c| c.is_ascii_lowercase())
                && !commands.contains(&cmd)
            {
                problems.push(format!("{}: unknown command `{cmd}`", file.display()));
            }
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
                let flags = help.entry(cmd.to_string()).or_insert_with(|| {
                    let out = oughta(dir.path()).args([cmd, "--help"]).output().unwrap();
                    let mut flags = flags_of(&String::from_utf8_lossy(&out.stdout));
                    flags.extend(["-h", "--help", "-V", "--version"].map(String::from));
                    flags
                });
                for w in &words[1..] {
                    let flag = w
                        .split('=')
                        .next()
                        .unwrap()
                        .trim_end_matches([',', '.', ':']);
                    if flag.starts_with('-') && flag.len() > 1 && !flags.iter().any(|f| f == flag) {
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

/// The flags in clap's `Options:` block of a command's help, without -h/--help and -V/--version.
fn flags_of(help: &str) -> Vec<String> {
    let mut flags = Vec::new();
    let mut inside = false;
    for line in help.lines() {
        if line.trim() == "Options:" {
            inside = true;
            continue;
        }
        if !inside {
            continue;
        }
        if line.trim().is_empty() || !line.starts_with(' ') {
            inside = false;
            continue;
        }
        for word in line.split_whitespace() {
            if word.starts_with('<') {
                continue;
            }
            if !word.starts_with('-') {
                break;
            }
            let flag = word.trim_end_matches(',');
            if !["-h", "--help", "-V", "--version"].contains(&flag) {
                flags.push(flag.to_string());
            }
        }
    }
    flags.sort();
    flags
}

#[test]
fn commands_and_flags_are_exactly_these() {
    let dir = tempfile::tempdir().unwrap();
    let listing = oughta(dir.path()).arg("help").output().unwrap();
    assert!(listing.status.success());
    let listing = String::from_utf8(listing.stdout).unwrap();
    let mut commands = Vec::new();
    let mut inside = false;
    for line in listing.lines() {
        if let Some(title) = line.strip_prefix("## ") {
            inside = title.trim() == "Commands";
        } else if inside && let Some(rest) = line.trim().strip_prefix("- `") {
            commands.push(rest.split('`').next().unwrap().to_string());
        }
    }
    assert_eq!(
        commands,
        ["init", "run", "drill", "status", "lock", "history", "help"]
    );
    let expected: [(&str, &[&str]); 8] = [
        ("", &[]),
        ("init", &["--agents-md", "--ci-setup"]),
        (
            "run",
            &["--drift", "--format", "--skip-cue", "--verbose", "-v"],
        ),
        ("drill", &["--drift", "--format", "--verbose", "-v"]),
        (
            "status",
            &["--depth", "--drift", "--format", "--verbose", "-v"],
        ),
        ("lock", &[]),
        ("history", &["--format", "--stats", "-n"]),
        ("help", &[]),
    ];
    for (command, flags) in expected {
        let out = oughta(dir.path())
            .args([command, "--help"].into_iter().filter(|a| !a.is_empty()))
            .output()
            .unwrap();
        assert!(out.status.success(), "oughta {command} --help");
        let mut want: Vec<String> = flags.iter().map(|f| f.to_string()).collect();
        want.sort();
        assert_eq!(
            flags_of(&String::from_utf8(out.stdout).unwrap()),
            want,
            "oughta {command}"
        );
    }
    let version = oughta(dir.path()).arg("--version").output().unwrap();
    assert!(
        String::from_utf8(version.stdout)
            .unwrap()
            .starts_with("oughta ")
    );
}

#[test]
fn help_prints_the_agent_topics() {
    let dir = tempfile::tempdir().unwrap();
    let listing = oughta(dir.path()).arg("help").output().unwrap();
    let listing = String::from_utf8(listing.stdout).unwrap();
    for topic in [
        "agents", "rig", "spec", "triage", "audit", "migrate", "feedback", "contract",
    ] {
        assert!(
            listing
                .lines()
                .any(|l| l.trim().starts_with(&format!("- `{topic}`"))),
            "`oughta help` doesn't list {topic}"
        );
        let out = oughta(dir.path()).args(["help", topic]).output().unwrap();
        assert!(out.status.success(), "oughta help {topic}");
        assert!(!out.stdout.is_empty(), "oughta help {topic} prints nothing");
    }
}

/// Every `oughta help TOPIC` the README, the docs and oughta's own messages mention is a topic
/// `oughta help` prints, placeholders such as TOPIC or cookbook/NAME aside, and a section named
/// right after it (`` `oughta help spec`, "Workflows" ``) is a heading of that topic.
#[test]
fn help_references_resolve() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = vec![root.join("README.md")];
    let mut stack = vec![root.join("docs"), root.join("src")];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "md" || x == "rs") {
                files.push(p);
            }
        }
    }
    let mut topics = std::collections::BTreeSet::new();
    let mut sections = std::collections::BTreeSet::new();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        for mention in text.split("oughta help ").skip(1) {
            let topic: String = mention
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || "/_-.".contains(*c))
                .collect();
            if let Some(rest) = mention[topic.len()..].strip_prefix("`, \"") {
                let section = rest.split('"').next().unwrap().to_string();
                sections.insert((topic.clone(), section));
            }
            let topic = topic.trim_end_matches('.').to_string();
            let code = topic.len() == 5
                && topic.starts_with('E')
                && topic[1..].chars().all(|c| c.is_ascii_digit());
            // Placeholders are in capitals (TOPIC, CODE, cookbook/NAME); any other mention,
            // mixed case included, must be a topic.
            let placeholder = topic.split('/').any(|part| {
                part.chars().any(|c| c.is_ascii_uppercase())
                    && part
                        .chars()
                        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
            });
            if topic.is_empty() || (!code && placeholder) {
                continue;
            }
            topics.insert(topic);
        }
    }
    assert!(topics.len() > 20, "only {topics:?}");
    let dir = tempfile::tempdir().unwrap();
    let unknown: Vec<&String> = topics
        .iter()
        .filter(|t| {
            !oughta(dir.path())
                .args(["help", t.as_str()])
                .output()
                .unwrap()
                .status
                .success()
        })
        .collect();
    assert!(
        unknown.is_empty(),
        "mentioned but not a help topic: {unknown:?}"
    );
    assert!(sections.len() >= 3, "only {sections:?}");
    for (topic, section) in sections {
        let out = oughta(dir.path()).args(["help", &topic]).output().unwrap();
        let page = String::from_utf8_lossy(&out.stdout).into_owned();
        assert!(
            page.lines()
                .any(|l| l.starts_with('#') && l.trim_start_matches('#').trim() == section),
            "oughta help {topic} has no section \"{section}\""
        );
    }
}
