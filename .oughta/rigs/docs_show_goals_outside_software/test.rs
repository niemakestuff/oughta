use crate::helpers::spec_tree::*;
use std::path::Path;

/// The paths after "# oughts/" of the YAML blocks in `text` that show a file of the reference
/// example's company/ or home/ directory.
fn shown_outside_software(text: &str) -> Vec<String> {
    let mut paths = Vec::new();
    for block in text.split("```yaml\n").skip(1) {
        let Some(path) = block
            .lines()
            .next()
            .and_then(|l| l.strip_prefix("# oughts/"))
            .map(str::trim)
        else {
            continue;
        };
        let outside = path.starts_with("company/") || path.starts_with("home/");
        if outside && reference().join("oughts").join(path).is_file() {
            paths.push(path.to_string());
        }
    }
    paths
}

#[test]
fn docs_show_goals_outside_software() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for dir in ["company", "home"] {
        assert!(
            reference().join("oughts").join(dir).is_dir(),
            "examples/reference/oughts/ has no {dir}/ directory"
        );
    }
    let read = |path: &str| {
        std::fs::read_to_string(root.join(path))
            .unwrap()
            .replace("\r\n", "\n")
    };
    let readme = read("README.md");
    let examples = readme
        .split("\n## Examples\n")
        .nth(1)
        .and_then(|rest| rest.split("\n## ").next())
        .expect("the README has no Examples section");
    let pages = [
        ("the README's Examples", examples.to_string()),
        ("docs/spec.md", read("docs/spec.md")),
        (
            "docs/guide/oughts-and-prose.md",
            read("docs/guide/oughts-and-prose.md"),
        ),
    ];
    for (page, text) in pages {
        assert!(
            !shown_outside_software(&text).is_empty(),
            "{page} shows no file of examples/reference/oughts/company/ or home/ as a YAML block"
        );
    }
}
