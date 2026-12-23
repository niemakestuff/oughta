use crate::common;
use crate::helpers::init::SECTION;
use crate::helpers::init_cli_and_guides::*;
use common::read;

#[test]
fn init_agents_md_added_by_default() {
    let dir = tempfile::tempdir().unwrap();
    let out = stdout(dir.path(), &["init"]);
    assert_lines("init", &out, &["Created AGENTS.md", HINT]);
    let by_default = read(dir.path(), "AGENTS.md");
    assert_eq!(by_default, format!("{SECTION}\n"));
    // The same bare line and file with the flag.
    let dir = tempfile::tempdir().unwrap();
    let out = stdout(dir.path(), &["init", "--agents-md", "yes"]);
    assert_lines("init", &out, &["Created AGENTS.md"]);
    assert_eq!(read(dir.path(), "AGENTS.md"), by_default);
}
