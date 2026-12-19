use crate::common;
use common::file;

/// Whether `version` is an exact `MAJOR.MINOR.PATCH`.
fn exact(version: &str) -> bool {
    let parts: Vec<&str> = version.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

#[test]
fn publish_tools_pinned_exactly() {
    assert!(exact("11.21.3") && !exact("11") && !exact("11.x") && !exact("latest"));
    let release = file(".github/workflows/release.yml");
    let publish = release
        .split("\n  publish:\n")
        .nth(1)
        .expect("release.yml has a publish job");
    // npm: `npm install -g npm@X.Y.Z`.
    let npm = publish
        .split("npm install -g npm@")
        .nth(1)
        .expect("the publish job installs npm")
        .split_whitespace()
        .next()
        .unwrap();
    assert!(exact(npm), "npm@{npm} isn't an exact version");
    // uv: setup-uv with `version: "X.Y.Z"` right under it.
    let uv = publish
        .split("astral-sh/setup-uv@")
        .nth(1)
        .expect("the publish job sets up uv");
    let version = uv
        .lines()
        .take(4)
        .find_map(|l| l.trim().strip_prefix("version: "))
        .map(|v| v.trim_matches('"'))
        .expect("setup-uv is given a version");
    assert!(exact(version), "uv {version} isn't an exact version");
}
