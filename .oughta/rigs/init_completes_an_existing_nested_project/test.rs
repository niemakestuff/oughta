use crate::common;
use crate::helpers::init_cli_and_guides::*;
use common::read;

#[test]
fn init_completes_an_existing_nested_project() {
    let outer = common::project();
    let inner = outer.path().join("inner");
    std::fs::create_dir_all(inner.join(".oughta")).unwrap();
    let out = stdout(&inner, &["init", "--agents-md", "no", "--ci-setup", "none"]);
    assert_lines(
        "init",
        &out,
        &[
            "Created oughts/",
            "Created .oughta/rigs/",
            "Created .oughta/shared/",
            "Created .oughta/audits/",
            "Created .oughta/.gitignore (keeps rig state and run.lock out of git)",
        ],
    );
    assert!(inner.join("oughts").is_dir());
    assert_eq!(
        read(&inner, ".oughta/.gitignore"),
        "rigs/*/state/\nrun.lock\n"
    );
    // The outer project is untouched: it still has no inner rigs or oughts.
    assert!(!outer.path().join("oughts/inner").exists());
}
