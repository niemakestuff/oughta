use crate::common;
use common::oughta;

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
            // `oughta help search TERM` searches the topics; it isn't one.
            if topic.is_empty() || topic == "search" || (!code && placeholder) {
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
