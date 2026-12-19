use crate::helpers::init_cli_and_guides::*;

#[test]
fn init_agents_md_no_says_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let out = stdout(
        dir.path(),
        &["init", "--agents-md", "no", "--ci-setup", "none"],
    );
    assert_lines(
        "init",
        &out,
        &["AGENTS.md: skipped (`oughta init --agents-md yes` adds the oughta section)."],
    );
    assert!(!dir.path().join("AGENTS.md").exists());
    // Only when creating the project: a re-run with no says nothing about AGENTS.md.
    let out = stdout(dir.path(), &["init", "--agents-md", "no"]);
    assert!(!out.contains("AGENTS.md"), "{out}");
}
