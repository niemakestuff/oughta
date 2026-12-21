use crate::common;
use crate::helpers::cli_and_workflows::*;
use common::assert_has;

#[test]
fn ci_reuses_builds() {
    let lint = ci_job("lint");
    let test = ci_job("test");
    assert_has(
        "ci.yml's lint job",
        &lint,
        &["cargo fmt --check", "cargo clippy"],
    );
    for (name, job) in [("lint", &lint), ("test", &test)] {
        let cache =
            "      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2
        with:
          save-if: ${{ github.ref == 'refs/heads/main' }}
";
        let at = job
            .find(cache)
            .unwrap_or_else(|| panic!("ci.yml's {name} job restores the build cache"));
        assert!(
            at < first_cargo_step(job),
            "{name}: the cache is restored before the first cargo step"
        );
    }
    assert!(!test.contains("cargo fmt") && !test.contains("cargo clippy"));
    assert_has(
        "ci.yml's test job",
        &test,
        &[
            "        id: oughta
        uses: actions/cache@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0
        with:
          path: ${{ runner.temp }}/oughta
          key: oughta-v0.2.0-${{ runner.os }}-${{ runner.arch }}
",
            "        if: steps.oughta.outputs.cache-hit != 'true'
",
            "--tag v0.2.0 --locked --root",
        ],
    );
}
