use std::path::Path;

#[test]
fn starlark_crate_is_pinned() {
    let manifest =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).unwrap();
    let line = manifest
        .lines()
        .find(|l| l.trim_start().starts_with("starlark ="))
        .expect("starlark is a dependency");
    let version = line.split('"').nth(1).unwrap_or("");
    assert!(
        version.starts_with('=') && version[1..].split('.').count() == 3,
        "starlark must be pinned to one exact version: {line}"
    );
}
