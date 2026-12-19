use crate::common;
use crate::helpers::architecture::*;
use common::file;

#[test]
fn toolchain_is_pinned() {
    let toolchain = file("rust-toolchain.toml");
    let channel = toml_section_keys(&toolchain, "[toolchain]")["channel"]
        .trim_matches('"')
        .to_string();
    let pinned = version_parts(&channel);
    assert_eq!(
        pinned.len(),
        3,
        "the channel `{channel}` isn't an exact version"
    );
    let components = &toml_section_keys(&toolchain, "[toolchain]")["components"];
    assert!(components.contains("\"rustfmt\"") && components.contains("\"clippy\""));
    let package = toml_section_keys(&file("Cargo.toml"), "[package]");
    assert_eq!(package["edition"], "\"2024\"");
    let msrv = version_parts(package["rust-version"].trim_matches('"'));
    assert!(
        msrv[..] <= pinned[..msrv.len()],
        "rust-version {msrv:?} is newer than the pinned {channel}"
    );
}
