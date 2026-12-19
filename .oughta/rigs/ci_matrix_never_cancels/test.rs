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
            "os: [ubuntu-latest, macos-latest, windows-latest]",
            "runs-on: ${{ matrix.os }}",
        ],
    );
    // Lint checks every target from one Linux job: clippy only checks, so it needs no other runner.
    assert_has(
        "ci.yml's lint job",
        &ci_job("lint"),
        &[
            "runs-on: ubuntu-latest",
            "--target x86_64-apple-darwin",
            "--target x86_64-pc-windows-msvc",
        ],
    );
}
