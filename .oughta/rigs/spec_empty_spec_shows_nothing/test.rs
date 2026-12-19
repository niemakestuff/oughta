use crate::common;
use common::oughta;
use common::write;
use predicates::str::contains;

#[test]
fn spec_empty_spec_shows_nothing() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/README.md", "# The spec\n");
    write(p, "oughts/drafts/idea.txt", "later\n");
    assert_eq!(
        crate::helpers::spec_behaviors::status_ok(p).trim(),
        "nothing to show"
    );
    std::fs::remove_dir_all(p.join("oughts")).unwrap();
    assert_eq!(
        crate::helpers::spec_behaviors::status_ok(p).trim(),
        "nothing to show"
    );
}

#[test]
fn empty_or_missing_spec_is_valid() {
    let dir = common::project();
    std::fs::remove_dir(dir.path().join("oughts")).unwrap();
    oughta(dir.path())
        .arg("status")
        .assert()
        .success()
        .stdout(contains("nothing to show"));
}
