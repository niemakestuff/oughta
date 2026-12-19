use crate::common;
use common::{assert_has, file};

#[test]
fn release_versions_come_from_the_tag() {
    let package: serde_json::Value = serde_json::from_str(&file("npm/package.json")).unwrap();
    assert_eq!(package["version"], "0.0.0");
    let optional = package["optionalDependencies"].as_object().unwrap();
    assert_eq!(optional.len(), 6);
    for (name, version) in optional {
        assert_eq!(version, "0.0.0", "{name}");
    }
    let release = file(".github/workflows/release.yml");
    assert_has(
        "release.yml",
        &release,
        &[
            "VERSION=\"${GITHUB_REF_NAME#v}\"",
            // Platform packages and wheels.
            "\"name\": \"@oughta/$NPM_PLATFORM\", \"version\": \"$VERSION\"",
            "Version: \" + version",
            "wheel = f\"out/oughta-{version}-py3-none-{tags}.whl\"",
            // The launcher and its dependencies.
            "p.version = process.argv[1];",
            "for (const k of Object.keys(p.optionalDependencies)) p.optionalDependencies[k] = process.argv[1];",
        ],
    );
    // npm: every platform package before the launcher.
    let publish = &release[release.find("  publish:").expect("a publish job")..];
    let loop_line = publish
        .lines()
        .find(|l| l.trim_start().starts_with("for f in artifacts/out/oughta-"))
        .expect("the npm publish loop");
    let launcher = loop_line
        .find("oughta-\"$VERSION\".tgz")
        .expect("the launcher");
    for platform in ["oughta-linux-", "oughta-darwin-", "oughta-win32-"] {
        let at = loop_line
            .find(platform)
            .unwrap_or_else(|| panic!("{platform}"));
        assert!(at < launcher, "{platform} after the launcher");
    }
}
