use crate::common;
use common::{root, rust_files};

/// `(file, line)` of every line of src/ outside comments and test modules, trimmed, file relative
/// to src/.
fn code_lines() -> Vec<(String, String)> {
    let mut files = Vec::new();
    rust_files(&root().join("src"), &mut files);
    files.sort();
    let mut lines = Vec::new();
    for f in files {
        let rel = f
            .strip_prefix(root().join("src"))
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let text = std::fs::read_to_string(&f).unwrap().replace("\r\n", "\n");
        let code = text.split("#[cfg(test)]\nmod tests").next().unwrap();
        for line in code.lines().map(str::trim) {
            if !line.starts_with("//") {
                lines.push((rel.clone(), line.to_string()));
            }
        }
    }
    lines
}

/// Whether `line` has a string literal that starts with `warning:`, `note:` or `hint:`, in any
/// case: a message oughta shows as advice rather than as an error or a verdict.
fn starts_an_advisory(line: &str) -> bool {
    let lower = line.to_lowercase();
    lower.match_indices('"').any(|(at, _)| {
        let rest = &lower[at + 1..];
        ["warning:", "note:", "hint:"]
            .iter()
            .any(|word| rest.starts_with(word))
    })
}

#[test]
fn one_warning() {
    let lines = code_lines();
    // The two warnings and the two notes, and no other advisory message, in any file.
    let advisories: Vec<String> = lines
        .iter()
        .filter(|(_, line)| starts_an_advisory(line))
        .map(|(rel, line)| format!("{rel}: {line}"))
        .collect();
    assert_eq!(advisories.len(), 4, "{advisories:#?}");
    assert!(
        advisories[0].starts_with("init.rs: \"warning: CI runs oughta {ci}, "),
        "{advisories:#?}"
    );
    assert!(
        advisories[1].starts_with("named_docs.rs: \"note: the intent names {path}, but the rig "),
        "{advisories:#?}"
    );
    assert!(
        advisories[2].starts_with(
            "rig/outside_tests.rs: \"note: the probe ran tests outside the rig folder ("
        ),
        "{advisories:#?}"
    );
    assert!(
        advisories[3].starts_with("state.rs: \"warning: skipped unreadable line {} of "),
        "{advisories:#?}"
    );
    assert!(starts_an_advisory("format!(\"Hint: x\")"));
    assert!(!starts_an_advisory("echo \"::warning::x\""));

    // src/ writes to its own standard error in four places: the error printer in main.rs (an
    // interrupt, any other error), the CI version warning and the history warning.
    let writes: Vec<String> = lines
        .iter()
        .filter(|(_, line)| {
            ["eprint", "stderr()", "Stderr"]
                .iter()
                .any(|s| line.contains(s))
        })
        .map(|(rel, line)| format!("{rel}: {line}"))
        .collect();
    assert_eq!(
        writes,
        [
            "main.rs: let _ = writeln!(anstream::stderr(), \"{}\", error::Error::Interrupted);",
            "main.rs: let _ = writeln!(anstream::stderr(), \"{shown}\");",
            "main.rs: let _ = writeln!(anstream::stderr(), \"{}\", report::printable(&warning));",
            "state.rs: Err(_) => eprintln!(",
        ],
    );

    // "warning" appears in no other line, in any case: the CI warning's function, made in init.rs
    // and printed by main.rs, the history warning, and the GitHub Actions annotation in the CI
    // workflow init writes, which is CI's output, not oughta's.
    let mentions: Vec<String> = lines
        .iter()
        .filter(|(_, line)| line.to_lowercase().contains("warning"))
        .filter(|(rel, line)| !(rel == "init.rs" && line.starts_with("echo \"::warning::")))
        .map(|(rel, line)| format!("{rel}: {line}"))
        .collect();
    let allowed = [
        "init.rs: pub fn ci_version_warning(root: &Path) -> Option<String> {",
        "init.rs: \"warning: CI runs oughta {ci}, {from}, and this is {this}: {fix}.\"",
        "main.rs: if let Some(warning) = init::ci_version_warning(&project.root) {",
        "main.rs: let _ = writeln!(anstream::stderr(), \"{}\", report::printable(&warning));",
        "state.rs: \"warning: skipped unreadable line {} of .oughta/rigs/{name}/state/history.jsonl\",",
    ];
    assert_eq!(mentions, allowed, "{mentions:#?}");
}
