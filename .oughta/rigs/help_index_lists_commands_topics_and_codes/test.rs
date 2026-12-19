use crate::common;
use crate::helpers::docs_behaviors::*;
use common::{assert_has, markdown_files, output, root};

#[test]
fn help_index_lists_commands_topics_and_codes() {
    let text = help_index();
    assert!(
        text.starts_with("# oughta help\n\nRun `oughta help TOPIC` for any of these. Agents: start with `oughta help agents`.\n\n## Commands\n\n"),
        "{text}"
    );
    let headings: Vec<&str> = text.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(
        headings,
        ["## Commands", "## Topics", "## Error codes", "## Feedback"]
    );
    let section = |title: &str| -> Vec<String> {
        let start = text.find(&format!("## {title}\n")).unwrap();
        text[start..]
            .lines()
            .skip(1)
            .take_while(|l| !l.starts_with("## "))
            .filter(|l| l.starts_with("- `"))
            .map(str::to_string)
            .collect()
    };
    // Every command, with the first line of its description.
    let dir = tempfile::tempdir().unwrap();
    let mut commands = Vec::new();
    for command in ["init", "run", "drill", "status", "lock", "history", "help"] {
        let (_, long, _) = output(dir.path(), &[command, "--help"]);
        let about = long.lines().next().unwrap().to_string();
        commands.push(format!("- `{command}`: {about}"));
    }
    assert_eq!(section("Commands"), commands);
    // Every page in docs/ except the error pages, by path, with its title.
    let mut pages = Vec::new();
    markdown_files(&root().join("docs"), &mut pages);
    let mut topics: Vec<(String, String)> = pages
        .iter()
        .map(|p| {
            let rel = p.strip_prefix(root().join("docs")).unwrap();
            let name = rel.to_string_lossy().replace('\\', "/");
            let name = name.strip_suffix(".md").unwrap().to_string();
            let title = std::fs::read_to_string(p)
                .unwrap()
                .lines()
                .next()
                .unwrap_or("")
                .trim_start_matches('#')
                .trim()
                .to_string();
            (name, title)
        })
        .filter(|(name, _)| !name.starts_with("errors/"))
        .collect();
    topics.sort();
    let expected: Vec<String> = topics
        .iter()
        .map(|(name, title)| format!("- `{name}`: {title}"))
        .collect();
    assert_eq!(section("Topics"), expected);
    assert_has(
        "oughta help",
        &text,
        &["Every error starts with a code, for example `E0203`. `oughta help E0203` explains it."],
    );
    assert!(
        text.ends_with("## Feedback\n\nFound a bug, friction, or something oughta could do better? Report it on oughta's GitHub: `oughta help feedback`.\n"),
        "{text}"
    );
}
