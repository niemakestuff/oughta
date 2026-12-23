use crate::common;
use common::{oughta, read};
use predicates::prelude::*;
use predicates::str::contains;

/// Told to leave AGENTS.md alone, or re-run without a flag, init succeeds and sets up CI; told
/// to write the section, it refuses with E0104. `p` holds an AGENTS.md init can't read as text.
fn refused_only_when_writing(p: &std::path::Path) {
    oughta(p)
        .args(["init", "--agents-md", "no", "--ci-setup", "github"])
        .assert()
        .success();
    assert!(read(p, ".github/workflows/oughta.yml").starts_with("name: oughta\n"));
    oughta(p).arg("init").assert().success().stdout(contains(
        "AGENTS.md: no oughta section; left as it is (`oughta init --agents-md yes` writes it).",
    ));
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .code(2)
        .stderr(predicate::str::starts_with("E0104: "));
}

#[test]
fn init_unreadable_agents_md_refused_only_when_writing() {
    // Not UTF-8: UTF-16, as Windows PowerShell 5.1 writes with `>`.
    let utf16: Vec<u8> = [0xFF, 0xFE]
        .into_iter()
        .chain("# Mine\r\n".encode_utf16().flat_map(u16::to_le_bytes))
        .collect();
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    std::fs::write(p.join("AGENTS.md"), &utf16).unwrap();
    refused_only_when_writing(p);
    assert_eq!(std::fs::read(p.join("AGENTS.md")).unwrap(), utf16);

    // Not a file: a folder.
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    common::write(p, "AGENTS.md/mine.txt", "mine");
    refused_only_when_writing(p);
    assert_eq!(read(p, "AGENTS.md/mine.txt"), "mine");
    assert_eq!(std::fs::read_dir(p.join("AGENTS.md")).unwrap().count(), 1);
}
