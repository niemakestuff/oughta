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
    // The cached copy is the one installed: the cache key names the tag the install step installs,
    // whichever release that is.
    let tag = test
        .lines()
        .find_map(|l| {
            l.trim()
                .strip_prefix(
                    "run: cargo install --git https://github.com/niemakestuff/oughta --tag ",
                )?
                .split_once(" --locked --root ")
                .map(|(tag, _)| tag.to_string())
        })
        .expect("ci.yml's test job installs oughta from a tag");
    let version: Vec<&str> = tag.strip_prefix('v').unwrap_or("").split('.').collect();
    assert!(
        version.len() == 3
            && version
                .iter()
                .all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())),
        "the installed tag {tag} is vMAJOR.MINOR.PATCH"
    );
    assert_has(
        "ci.yml's test job",
        &test,
        &[
            &format!(
                "        id: oughta
        uses: actions/cache@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0
        with:
          path: ${{{{ runner.temp }}}}/oughta
          key: oughta-{tag}-${{{{ runner.os }}}}-${{{{ runner.arch }}}}
"
            ),
            "        if: steps.oughta.outputs.cache-hit != 'true'
",
        ],
    );
}
