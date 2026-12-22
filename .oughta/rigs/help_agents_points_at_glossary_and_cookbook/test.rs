use crate::common;
use crate::helpers::cli_and_workflows::*;
use common::{assert_has, root};

#[test]
fn help_agents_points_at_glossary_and_cookbook() {
    let text = help("agents");
    let topics = text
        .split("\n## Topics\n")
        .nth(1)
        .expect("help agents has a Topics section");
    assert!(!topics.contains("\n## "), "Topics is the last section");
    // Each topic has a line saying which problems it answers.
    let line = |topic: &str| -> &str {
        let start = format!("`oughta help {topic}`: ");
        let line = topics
            .lines()
            .find(|l| l.trim_start().starts_with(&format!("- {start}")))
            .unwrap_or_else(|| panic!("Topics has no line for `oughta help {topic}`"));
        let said = &line[line.find(&start).unwrap() + start.len()..];
        assert!(
            said.split_whitespace().count() >= 4,
            "the line for {topic} says too little: {line}"
        );
        said
    };
    for topic in [
        "rig",
        "spec",
        "triage",
        "audit",
        "migrate",
        "feedback",
        "upgrade",
        "contract",
        "guide/glossary",
        "cookbook/NAME",
        "search TERM",
    ] {
        line(topic);
    }
    let mut recipes = Vec::new();
    common::markdown_files(&root().join("docs/cookbook"), &mut recipes);
    assert_eq!(recipes.len(), 10);
    for page in recipes {
        line(&format!(
            "cookbook/{}",
            page.file_stem().unwrap().to_string_lossy()
        ));
    }
    assert_has(
        "help agents' line for cookbook/invoking",
        line("cookbook/invoking"),
        &["git hooks", "cron", "CI", "`checked: before every push`"],
    );
    assert_has(
        "help agents' Topics",
        topics,
        &["- `oughta help`: every command and topic; `oughta help CODE` explains an error code."],
    );
}
