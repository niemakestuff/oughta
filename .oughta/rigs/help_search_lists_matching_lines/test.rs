use crate::common;
use common::{output, root};

/// Every name `oughta help` takes, in its index's order: the commands, the topics, then the error
/// codes.
fn pages(dir: &std::path::Path) -> Vec<String> {
    let (code, index, _) = output(dir, &["help"]);
    assert_eq!(code, 0);
    let mut names = Vec::new();
    let mut inside = false;
    for line in index.lines() {
        if let Some(title) = line.strip_prefix("## ") {
            inside = title == "Commands" || title == "Topics";
        } else if inside && let Some(rest) = line.strip_prefix("- `") {
            names.push(rest.split('`').next().unwrap().to_string());
        }
    }
    let mut codes: Vec<String> = std::fs::read_dir(root().join("docs/errors"))
        .unwrap()
        .map(|e| {
            let path = e.unwrap().path();
            path.file_stem().unwrap().to_string_lossy().into_owned()
        })
        .collect();
    codes.sort();
    names.extend(codes);
    names
}

/// What `oughta help search TERM` ought to print, worked out from every page.
fn expected(dir: &std::path::Path, term: &str) -> String {
    let wanted = term.to_lowercase();
    let mut text = format!("# oughta help search {term}\n");
    let mut any = false;
    for name in pages(dir) {
        let (code, page, _) = output(dir, &["help", &name]);
        assert_eq!(code, 0, "help {name}");
        let found: Vec<String> = page
            .lines()
            .enumerate()
            .filter(|(_, l)| l.to_lowercase().contains(&wanted) && !l.trim().starts_with("```"))
            .map(|(n, l)| format!("- {}: {}\n", n + 1, l.trim()))
            .collect();
        if !found.is_empty() {
            any = true;
            text.push_str(&format!("\n## `{name}`\n\n{}", found.concat()));
        }
    }
    if !any {
        text.push_str(&format!("\nNo page of `oughta help` has `{term}`.\n"));
    }
    text
}

#[test]
fn help_search_lists_matching_lines() {
    let dir = tempfile::tempdir().unwrap();
    // The names come from the index and the error pages.
    let names = pages(dir.path());
    for name in ["run", "help", "agents", "cookbook/invoking", "E0105"] {
        assert!(names.iter().any(|n| n == name), "{names:?}");
    }
    // Any letter case, in commands, topics and error codes; words make one phrase.
    for (args, term, page) in [
        (vec!["PRE-PUSH"], "PRE-PUSH", "cookbook/invoking"),
        (vec!["Skip-Cue"], "Skip-Cue", "run"),
        (
            vec!["unknown", "HELP", "topic"],
            "unknown HELP topic",
            "E0105",
        ),
    ] {
        let mut full = vec!["help", "search"];
        full.extend(args);
        let (code, out, err) = output(dir.path(), &full);
        assert_eq!(code, 0, "{err}");
        assert!(out.contains(&format!("\n## `{page}`\n\n- ")), "{out}");
        assert_eq!(out, expected(dir.path(), term));
    }
    // A line that is only a code fence isn't a match, whatever its language.
    let (_, out, _) = output(dir.path(), &["help", "search", "python"]);
    assert!(!out.lines().any(|l| l.ends_with(": ```python")), "{out}");
    assert!(
        out.contains("\n## `"),
        "python is in the docs outside fences: {out}"
    );
    assert_eq!(out, expected(dir.path(), "python"));
    // Nothing found.
    let (code, out, _) = output(dir.path(), &["help", "search", "zq-nothing-has-this"]);
    assert_eq!(code, 0);
    assert_eq!(
        out,
        "# oughta help search zq-nothing-has-this\n\nNo page of `oughta help` has `zq-nothing-has-this`.\n"
    );
    // The index points at it under Topics.
    let (_, index, _) = output(dir.path(), &["help"]);
    let topics =
        &index[index.find("\n## Topics\n").unwrap()..index.find("\n## Error codes\n").unwrap()];
    assert!(topics.contains("`oughta help search TERM`"), "{topics}");
    // A term after any other topic, or none after search, is a usage error.
    for args in [
        vec!["help", "agents", "lock"],
        vec!["help", "run", "x"],
        vec!["help", "search"],
    ] {
        let (code, out, err) = output(dir.path(), &args);
        assert_eq!(code, 2, "{args:?}: {out}");
        assert!(out.is_empty(), "{args:?}: {out}");
        assert!(err.starts_with("error: "), "{args:?}: {err}");
    }
}
