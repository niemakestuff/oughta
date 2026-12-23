use crate::common;
use common::{file, root};

/// Each glossary term, with the phrasings that would give it another meaning. A phrasing matches
/// in any letter case, as whole words, outside fenced code blocks.
const OTHER_MEANINGS: [(&str, &[&str]); 20] = [
    ("ought", &[]),
    ("concrete ought", &[]),
    ("abstract ought", &[]),
    ("WIP", &["work in progress"]),
    // The spec is the tree in oughts/; another document is a specification.
    ("spec", &["specs", "a spec or", "spec kit", "spec kits"]),
    // An ought's intent is the term; a person's isn't ("their intent" is often the ought's).
    (
        "intent",
        &[
            "user's intent",
            "human's intent",
            "person's intent",
            "author's intent",
            "developer's intent",
            "your intent",
            "intentional",
        ],
    ),
    // The field is `checked`; a rig's check is the check.
    (
        "checked",
        &["check field", "`check`", "`check:`", "check: always"],
    ),
    ("cue", &["take a cue"]),
    ("probe", &["to probe", "probing"]),
    ("rig", &["test rig", "rigged"]),
    ("shared", &[]),
    // Sample data is called samples.
    (
        "shared fixture",
        &[
            "test fixture",
            "test fixtures",
            "fixture data",
            "fixture file",
            "fixture files",
            "fixtures/",
        ],
    ),
    // Never "code" or "implementation".
    ("subject", &["the implementation", "the code under test"]),
    ("native tests", &[]),
    ("reading", &["drill reading", "drill readings"]),
    // SKIPPED and drill results aren't verdicts.
    (
        "verdict",
        &[
            "skipped verdict",
            "verdict skipped",
            "verdict `skipped`",
            "`skipped` verdict",
            "wip verdict",
            "verdict wip",
            "drill pass verdict",
            "drill fail verdict",
        ],
    ),
    ("drill", &["drill down", "drill into"]),
    // Drift is one of the drift states, never any change.
    (
        "drift",
        &[
            "drifts into",
            "drifts away",
            "drift away",
            "drifts apart",
            "drift apart",
            "drifts from",
        ],
    ),
    ("meta-ought", &[]),
    // The lock is .oughta/oughta.lock, never a guard a command holds while others wait.
    (
        "lock",
        &[
            "take no locks",
            "takes no locks",
            "take locks",
            "takes locks",
            "taking locks",
            "take a lock",
            "takes a lock",
            "taking a lock",
            "project lock",
            "project locks",
            "ought lock",
            "ought locks",
            "ought's lock",
            "file lock",
            "file locks",
        ],
    ),
];

/// The terms of the glossary's table, in order.
fn glossary_terms() -> Vec<String> {
    file("docs/guide/glossary.md")
        .lines()
        .filter_map(|l| l.strip_prefix("| **"))
        .map(|l| l[..l.find("** |").unwrap()].to_string())
        .collect()
}

/// Whether `phrase` occurs in `line` as whole words, in any letter case.
fn uses(line: &str, phrase: &str) -> bool {
    let line = line.to_lowercase();
    let phrase = phrase.to_lowercase();
    let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    line.match_indices(&phrase).any(|(at, _)| {
        !word(line[..at].chars().next_back()) && !word(line[at + phrase.len()..].chars().next())
    })
}

/// Every line of `text` outside fenced code blocks, with its number.
fn prose_lines(text: &str) -> Vec<(usize, &str)> {
    let mut fenced = false;
    let mut lines = Vec::new();
    for (n, line) in text.lines().enumerate() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        } else if !fenced {
            lines.push((n + 1, line));
        }
    }
    lines
}

#[test]
fn glossary_terms_keep_their_meaning() {
    // Every glossary term has its list, so a new term gets one too.
    let listed: Vec<&str> = OTHER_MEANINGS.iter().map(|(term, _)| *term).collect();
    assert_eq!(glossary_terms(), listed);
    // The check matches what it should.
    assert!(uses("The system drifts into two ways.", "drifts into"));
    assert!(uses("They take no LOCKS.", "take no locks"));
    assert!(uses("two file locks", "file locks"));
    assert!(!uses("two file locks", "file lock"));
    assert!(uses("The author's intent.", "author's intent"));
    assert!(!uses("cargo test --test rigs", "test rig"));
    assert!(!uses("the specs_dir", "specs"));
    let mut pages = Vec::new();
    collect(&root().join("docs"), &mut pages);
    assert!(pages.len() > 50, "{pages:?}");
    let mut found = Vec::new();
    for page in pages.iter().filter(|p| *p != "docs/guide/glossary.md") {
        let text = file(page);
        for (n, line) in prose_lines(&text) {
            for (term, phrasings) in OTHER_MEANINGS {
                for phrasing in phrasings.iter().filter(|p| uses(line, p)) {
                    found.push(format!("{page}:{n}: {term} as \"{phrasing}\": {line}"));
                }
            }
        }
    }
    assert!(
        found.is_empty(),
        "glossary terms with another meaning:\n{}",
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
