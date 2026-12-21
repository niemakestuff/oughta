use crate::common;
use crate::helpers::release::*;
use common::assert_has;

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
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - run: rustup show active-toolchain || rustup toolchain install
      - uses: ./.github/actions/smoke
",
            "  smoke-macos:
    needs: [build, global]
    runs-on: macos-latest
    continue-on-error: true
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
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
    // The crate builds the same source everywhere: it's smoke-tested on Linux only.
    let crate_step = &smoke[smoke.find("- name: The crate").expect("a crate step")..];
    let crate_step = &crate_step[..crate_step[1..]
        .find("- name:")
        .map_or(crate_step.len(), |e| e + 1)];
    assert!(
        crate_step.contains("if: runner.os == 'Linux'\n"),
        "{crate_step}"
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
