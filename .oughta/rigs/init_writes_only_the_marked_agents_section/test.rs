use crate::common;
use crate::helpers::init::*;
use common::{oughta, read, write};
use predicates::str::contains;

#[test]
fn init_creates_agents_md_with_only_the_section() {
    let dir = common::project();
    let p = dir.path();
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .success();
    assert_eq!(read(p, "AGENTS.md"), format!("{SECTION}\n"));
}

#[test]
fn init_updates_only_the_marked_section_of_agents_md() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "AGENTS.md",
        "# Mine\n\nbefore\n<!-- oughta:start -->\nold text\n<!-- oughta:end -->\nafter\n",
    );
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .success()
        .stdout(contains("CLAUDE.md"));
    assert_eq!(
        read(p, "AGENTS.md"),
        format!("# Mine\n\nbefore\n{SECTION}\nafter\n")
    );
}

#[test]
fn init_appends_the_section_to_an_existing_agents_md() {
    let dir = common::project();
    let p = dir.path();
    write(p, "AGENTS.md", "# Mine\nkeep this");
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .success();
    assert_eq!(
        read(p, "AGENTS.md"),
        format!("# Mine\nkeep this\n\n{SECTION}\n")
    );
}

#[test]
fn init_refuses_an_unmatched_marker_in_agents_md() {
    let dir = common::project();
    let p = dir.path();
    let text = "<!-- oughta:start -->\nno end\n";
    write(p, "AGENTS.md", text);
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .code(2)
        .stderr(contains("E0802"));
    assert_eq!(read(p, "AGENTS.md"), text);
}
