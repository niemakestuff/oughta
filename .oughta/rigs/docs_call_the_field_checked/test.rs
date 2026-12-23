use crate::common;
use common::{file, root};

/// Every page that may name the old field: the ones that explain the rename.
const EXPLAINS_THE_RENAME: [&str; 2] = ["docs/upgrade.md", "docs/errors/E0303.md"];

/// Whether `line` shows the old field name: a `when:` key where a YAML key can start (a line's
/// start after any indentation and an optional `- `, or right after `{`, a comma or a backtick),
/// a When column in any letter case and spacing, or `when` in backticks.
fn old_name(line: &str) -> bool {
    let line = line.to_lowercase();
    let key = line.match_indices("when").any(|(at, _)| {
        let (before, after) = (&line[..at], &line[at + "when".len()..]);
        let starts_key = before.trim().is_empty()
            || (before.trim() == "-" && before.ends_with(char::is_whitespace))
            || before.ends_with('`')
            || before.trim_end().ends_with(['{', ',']);
        starts_key && after.trim_start().starts_with(':')
    });
    let cells: Vec<&str> = line.split('|').collect();
    let column = cells.len() > 2 && cells[1..cells.len() - 1].iter().any(|c| c.trim() == "when");
    key || column || line.contains("`when`")
}

#[test]
fn docs_call_the_field_checked() {
    // The check matches what it should.
    for shown in [
        "when: always",
        "  - when: always",
        "set `when: daily`",
        "{intent: x, when: always}",
        "{ when : always }",
        "|when|",
        "| When |",
        "the `when` field",
    ] {
        assert!(old_name(shown), "{shown}");
    }
    for prose in [
        "Offer to move existing requirements into the spec when:",
        "It runs when the cue fires: always.",
        "| Field | When it runs |",
    ] {
        assert!(!old_name(prose), "{prose}");
    }
    let mut pages = vec!["README.md".to_string()];
    collect(&root().join("docs"), &mut pages);
    let mut found = Vec::new();
    for page in pages
        .iter()
        .filter(|p| !EXPLAINS_THE_RENAME.contains(&p.as_str()))
    {
        for (n, line) in file(page).lines().enumerate() {
            if old_name(line) {
                found.push(format!("{page}:{}: {line}", n + 1));
            }
        }
    }
    assert!(
        found.is_empty(),
        "the old field name:\n{}",
        found.join("\n")
    );
}

fn collect(dir: &std::path::Path, out: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect(&path, out);
        } else if path.extension().is_some_and(|e| e == "md") {
            let rel = path.strip_prefix(root()).unwrap();
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
}
