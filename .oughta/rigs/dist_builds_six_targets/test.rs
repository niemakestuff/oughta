use crate::common;
use crate::helpers::release::*;
use common::assert_has;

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
    let release = file(".github/workflows/release.yml");
    for (target, platform) in TARGETS {
        assert_has(
            "release.yml",
            &release,
            &[&format!("target: {target},"), &format!("npm: {platform},")],
        );
    }
}
