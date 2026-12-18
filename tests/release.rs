//! Distribution: the files that release oughta, and what they promise.

mod common;

use std::path::Path;

use common::oughta;

fn file(rel: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(root.join(rel))
        .unwrap_or_else(|e| panic!("{rel}: {e}"))
        .replace("\r\n", "\n")
}

fn assert_has(name: &str, text: &str, needed: &[&str]) {
    let missing: Vec<&&str> = needed.iter().filter(|n| !text.contains(**n)).collect();
    assert!(missing.is_empty(), "{name} lacks {missing:?}");
}

/// The six targets, as (Rust target, npm platform).
const TARGETS: [(&str, &str); 6] = [
    ("x86_64-unknown-linux-musl", "linux-x64"),
    ("aarch64-unknown-linux-musl", "linux-arm64"),
    ("x86_64-apple-darwin", "darwin-x64"),
    ("aarch64-apple-darwin", "darwin-arm64"),
    ("x86_64-pc-windows-msvc", "win32-x64"),
    ("aarch64-pc-windows-msvc", "win32-arm64"),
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
    let release = file(".github/workflows/release.yml");
    for (target, platform) in TARGETS {
        assert_has(
            "release.yml",
            &release,
            &[&format!("target: {target},"), &format!("npm: {platform},")],
        );
    }
}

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

#[test]
fn release_workflow_smoke_tests_then_publishes_everywhere() {
    let release = file(".github/workflows/release.yml");
    assert_has(
        "release.yml",
        &release,
        &[
            "tags: [\"v[0-9]+.[0-9]+.[0-9]+*\"]",
            "dist build",
            // Wheels: the binary in .data/scripts, Linux tagged manylinux and musllinux.
            ".data/scripts/",
            "manylinux_2_17_x86_64.manylinux2014_x86_64.musllinux_1_2_x86_64",
            "manylinux_2_17_aarch64.manylinux2014_aarch64.musllinux_1_2_aarch64",
            // Smoke tests on three systems, from each built package.
            "os: [ubuntu-latest, macos-latest, windows-latest]",
            "cargo install --path . --locked",
            "pip install --no-index --find-links artifacts/out oughta",
            "npm install \"../artifacts/out/oughta-$VERSION.tgz\" \"../artifacts/out/oughta-$PLATFORM-$VERSION.tgz\"",
            "needs: smoke",
        ],
    );
    for installed in [
        "crate-install/bin/oughta",
        "\"$BIN/oughta\"",
        "npx --no-install oughta",
    ] {
        assert_has(
            "release.yml",
            &release,
            &[
                &format!("{installed} --version"),
                &format!("{installed} help agents"),
            ],
        );
    }
    // Publishing: GitHub Releases, npm, PyPI, then crates.io last; each skips what's there.
    let publish = &release[release.find("  publish:").expect("a publish job")..];
    let order = [
        "gh release create",
        "npm publish",
        "uv publish",
        "cargo publish --locked",
    ];
    let mut from = 0;
    for step in order {
        let at = publish[from..]
            .find(step)
            .unwrap_or_else(|| panic!("publish: {step} missing or out of order"));
        from += at + step.len();
    }
    assert_has(
        "release.yml publish",
        publish,
        &[
            "gh release view",
            "--clobber",
            "npm view",
            "--check-url",
            "cargo search oughta",
        ],
    );
}

#[test]
fn npm_launcher_downloads_nothing() {
    let package: serde_json::Value = serde_json::from_str(&file("npm/package.json")).unwrap();
    assert_eq!(package["name"], "oughta");
    assert_eq!(package["bin"]["oughta"], "bin/oughta.js");
    assert!(
        package.get("scripts").is_none(),
        "npm/package.json has scripts"
    );
    let optional: Vec<&String> = package["optionalDependencies"]
        .as_object()
        .expect("optionalDependencies")
        .keys()
        .collect();
    let expected: Vec<String> = TARGETS
        .iter()
        .map(|(_, p)| format!("@oughta/{p}"))
        .collect();
    assert_eq!(optional, expected.iter().collect::<Vec<_>>());
    let launcher = file("npm/bin/oughta.js");
    assert_has(
        "npm/bin/oughta.js",
        &launcher,
        &[
            "require.resolve(`@oughta/${key}/package.json`)",
            "spawn(exe, process.argv.slice(2), { stdio: \"inherit\" })",
        ],
    );
    for network in ["http", "fetch(", "download("] {
        assert!(
            !launcher.to_lowercase().contains(network),
            "the launcher mentions {network}"
        );
    }
    for (_, platform) in TARGETS {
        assert!(launcher.contains(&format!("\"{platform}\"")), "{platform}");
    }
}

#[test]
fn init_ci_workflow_installs_a_pinned_release() {
    let dir = common::project();
    oughta(dir.path())
        .args(["init", "--ci-setup", "github"])
        .assert()
        .success();
    let workflow = common::read(dir.path(), ".github/workflows/oughta.yml");
    let version = env!("CARGO_PKG_VERSION");
    assert_has(
        "oughta.yml",
        &workflow,
        &[
            &format!("releases/download/v{version}/oughta-installer.sh | sh"),
            &format!("releases/download/v{version}/oughta-installer.ps1 | iex"),
        ],
    );
    for needs in ["setup-node", "setup-python", "npm ", "npx ", "pip ", "uvx "] {
        assert!(!workflow.contains(needs), "the workflow uses {needs}");
    }
}
