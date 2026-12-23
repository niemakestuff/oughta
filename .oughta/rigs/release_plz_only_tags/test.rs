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
            "fetch-depth: 0",
        ],
    );
    // A tag pushed with the default token starts no workflow, so release.yml wouldn't run: every
    // step that can push uses the dedicated token, and nothing uses the default one.
    let steps: Vec<String> = workflow
        .split("\n      - ")
        .skip(1)
        .map(|s| format!("{}\n", s.trim_end()))
        .collect();
    let checkout: Vec<&String> = steps
        .iter()
        .filter(|s| s.starts_with("uses: actions/checkout@"))
        .collect();
    assert_eq!(checkout.len(), 1, "{workflow}");
    assert!(
        checkout[0].contains("\n          token: ${{ secrets.RELEASE_PLZ_TOKEN }}\n"),
        "the checkout doesn't keep the dedicated token for pushing:\n{}",
        checkout[0]
    );
    let actions: Vec<&String> = steps
        .iter()
        .filter(|s| s.contains("uses: release-plz/action@"))
        .collect();
    assert_eq!(actions.len(), 2, "{workflow}");
    for step in actions {
        assert!(
            step.contains("\n          GITHUB_TOKEN: ${{ secrets.RELEASE_PLZ_TOKEN }}\n"),
            "a release-plz step doesn't use the dedicated token:\n{step}"
        );
    }
    for default in ["secrets.GITHUB_TOKEN", "github.token"] {
        assert!(
            !workflow.contains(default),
            "release-plz.yml uses {default}"
        );
    }
    assert!(file("CHANGELOG.md").starts_with("# Changelog"));
}
