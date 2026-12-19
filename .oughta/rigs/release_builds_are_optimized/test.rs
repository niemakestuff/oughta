use crate::common;
use common::file;

#[test]
fn release_builds_are_optimized() {
    let manifest = file("Cargo.toml");
    assert!(
        manifest.contains("[profile.release]\nlto = true\ncodegen-units = 1\nstrip = true\n"),
        "Cargo.toml release profile"
    );
}
