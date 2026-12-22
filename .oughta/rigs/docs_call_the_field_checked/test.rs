use crate::common;
use common::{file, root};

/// Every page that may name the old field: the ones that explain the rename.
const EXPLAINS_THE_RENAME: [&str; 2] = ["docs/upgrade.md", "docs/errors/E0303.md"];

#[test]
fn docs_call_the_field_checked() {
    let mut pages = vec!["README.md".to_string()];
    collect(&root().join("docs"), &mut pages);
    let mut found = Vec::new();
    for page in pages
        .iter()
        .filter(|p| !EXPLAINS_THE_RENAME.contains(&p.as_str()))
    {
        for (n, line) in file(page).lines().enumerate() {
            let old_name = line.trim_start().starts_with("when:")
                || line.contains("| When |")
                || line.contains("`when`");
            if old_name {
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
