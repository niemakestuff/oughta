use crate::common;
use common::file;

#[test]
fn npm_package_ships_four_files() {
    let npm: serde_json::Value = serde_json::from_str(&file("npm/package.json")).unwrap();
    assert_eq!(
        npm["files"],
        serde_json::json!([
            "bin/oughta.js",
            "README.md",
            "LICENSE-MIT",
            "LICENSE-APACHE"
        ])
    );
}
