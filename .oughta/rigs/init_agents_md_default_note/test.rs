use crate::common;
use crate::helpers::init_cli_and_guides::*;
use common::read;

#[test]
fn init_agents_md_default_note() {
    let dir = tempfile::tempdir().unwrap();
    let out = stdout(dir.path(), &["init"]);
    assert_lines(
        "init",
        &out,
        &[
            "Created AGENTS.md with the oughta section (the default; `oughta init --agents-md no` skips it).",
            HINT,
        ],
    );
    assert_eq!(read(dir.path(), "AGENTS.md"), agents_section());
    // With the flag, there's no note.
    let dir = tempfile::tempdir().unwrap();
    let out = stdout(dir.path(), &["init", "--agents-md", "yes"]);
    assert_lines(
        "init",
        &out,
        &["Created AGENTS.md with the oughta section."],
    );
    assert_eq!(read(dir.path(), "AGENTS.md"), agents_section());
}
