use crate::common;
use common::root;

/// Why `uses:` VALUE isn't pinned by commit, if it isn't: `owner/repo[/path]@<40 hex> # vX`.
fn unpinned(value: &str) -> Option<&'static str> {
    if value.starts_with("./") {
        return None;
    }
    let (action, comment) = value.split_once(" # ").unwrap_or((value, ""));
    let Some((name, reference)) = action.split_once('@') else {
        return Some("no @ref");
    };
    if name.split('/').count() < 2 {
        return Some("not owner/repo");
    }
    if reference.len() != 40
        || !reference
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Some("not a full commit SHA");
    }
    if !comment.starts_with('v') {
        return Some("no version comment");
    }
    None
}

#[test]
fn workflow_actions_pinned_by_commit() {
    // The check refuses what the rule refuses.
    assert_eq!(
        unpinned("actions/checkout@v4"),
        Some("not a full commit SHA")
    );
    assert_eq!(
        unpinned("actions/checkout@main"),
        Some("not a full commit SHA")
    );
    assert_eq!(
        unpinned("actions/checkout@11d5960a326750d5838078e36cf38b85af677262"),
        Some("no version comment")
    );
    assert_eq!(
        unpinned("actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4"),
        None
    );
    assert_eq!(unpinned("./.github/actions/smoke"), None);

    let mut files = Vec::new();
    for dir in [".github/workflows", ".github/actions"] {
        for entry in walk(&root().join(dir)) {
            let name = entry.to_string_lossy().to_string();
            if name.ends_with(".yml") || name.ends_with(".yaml") {
                files.push(entry);
            }
        }
    }
    assert!(files.len() >= 4, "found only {files:?}");
    let mut uses = 0;
    let mut wrong = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        for (n, line) in text.lines().enumerate() {
            let line = line.trim().trim_start_matches("- ").trim();
            let Some(value) = line.strip_prefix("uses:") else {
                continue;
            };
            uses += 1;
            if let Some(why) = unpinned(value.trim()) {
                wrong.push(format!(
                    "{}:{}: {} ({why})",
                    file.display(),
                    n + 1,
                    value.trim()
                ));
            }
        }
    }
    assert!(uses >= 10, "found only {uses} uses: lines");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn walk(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(walk(&path));
        } else {
            found.push(path);
        }
    }
    found
}
