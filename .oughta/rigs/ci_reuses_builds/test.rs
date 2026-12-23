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
    // The oughts are read with the binary building the tests made: nothing else is built or
    // installed.
    assert!(
        !test.contains("cargo install") && !test.contains("cargo build"),
        "{test}"
    );
    assert!(test.contains("cp target/debug/oughta"), "{test}");
    // The rigs' cargo commands get only a minimal environment, so incremental builds are turned
    // off in cargo's own config too, before the first cargo step: they then reuse its build.
    let incremental = test
        .find("run: printf '[build]\\nincremental = false\\n' >> \"${CARGO_HOME:-$HOME/.cargo}/config.toml\"")
        .expect("ci.yml's test job turns incremental builds off in cargo's config");
    assert!(incremental < first_cargo_step(&test), "{test}");
}
