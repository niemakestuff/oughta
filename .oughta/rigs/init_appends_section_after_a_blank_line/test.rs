use crate::common;
use crate::helpers::init::*;
use common::{oughta, read, write};
use predicates::str::contains;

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
    // A last line already ended gets no second line ending.
    let dir = common::project();
    let p = dir.path();
    write(p, "AGENTS.md", "# Mine\nkeep this\n");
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
fn init_defaults_on_a_new_project_add_agents_md_and_ci() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    oughta(p)
        .arg("init")
        .assert()
        .success()
        .stdout(contains("Created AGENTS.md\n"))
        .stdout(contains("Created .github/workflows/oughta.yml\n"))
        .stdout(contains("CLAUDE.md"));
    assert_eq!(read(p, "AGENTS.md"), format!("{SECTION}\n"));
    assert!(p.join(WORKFLOW).is_file());
}
