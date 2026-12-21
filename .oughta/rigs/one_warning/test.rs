use crate::common;
use crate::helpers::design_and_mechanisms::*;
use common::{root, rust_files};

#[test]
fn one_warning() {
    let warnings = src_lines(&["\"warning"]);
    assert_eq!(warnings.len(), 2, "{warnings:?}");
    assert_eq!(warnings[0].0, "init.rs");
    assert!(
        warnings[0].1.contains("warning: CI runs oughta"),
        "{warnings:?}"
    );
    assert_eq!(warnings[1].0, "state.rs");
    assert!(
        warnings[1].1.contains("skipped unreadable line"),
        "{warnings:?}"
    );
    // Outside tests and comments, src/ writes to its own standard error in three places: the error
    // printer in main.rs (an interrupt, any other error) and that warning. "warning" appears in
    // no other line, in any case.
    let mut files = Vec::new();
    rust_files(&root().join("src"), &mut files);
    files.sort();
    let mut writes = Vec::new();
    let mut mentions = Vec::new();
    for f in files {
        let rel = f
            .strip_prefix(root().join("src"))
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let text = std::fs::read_to_string(&f).unwrap().replace("\r\n", "\n");
        let code = text.split("#[cfg(test)]\nmod tests").next().unwrap();
        for line in code.lines().map(str::trim) {
            if line.starts_with("//") {
                continue;
            }
            if ["eprint", "stderr()", "Stderr"]
                .iter()
                .any(|s| line.contains(s))
            {
                writes.push(format!("{rel}: {line}"));
            }
            if line.to_lowercase().contains("warning") {
                mentions.push(format!("{rel}: {line}"));
            }
        }
    }
    assert_eq!(
        writes,
        [
            "main.rs: let _ = writeln!(anstream::stderr(), \"{}\", error::Error::Interrupted);",
            "main.rs: let _ = writeln!(anstream::stderr(), \"{shown}\");",
            "main.rs: let _ = writeln!(anstream::stderr(), \"{}\", report::printable(&warning));",
            "state.rs: Err(_) => eprintln!(",
        ],
    );
    // The CI version warning: made in init.rs, printed by main.rs.
    assert_eq!(
        mentions
            .iter()
            .filter(|m| !m.starts_with("init.rs: ") && !m.starts_with("main.rs: "))
            .collect::<Vec<_>>(),
        [&"state.rs: \"warning: skipped unreadable line {} of .oughta/rigs/{name}/state/history.jsonl\",".to_string()],
        "{mentions:?}"
    );
    for m in mentions.iter().filter(|m| m.starts_with("main.rs: ")) {
        assert!(
            m.contains("ci_version_warning") || m.contains("&warning"),
            "{m}"
        );
    }
}
