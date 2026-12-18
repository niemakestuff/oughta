//! Command examples in the docs run: `console` blocks in Markdown, and the cases
//! in tests/cmd/.

mod common;

#[test]
fn docs_examples_run() {
    trycmd::TestCases::new()
        .register_bin("oughta", common::bin())
        .case("tests/cmd/*.toml")
        .case("README.md")
        .case("docs/**/*.md");
}

/// Copies a directory tree.
fn copy_dir(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let p = e.unwrap().path();
        let target = to.join(p.file_name().unwrap());
        if p.is_dir() {
            copy_dir(&p, &target);
        } else {
            std::fs::copy(&p, &target).unwrap();
        }
    }
}

/// Times like `0.2s` vary; everything else in the README's example output is exact.
fn without_times(text: &str) -> String {
    let mut out = String::new();
    for word in text.split_inclusive(char::is_whitespace) {
        let w = word.trim_end();
        let is_time = w.ends_with('s')
            && w.len() > 1
            && w[..w.len() - 1]
                .chars()
                .all(|c| c.is_ascii_digit() || c == '.');
        out.push_str(if is_time { "T" } else { w });
        out.push_str(&word[w.len()..]);
    }
    out
}

#[test]
fn readme_example_output_is_real() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    let start = readme.find("$ oughta run\n").unwrap() + "$ oughta run\n".len();
    let shown = &readme[start..start + readme[start..].find("```").unwrap()];
    let dir = tempfile::tempdir().unwrap();
    copy_dir(&root.join("tests/fixtures/readme"), dir.path());
    let out = assert_cmd::Command::new(common::bin())
        .arg("run")
        .current_dir(dir.path())
        .env_remove("OUGHTA_IS_RUNNING")
        .env("NO_COLOR", "1")
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(
        without_times(&String::from_utf8_lossy(&out.stdout)),
        without_times(shown)
    );
}
