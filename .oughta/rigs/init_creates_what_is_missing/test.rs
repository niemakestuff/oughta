use crate::common;
use common::{oughta, output, read, write};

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

#[test]
fn init_creates_each_missing_part() {
    // Each part on its own: a project missing only that one gets it back, and nothing else.
    for (part, line) in [
        ("oughts", "Created oughts/"),
        (".oughta/rigs", "Created .oughta/rigs/"),
        (".oughta/shared", "Created .oughta/shared/"),
        (".oughta/audits", "Created .oughta/audits/"),
        (".oughta/.gitignore", "Created .oughta/.gitignore"),
    ] {
        let dir = common::project();
        let p = dir.path();
        let gitignore = read(p, ".oughta/.gitignore");
        let path = p.join(part);
        if path.is_dir() {
            std::fs::remove_dir(&path).unwrap();
        } else {
            std::fs::remove_file(&path).unwrap();
        }
        let (code, out, err) = output(p, &["init", "--agents-md", "no", "--ci-setup", "none"]);
        assert_eq!(code, 0, "{part}: {err}");
        let created: Vec<&str> = out
            .lines()
            .filter(|l| l.starts_with("Created ") || l.starts_with("Updated "))
            .collect();
        assert_eq!(created, [line], "{part} removed:\n{out}");
        assert!(path.exists(), "{part} not created");
        assert_eq!(read(p, ".oughta/.gitignore"), gitignore);
    }
    // A project without a .gitignore of its own doesn't get one.
    let dir = tempfile::tempdir().unwrap();
    oughta(dir.path())
        .args(["init", "--agents-md", "no", "--ci-setup", "none"])
        .assert()
        .success();
    assert!(!dir.path().join(".gitignore").exists());
}
