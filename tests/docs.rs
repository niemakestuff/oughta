//! Command examples in the docs run: the cases in .oughta/shared/rust/cmd/, among them the
//! README's run and status example, and any `console` block in the README and docs.

#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/docs.rs"]
mod helpers;

use helpers::*;

#[test]
fn readme_example_output_is_real() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    assert!(readme.contains("<img src=\".github/readme/demo.svg\""));
    let svg = std::fs::read_to_string(root.join(".github/readme/demo.svg")).unwrap();
    let lines = demo_lines(&svg);
    // docs_examples_run runs the same example as a trycmd case.
    let shown: Vec<String> = lines.iter().map(|l| without_times(l)).collect();
    assert_eq!(
        readme_case(),
        shown,
        ".oughta/shared/rust/cmd/readme.trycmd isn't the README's example"
    );
    let dir = tempfile::tempdir().unwrap();
    copy_dir(&root.join(".oughta/shared/rust/cmd/readme.in"), dir.path());
    // Each command the animation types, followed by its output up to the next command.
    let commands: Vec<usize> = (0..lines.len())
        .filter(|&i| lines[i].starts_with("$ oughta "))
        .collect();
    assert_eq!(commands.len(), 2, "{lines:#?}");
    for (n, &at) in commands.iter().enumerate() {
        let end = commands.get(n + 1).copied().unwrap_or(lines.len());
        let mut shown = lines[at + 1..end].join("\n").trim_end().to_string();
        shown.push('\n');
        let args: Vec<&str> = lines[at]["$ oughta ".len()..].split(' ').collect();
        let out = assert_cmd::Command::new(common::bin())
            .args(&args)
            .current_dir(dir.path())
            .env_remove("OUGHTA_IS_RUNNING")
            .env("NO_COLOR", "1")
            .output()
            .unwrap();
        assert_eq!(
            without_times(&String::from_utf8_lossy(&out.stdout)),
            without_times(&shown),
            "oughta {args:?}"
        );
    }
}
