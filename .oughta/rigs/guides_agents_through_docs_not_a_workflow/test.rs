use crate::common;
use common::{oughta, root};

fn output(args: &[&str]) -> String {
    let out = oughta(root()).args(args).output().unwrap();
    assert!(out.status.success(), "oughta {args:?} failed");
    String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n")
}

#[test]
fn guides_agents_through_docs_not_a_workflow() {
    let help = output(&["--help"]);
    let commands: Vec<&str> = help
        .split("Commands:\n")
        .nth(1)
        .expect("no command list")
        .lines()
        .take_while(|line| !line.trim().is_empty())
        .filter_map(|line| line.split_whitespace().next())
        .collect();
    assert_eq!(
        commands,
        ["init", "run", "drill", "status", "lock", "history", "help"]
    );

    let note = output(&["help", "design/docs-not-workflow"]);
    let decision = note
        .lines()
        .find(|line| line.starts_with("**Decision.**"))
        .expect("no decision");
    for words in [
        "not by driving them through a workflow, reviewing each lock or auditing each request",
        "put the rule where they act",
        "An audit is for now and then",
    ] {
        assert!(decision.contains(words), "the decision lacks {words:?}");
    }
    assert!(note.contains("no workflow engine, no built-in reviewer and no audit loop"));

    let table: Vec<&str> = note.lines().filter(|line| line.starts_with('|')).collect();
    assert!(
        table
            .first()
            .is_some_and(|header| header.contains("Often-missed ways followed")
                && header.contains("Cost")
                && header.contains("Time")),
        "no table of the versions compared"
    );
    let versions = &table[2..];
    assert!(versions.len() >= 7, "fewer than 7 versions compared");
    for row in versions {
        let cells: Vec<&str> = row.trim_matches('|').split('|').map(str::trim).collect();
        assert_eq!(cells.len(), 4, "{row}");
        assert!(cells[1].ends_with('%'), "{row}: no share followed");
        assert!(cells[2].contains('$'), "{row}: no cost");
        assert!(cells[3].ends_with("min"), "{row}: no time");
    }
}
