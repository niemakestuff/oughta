use crate::common;
use crate::helpers::docs::*;

#[test]
fn docs_examples_run() {
    // What counts as a case, and what doesn't.
    assert!(has_command("```console\n$ oughta run\n```\n"));
    assert!(has_command("```\n$ oughta run\n```\n"));
    assert!(!has_command("```text\n$ oughta run\n```\n"));
    assert!(!has_command("$ oughta run\n"));
    assert!(!has_command("```console\noughta run\n```\n"));
    assert!(!has_command("```text\n```\n$ oughta run\n"));
    let root = common::root();
    let mut cases = Vec::new();
    for entry in std::fs::read_dir(root.join(".oughta/shared/rust/cmd")).unwrap() {
        let path = entry.unwrap().path();
        let rel = format!(
            ".oughta/shared/rust/cmd/{}",
            path.file_name().unwrap().to_string_lossy()
        );
        // A case file that holds no command would pass having run nothing.
        match path.extension().and_then(|e| e.to_str()) {
            Some("toml") => assert!(
                common::file(&rel)
                    .lines()
                    .any(|l| l.starts_with("args = [\"")),
                "{rel} holds no command"
            ),
            Some("trycmd") => assert!(has_command(&common::file(&rel)), "{rel} holds no case"),
            _ => continue,
        }
        cases.push(rel);
    }
    assert!(
        cases.contains(&".oughta/shared/rust/cmd/readme.trycmd".to_string()),
        "{cases:?}"
    );
    // A console block in the README or the docs runs too.
    let mut pages = vec![root.join("README.md")];
    common::markdown_files(&root.join("docs"), &mut pages);
    for page in pages {
        if has_command(&std::fs::read_to_string(&page).unwrap()) {
            cases.push(
                page.strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned(),
            );
        }
    }
    let tests = trycmd::TestCases::new();
    tests.register_bin("oughta", common::bin());
    for case in &cases {
        tests.case(case);
    }
}
