use crate::common;
use crate::helpers::cli_and_workflows::*;
use common::assert_has;

#[test]
fn ci_matrix_never_cancels() {
    assert_has(
        "ci.yml's test job",
        &ci_job("test"),
        &[
            "fail-fast: false",
            "os: [ubuntu-latest, macos-15, windows-latest]",
            "runs-on: ${{ matrix.os }}",
        ],
    );
    // Lint checks every target from one Linux job: clippy only checks, so it needs no other runner.
    // The plain clippy line lints the runner's own target, Linux.
    let lint = ci_job("lint");
    assert_has(
        "ci.yml's lint job",
        &lint,
        &[
            "runs-on: ubuntu-latest",
            "run: cargo clippy --all-targets -- -D warnings\n",
            "run: cargo clippy --all-targets --target x86_64-apple-darwin -- -D warnings\n",
            "run: cargo clippy --all-targets --target x86_64-pc-windows-msvc -- -D warnings\n",
        ],
    );
    assert!(
        !lint.contains("strategy:") && !lint.contains("matrix"),
        "ci.yml's lint job runs once, from no matrix"
    );
}
