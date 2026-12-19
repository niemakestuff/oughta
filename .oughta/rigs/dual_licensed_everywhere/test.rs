use crate::common;
use common::{file, root};

#[test]
fn dual_licensed_everywhere() {
    let manifest = file("Cargo.toml");
    assert!(manifest.contains("\nlicense = \"MIT OR Apache-2.0\"\n"));
    let npm: serde_json::Value = serde_json::from_str(&file("npm/package.json")).unwrap();
    assert_eq!(npm["license"], "MIT OR Apache-2.0");
    let files = npm["files"].as_array().unwrap();
    for license in ["LICENSE-MIT", "LICENSE-APACHE"] {
        assert!(root().join(license).is_file(), "{license} missing");
        assert!(files.iter().any(|f| f == license), "npm ships no {license}");
    }
    assert!(file("LICENSE-MIT").contains("MIT License"));
    assert!(file("LICENSE-APACHE").contains("Apache License"));
    assert!(file("README.md").ends_with(
        "## License\n\nLicensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.\n"
    ));
}
