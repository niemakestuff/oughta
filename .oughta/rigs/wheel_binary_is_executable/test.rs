use crate::common;

/// Builds a wheel with release.yml's own script and checks its binary the way pip does:
/// pip sets the executable bit only on an entry whose mode is a regular file with an x bit.
#[test]
fn wheel_binary_is_executable() {
    let entries = common::release_wheel("oughta");
    let binary = entries
        .iter()
        .find(|e| e.name == "oughta-1.2.3.data/scripts/oughta")
        .expect("the binary in the wheel");
    let regular = binary.mode & 0o170000 == 0o100000;
    assert!(
        regular && binary.mode & 0o777 == 0o755,
        "the binary's mode is {:o}",
        binary.mode
    );
}
