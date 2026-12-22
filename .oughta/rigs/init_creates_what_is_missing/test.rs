use crate::common;
use common::{oughta, read, write};

#[test]
fn init_creates_the_structure() {
    let dir = tempfile::tempdir().unwrap();
    // The project's own .gitignore is never touched.
    write(dir.path(), ".gitignore", "target/\n");
    oughta(dir.path())
        .args(["init", "--agents-md", "no", "--ci-setup", "none"])
        .assert()
        .success();
    for sub in ["oughts", ".oughta/rigs", ".oughta/shared", ".oughta/audits"] {
        assert!(dir.path().join(sub).is_dir(), "{sub} missing");
    }
    let gitignore = read(dir.path(), ".oughta/.gitignore");
    assert!(gitignore.lines().any(|l| l == "rigs/*/state/"));
    assert!(gitignore.lines().any(|l| l == "run.guard"));
    assert_eq!(read(dir.path(), ".gitignore"), "target/\n");
}
