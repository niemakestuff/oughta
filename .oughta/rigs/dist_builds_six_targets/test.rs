use crate::common;
use crate::helpers::release::*;
use common::assert_has;

/// Each target's wheel platform tag, in the order of `TARGETS`.
const WHEEL_TAGS: [&str; 6] = [
    "\"manylinux_2_17_x86_64.manylinux2014_x86_64.musllinux_1_2_x86_64\"",
    "\"manylinux_2_17_aarch64.manylinux2014_aarch64.musllinux_1_2_aarch64\"",
    "macosx_10_12_x86_64",
    "macosx_11_0_arm64",
    "win_amd64",
    "win_arm64",
];

#[test]
fn dist_builds_six_targets() {
    let dist = file("dist-workspace.toml");
    let listed: Vec<&str> = dist
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with('"') && l.ends_with("\","))
        .map(|l| l.trim_matches([',', '"']))
        .collect();
    let expected: Vec<&str> = TARGETS.iter().map(|(t, _)| *t).collect();
    assert_eq!(listed, expected, "dist-workspace.toml targets");
    assert_has(
        "dist-workspace.toml",
        &dist,
        &["installers = [\"shell\", \"powershell\"]"],
    );
    // One build matrix entry per target, with its own npm platform and wheel tag.
    let release = file(".github/workflows/release.yml");
    let entries: Vec<&str> = release
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("- { target: "))
        .collect();
    assert_eq!(entries.len(), TARGETS.len(), "{entries:#?}");
    for ((target, platform), wheel) in TARGETS.into_iter().zip(WHEEL_TAGS) {
        let entry = entries
            .iter()
            .find(|l| l.starts_with(&format!("- {{ target: {target}, ")))
            .unwrap_or_else(|| panic!("release.yml builds no {target}"));
        for needed in [format!(" npm: {platform},"), format!(" wheel: {wheel} }}")] {
            assert!(entry.contains(&needed), "{target}: no{needed} in {entry}");
        }
    }
}
