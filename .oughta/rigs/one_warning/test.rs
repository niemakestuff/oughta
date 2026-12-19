use crate::common;
use crate::helpers::design_and_mechanisms::*;
use common::{root, rust_files};

#[test]
fn one_warning() {
    let warnings = src_lines(&["\"warning"]);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert_eq!(warnings[0].0, "state.rs");
    assert!(
        warnings[0].1.contains("skipped unreadable line"),
        "{warnings:?}"
    );
    // Outside tests and comments, src/ writes to its own standard error in three places: the error
    // printer in main.rs (an interrupt, any other error) and that warning. "warning" appears in
    // no other line, in any case.
    let mut files = Vec::new();
    rust_files(&root().join("src"), &mut files);
    files.sort();
    let mut writes = Vec::new();
    let mut mentions = Vec::new();
    for f in files {
        let rel = f
            .strip_prefix(root().join("src"))
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let text = std::fs::read_to_string(&f).unwrap().replace("\r\n", "\n");
        let code = text.split("#[cfg(test)]\nmod tests").next().unwrap();
        for line in code.lines().map(str::trim) {
            if line.starts_with("//") {
                continue;
            }
            if ["eprint", "stderr()", "Stderr"]
                .iter()
                .any(|s| line.contains(s))
            {
                writes.push(format!("{rel}: {line}"));
            }
            if line.to_lowercase().contains("warning") {
                mentions.push(format!("{rel}: {line}"));
            }
        }
    }
    assert_eq!(
        writes,
        [
            "main.rs: let _ = writeln!(anstream::stderr(), \"{}\", error::Error::Interrupted);",
            "main.rs: let _ = writeln!(anstream::stderr(), \"{error}\");",
            "state.rs: Err(_) => eprintln!(",
        ],
    );
    assert_eq!(mentions.len(), 1, "{mentions:?}");
    assert!(
        mentions[0].starts_with("state.rs: \"warning: skipped unreadable line"),
        "{mentions:?}"
    );
}
