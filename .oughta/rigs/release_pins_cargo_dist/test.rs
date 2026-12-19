use crate::common;
use common::file;

#[test]
fn release_pins_cargo_dist() {
    let release = file(".github/workflows/release.yml");
    let set: Vec<&str> = release
        .lines()
        .filter_map(|l| l.trim().strip_prefix("DIST_VERSION:"))
        .map(|v| v.trim().trim_matches('"'))
        .collect();
    assert_eq!(set.len(), 1, "release.yml sets DIST_VERSION once: {set:?}");
    let version = set[0];
    let pinned = file("dist-workspace.toml")
        .lines()
        .find_map(|l| l.trim().strip_prefix("cargo-dist-version = "))
        .expect("dist-workspace.toml sets cargo-dist-version")
        .trim_matches('"')
        .to_string();
    assert_eq!(
        version, pinned,
        "release.yml's DIST_VERSION is dist-workspace.toml's cargo-dist-version"
    );
    let parts: Vec<&str> = version.split('.').collect();
    assert!(
        parts.len() == 3 && parts.iter().all(|p| p.parse::<u32>().is_ok()),
        "DIST_VERSION is an exact version: {version}"
    );
    let installs: Vec<&str> = release
        .lines()
        .filter(|l| l.contains("cargo install cargo-dist"))
        .collect();
    assert!(installs.len() >= 2, "every job that builds installs dist");
    for line in installs {
        assert!(
            line.ends_with("cargo install cargo-dist --version \"$DIST_VERSION\" --locked"),
            "{line}"
        );
    }
}
