use crate::common;
use common::file;

#[test]
fn release_runs_on_version_tags() {
    let release = file(".github/workflows/release.yml");
    let on = release
        .split("\non:\n")
        .nth(1)
        .and_then(|t| t.split("\n\n").next())
        .expect("release.yml has an on: block");
    // No `*` after the patch number: a filter must match the whole tag, so v1.2.3-rc.1 doesn't
    // start a release.
    assert_eq!(on, "  push:\n    tags: [\"v[0-9]+.[0-9]+.[0-9]+\"]");
}
