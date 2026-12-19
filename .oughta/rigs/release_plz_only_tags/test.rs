use crate::common;
use crate::helpers::release::*;
use common::assert_has;

#[test]
fn release_plz_only_tags() {
    let config = file("release-plz.toml");
    assert_has(
        "release-plz.toml",
        &config,
        &[
            "git_only = true",
            "publish = false",
            "git_release_enable = false",
            "changelog_update = true",
        ],
    );
    let workflow = file(".github/workflows/release-plz.yml");
    assert_has(
        "release-plz.yml",
        &workflow,
        &[
            "branches: [main]",
            "command: release-pr",
            "command: release\n",
            "secrets.RELEASE_PLZ_TOKEN",
            "fetch-depth: 0",
        ],
    );
    assert!(!workflow.contains("secrets.GITHUB_TOKEN"));
    assert!(file("CHANGELOG.md").starts_with("# Changelog"));
}
