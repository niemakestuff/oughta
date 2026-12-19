use crate::common;
use crate::helpers::init_cli_and_guides::*;
use common::write;

#[test]
fn init_agents_md_added_or_updated() {
    let dir = common::project();
    let p = dir.path();
    write(p, "AGENTS.md", "# Mine\n");
    let out = stdout(p, &["init", "--agents-md", "yes"]);
    assert_followed_by(&out, "Added the oughta section in AGENTS.md.", HINT);

    write(p, "AGENTS.md", OUTDATED);
    let out = stdout(p, &["init", "--agents-md", "yes"]);
    assert_followed_by(&out, "Updated the oughta section in AGENTS.md.", HINT);
}
