use crate::common;
use crate::helpers::init_cli_and_guides::*;
use common::{read, write};

#[test]
fn init_agents_md_left_as_it_is() {
    let dir = common::project();
    let p = dir.path();
    let none =
        "AGENTS.md: no oughta section; left as it is (`oughta init --agents-md yes` writes it).";
    let out = stdout(p, &["init"]);
    assert_lines("init", &out, &[none]);
    assert!(!p.join("AGENTS.md").exists());

    write(p, "AGENTS.md", "# Mine\n");
    let out = stdout(p, &["init"]);
    assert_lines("init", &out, &[none]);
    assert_eq!(read(p, "AGENTS.md"), "# Mine\n");

    write(p, "AGENTS.md", OUTDATED);
    let out = stdout(p, &["init"]);
    assert_lines(
        "init",
        &out,
        &[
            "AGENTS.md: the oughta section is out of date; left as it is (`oughta init --agents-md yes` writes it).",
        ],
    );
    assert_eq!(read(p, "AGENTS.md"), OUTDATED);
}
