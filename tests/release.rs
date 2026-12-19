//! Distribution: the files that release oughta, and what they promise.

mod common;

use std::path::Path;

use common::{assert_has, oughta};

fn file(rel: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(root.join(rel))
        .unwrap_or_else(|e| panic!("{rel}: {e}"))
        .replace("\r\n", "\n")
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

#[test]
fn release_workflow_smoke_tests_then_publishes_everywhere() {
    let release = file(".github/workflows/release.yml");
    assert_has(
        "release.yml",
        &release,
        &[
            "tags: [\"v[0-9]+.[0-9]+.[0-9]+\"]\n",
            "dist build",
            // Wheels: the binary in .data/scripts, Linux tagged manylinux and musllinux.
            ".data/scripts/",
            "manylinux_2_17_x86_64.manylinux2014_x86_64.musllinux_1_2_x86_64",
            "manylinux_2_17_aarch64.manylinux2014_aarch64.musllinux_1_2_aarch64",
            // Smoke tests from each built package: Linux and Windows hold publishing up; macOS
            // runs too, but GitHub's macOS runners are sometimes not available for long.
            "  smoke:
    needs: [build, global]
    strategy:
      fail-fast: false
      matrix:
        os: [ubuntu-latest, windows-latest]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
      - run: rustup show active-toolchain || rustup toolchain install
      - uses: ./.github/actions/smoke
",
            "  smoke-macos:
    needs: [build, global]
    runs-on: macos-latest
    continue-on-error: true
    steps:
      - uses: actions/checkout@v4
      - run: rustup show active-toolchain || rustup toolchain install
      - uses: ./.github/actions/smoke
",
            "  publish:
    needs: smoke
",
        ],
    );
    let smoke = file(".github/actions/smoke/action.yml");
    assert_has(
        "the smoke action",
        &smoke,
        &[
            "using: composite",
            // The packaged crate, as crates.io gets it, not the checkout.
            "cargo package --locked --no-verify\n",
            "tar -xzf target/package/oughta-*.crate -C crate-src\n",
            "cargo install --path crate-src/oughta-* --locked --root crate-install\n",
            "pip install --no-index --find-links artifacts/out oughta",
            "npm install \"../artifacts/out/oughta-$VERSION.tgz\" \"../artifacts/out/oughta-$PLATFORM-$VERSION.tgz\"",
        ],
    );
    assert!(
        !smoke.contains("cargo install --path ."),
        "the smoke test installs the checkout, not the packaged crate"
    );
    for installed in [
        "crate-install/bin/oughta",
        "\"$BIN/oughta\"",
        "npx --no-install oughta",
    ] {
        assert_has(
            "the smoke action",
            &smoke,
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
            &format!(
                "        if: runner.os != 'Windows'\n        run: curl --proto '=https' --tlsv1.2 -LsSf https://github.com/niemakestuff/oughta/releases/download/v{version}/oughta-installer.sh | sh\n"
            ),
            &format!(
                "        if: runner.os == 'Windows'\n        run: powershell -ExecutionPolicy Bypass -c \"irm https://github.com/niemakestuff/oughta/releases/download/v{version}/oughta-installer.ps1 | iex\"\n"
            ),
        ],
    );
    assert_eq!(
        workflow.matches("oughta-installer").count(),
        2,
        "{workflow}"
    );
    for needs in ["setup-node", "setup-python", "npm ", "npx ", "pip ", "uvx "] {
        assert!(!workflow.contains(needs), "the workflow uses {needs}");
    }
}

/// Builds a wheel with release.yml's own script and checks its binary the way pip does:
/// pip sets the executable bit only on an entry whose mode is a regular file with an x bit.
#[test]
fn wheel_binary_is_executable() {
    let release = file(".github/workflows/release.yml");
    let start = release.find("<<'PY'\n").expect("the wheel script") + "<<'PY'\n".len();
    let end = start + release[start..].find("\n          PY\n").expect("its end");
    let script: String = release[start..end]
        .lines()
        .map(|l| l.strip_prefix("          ").unwrap_or(l))
        .collect::<Vec<_>>()
        .join("\n");
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    std::fs::create_dir(p.join("out")).unwrap();
    std::fs::write(p.join("build.py"), script).unwrap();
    std::fs::write(p.join("oughta"), b"binary").unwrap();
    let check = "import stat, sys, zipfile\n\
        z = zipfile.ZipFile(sys.argv[1])\n\
        mode = z.getinfo('oughta-1.2.3.data/scripts/oughta').external_attr >> 16\n\
        print(oct(mode))\n\
        sys.exit(0 if stat.S_ISREG(mode) and mode & 0o777 == 0o755 else 1)\n";
    std::fs::write(p.join("check.py"), check).unwrap();
    let python = ["python3", "python"]
        .into_iter()
        .find(|py| {
            std::process::Command::new(py)
                .arg("--version")
                .output()
                .is_ok_and(|o| o.status.success())
        })
        .expect("Python, to run the wheel script");
    let built = std::process::Command::new(python)
        .current_dir(p)
        .args([
            "-I",
            "build.py",
            "oughta",
            "1.2.3",
            "linux_x86_64",
            "oughta",
        ])
        .output()
        .unwrap();
    assert!(built.status.success(), "{built:?}");
    let checked = std::process::Command::new(python)
        .current_dir(p)
        .args([
            "-I",
            "check.py",
            "out/oughta-1.2.3-py3-none-linux_x86_64.whl",
        ])
        .output()
        .unwrap();
    assert!(
        checked.status.success(),
        "the binary's mode is {}",
        String::from_utf8_lossy(&checked.stdout).trim()
    );
}
