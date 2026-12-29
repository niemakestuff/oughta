use crate::common;
use crate::helpers::docs::*;
use common::file;

#[test]
fn readme_opens_with_the_project_wording() {
    let readme = file("README.md");
    let hero = "<div align=\"center\">\n\n# oughta\n\n**You say what ought to be true. Your agents keep it true.**\n\n";
    assert!(
        readme.starts_with(hero),
        "README doesn't open with the name and the tagline"
    );
    let warning = "</div>\n\n> [!WARNING]\n> **Work in progress.** oughta is new: the file format, commands and output may still change before 1.0.\n\n<p align=\"center\"><img src=\".github/readme/chat.svg\"";
    assert!(
        readme.contains(warning),
        "the work-in-progress warning and the agent animation follow the header"
    );
    assert!(
        readme.contains("plain sentences called **oughts**"),
        "the intro introduces oughts"
    );
    assert!(readme.contains("<img src=\".github/readme/demo.svg\""));
    assert!(
        readme.contains("| | oughta | Rules files | Spec kits | Tests | BDD |\n"),
        "the comparison table's columns changed"
    );
    let headings: Vec<&str> = readme.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(
        headings,
        [
            "## Quickstart",
            "## Examples",
            "## Trusting the checks",
            "## Who reviews what",
            "## Features",
            "## How it compares",
            "## Benchmarks",
            "## Install",
            "## License"
        ]
    );
}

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
