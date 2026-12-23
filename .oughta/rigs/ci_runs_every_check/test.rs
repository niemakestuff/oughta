use crate::common;
use common::file;

/// ci.yml as GitHub runs it: without comments, which run nothing, and without step names, which
/// say nothing about what a step runs.
fn workflow() -> String {
    file(".github/workflows/ci.yml")
        .lines()
        .filter(|l| !l.trim_start().starts_with("- name:") && !l.trim_start().starts_with('#'))
        .map(|l| l.find(" #").map_or(l, |at| &l[..at]).trim_end())
        .map(|l| format!("{l}\n"))
        .collect()
}

/// The text of the job `name`, up to the next job.
fn job<'a>(ci: &'a str, name: &str) -> &'a str {
    let start = ci
        .find(&format!("\n  {name}:\n"))
        .unwrap_or_else(|| panic!("ci.yml has no {name} job"))
        + 1;
    let rest = &ci[start..];
    let mut end = rest.find('\n').map_or(rest.len(), |e| e + 1);
    for line in rest[end..].split_inclusive('\n') {
        if line.starts_with("  ") && !line.starts_with("   ") {
            break;
        }
        end += line.len();
    }
    &rest[..end]
}

/// Asserts that `text` holds each of `steps`, in order.
fn in_order(what: &str, text: &str, steps: &[&str]) {
    let mut from = 0;
    for step in steps {
        let at = text[from..]
            .find(step)
            .unwrap_or_else(|| panic!("{what}: {step} missing or out of order:\n{text}"));
        from += at + step.len();
    }
}

#[test]
fn ci_runs_every_check() {
    let ci = workflow();
    for needed in [
        "push:
    branches: [main]",
        "pull_request:",
        "group: ci-${{ github.ref }}",
        "cancel-in-progress: true",
    ] {
        assert!(ci.contains(needed), "ci.yml lacks {needed}");
    }
    // No step may fail without failing the run, or be skipped, but installing the released
    // oughta when the cache has it.
    assert!(
        !ci.contains("continue-on-error"),
        "a step of ci.yml may fail"
    );
    let conditions: Vec<&str> = ci
        .lines()
        .map(|l| l.trim_start().trim_start_matches("- "))
        .filter(|l| l.starts_with("if:"))
        .collect();
    assert_eq!(
        conditions,
        ["if: steps.oughta.outputs.cache-hit != 'true'"],
        "ci.yml skips a step"
    );

    // Lint runs once, on Linux, for every target: only the test job needs each system.
    let lint = job(&ci, "lint");
    assert!(lint.contains("    runs-on: ubuntu-latest\n"), "{lint}");
    assert!(!lint.contains("matrix"), "{lint}");
    in_order(
        "the lint job",
        lint,
        &[
            "      - run: cargo fmt --check\n",
            "      - run: cargo clippy --all-targets -- -D warnings\n",
            "      - run: cargo clippy --all-targets --target x86_64-apple-darwin -- -D warnings\n",
            "      - run: cargo clippy --all-targets --target x86_64-pc-windows-msvc -- -D warnings\n",
        ],
    );

    // Tests run on each system, with full history and symlinks.
    let test = job(&ci, "test");
    assert!(
        test.contains("        os: [ubuntu-latest, macos-15, windows-latest]\n"),
        "{test}"
    );
    assert!(test.contains("    runs-on: ${{ matrix.os }}\n"), "{test}");
    in_order(
        "the test job",
        test,
        &[
            "      - run: git config --global core.symlinks true\n",
            "      - uses: actions/checkout@",
            "          fetch-depth: 0\n",
            // cargo test runs every test target but the two the rigs run, so no test runs twice; a
            // new test file is picked up by itself.
            "        run: cargo test $(for f in tests/*.rs; do t=$(basename \"$f\" .rs); [ \"$t\" = rigs ] || echo \"--test $t\"; done)\n",
            "        run: oughta drill tool\n",
            "        run: oughta run tool --skip-cue\n",
            "          oughta run canary --format json > canary.json\n",
            "          test \"$code\" = 1\n",
            "          grep -q '\"verdict\": \"FAIL\"' canary.json\n",
        ],
    );
    assert!(
        !ci.contains("run: cargo test\n"),
        "ci.yml runs the rigs' tests twice"
    );
    let shared = file(".oughta/shared/cargo_test.star");
    assert!(
        shared.contains(
            "NATIVE_TEST_TARGETS = {\"oughta\": [\"--bin\", \"oughta\"], \"rigs\": [\"--test\", \"rigs\"]}"
        ),
        "the targets cargo test skips are the ones the rigs run"
    );

    // cargo-deny runs every check deny.toml sets up, not a chosen few.
    let deny_job = job(&ci, "deny");
    let steps: Vec<&str> = deny_job
        .lines()
        .skip(1)
        .filter(|l| l.starts_with("      "))
        .map(str::trim)
        .collect();
    assert_eq!(steps.len(), 2, "{deny_job}");
    assert!(
        steps[0].starts_with("- uses: actions/checkout@"),
        "{deny_job}"
    );
    assert!(
        steps[1].starts_with("- uses: EmbarkStudios/cargo-deny-action@"),
        "{deny_job}"
    );
    let deny = file("deny.toml");
    for section in ["[licenses]", "[bans]", "[advisories]"] {
        assert!(deny.contains(section), "deny.toml lacks {section}");
    }
}
