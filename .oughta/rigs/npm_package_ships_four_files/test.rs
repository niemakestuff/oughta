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
    // npm/ holds only the launcher: the release workflow copies the other three in before it
    // packs, and npm leaves out a listed file that's missing without a word.
    let release = file(".github/workflows/release.yml");
    let step = &release[release
        .find("      - name: Package the npm launcher\n")
        .expect("a step packing the launcher")..];
    let step = &step[..step[1..].find("\n      - ").map_or(step.len(), |e| e + 2)];
    let copied = step
        .find("\n          cp README.md LICENSE-MIT LICENSE-APACHE npm/\n")
        .unwrap_or_else(|| panic!("the README and licenses aren't copied into npm/:\n{step}"));
    let entered = step.find("\n          cd npm\n").expect("cd npm");
    let packed = step
        .find("npm pack --pack-destination ../out\n")
        .unwrap_or_else(|| panic!("the launcher isn't packed:\n{step}"));
    assert!(
        copied < entered && entered < packed,
        "npm packs before the README and licenses are in npm/:\n{step}"
    );
}
