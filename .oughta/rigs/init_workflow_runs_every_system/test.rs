use crate::common;
use crate::helpers::init_cli_and_guides::*;
use common::{assert_has, read};

#[test]
fn init_workflow_runs_every_system() {
    let dir = common::project();
    let p = dir.path();
    stdout(p, &["init", "--ci-setup", "github"]);
    let workflow = read(p, WORKFLOW);
    assert_has(
        "oughta.yml",
        &workflow,
        &[
            "    strategy:\n      fail-fast: false\n      matrix:\n        os: [ubuntu-latest, macos-latest, windows-latest]\n    runs-on: ${{ matrix.os }}\n",
            "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n",
        ],
    );
}
