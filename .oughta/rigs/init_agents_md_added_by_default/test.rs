use crate::common;
use crate::helpers::init_cli_and_guides::*;
use common::read;

#[test]
fn init_agents_md_added_by_default() {
    let dir = tempfile::tempdir().unwrap();
    let out = stdout(dir.path(), &["init"]);
    assert_lines("init", &out, &["Created AGENTS.md", HINT]);
    assert_eq!(read(dir.path(), "AGENTS.md"), agents_section());
    // The same bare line with the flag.
    let dir = tempfile::tempdir().unwrap();
    let out = stdout(dir.path(), &["init", "--agents-md", "yes"]);
    assert_lines("init", &out, &["Created AGENTS.md"]);
    assert_eq!(read(dir.path(), "AGENTS.md"), agents_section());
}
