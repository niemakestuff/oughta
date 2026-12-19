use crate::common;
use common::{file, root};

#[test]
fn single_binary_crate_with_the_planned_modules() {
    let manifest = file("Cargo.toml");
    assert!(!manifest.contains("[lib]"), "Cargo.toml declares a library");
    assert!(
        !manifest.contains("[workspace]"),
        "Cargo.toml declares a workspace"
    );
    assert!(!root().join("src/lib.rs").exists(), "src/lib.rs exists");
    // One binary: no [[bin]] target and no src/bin/ beside the default src/main.rs.
    assert!(
        !manifest.contains("[[bin]]"),
        "Cargo.toml declares a binary"
    );
    assert!(!root().join("src/bin").exists(), "src/bin/ exists");
    for module in [
        "main.rs",
        "cli.rs",
        "project.rs",
        "spec.rs",
        "lock.rs",
        "hash.rs",
        "drift.rs",
        "rig/mod.rs",
        "command.rs",
        "audit.rs",
        "runner.rs",
        "state.rs",
        "report.rs",
        "help.rs",
        "init.rs",
    ] {
        assert!(
            root().join("src").join(module).is_file(),
            "src/{module} missing"
        );
    }
    assert!(root().join("docs").is_dir() && root().join("examples").is_dir());
    assert!(file("src/help.rs").contains("include_dir!(\"$CARGO_MANIFEST_DIR/docs\")"));
}
