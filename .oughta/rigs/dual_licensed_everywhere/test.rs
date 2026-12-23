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
    // npm leaves out a listed file that's missing: the release workflow copies both into npm/
    // before it packs the launcher there.
    let release = file(".github/workflows/release.yml");
    let step = &release[release
        .find("      - name: Package the npm launcher\n")
        .expect("a step packing the launcher")..];
    let step = &step[..step[1..].find("\n      - ").map_or(step.len(), |e| e + 2)];
    let copied = step
        .lines()
        .position(|l| {
            let words: Vec<&str> = l.split_whitespace().collect();
            words.first() == Some(&"cp")
                && words.contains(&"LICENSE-MIT")
                && words.contains(&"LICENSE-APACHE")
                && words.last() == Some(&"npm/")
        })
        .unwrap_or_else(|| panic!("the licenses aren't copied into npm/:\n{step}"));
    let packed = step
        .lines()
        .position(|l| l.trim_start().starts_with("cd npm"))
        .zip(step.lines().position(|l| l.contains("npm pack")))
        .unwrap_or_else(|| panic!("the launcher isn't packed in npm/:\n{step}"));
    assert!(
        copied < packed.0 && packed.0 < packed.1,
        "npm packs before the licenses are in npm/:\n{step}"
    );
    assert!(file("LICENSE-MIT").contains("MIT License"));
    assert!(file("LICENSE-APACHE").contains("Apache License"));
    assert!(file("README.md").ends_with(
        "## License\n\nLicensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.\n"
    ));
}
