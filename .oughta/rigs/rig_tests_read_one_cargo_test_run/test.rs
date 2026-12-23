use crate::common;
use crate::helpers::shared_fixtures::*;

/// A sample crate shaped like this repository: a binary `oughta` and a test target `rigs` with one
/// module per rig. Every run of the `rigs` target adds a line to `count.txt`, every run of the
/// binary's unit tests one to `bin_count.txt`.
const SAMPLE: &[(&str, &str)] = &[
    (
        "Cargo.toml",
        "[package]\nname = \"sample\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[[bin]]\nname = \"oughta\"\npath = \"src/main.rs\"\n\n[[test]]\nname = \"rigs\"\npath = \"tests/rigs.rs\"\n\n[workspace]\n",
    ),
    (
        "src/main.rs",
        "fn main() {}\n\n#[test]\nfn counted() {\n    use std::io::Write;\n    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(\"bin_count.txt\").unwrap();\n    writeln!(f, \"x\").unwrap();\n}\n\n#[cfg(test)]\nmod g {\n    #[test]\n    fn works() {}\n}\n\n#[cfg(test)]\nmod h {\n    #[test]\n    fn works() {}\n}\n",
    ),
    (
        "tests/rigs.rs",
        "#[test]\nfn counted() {\n    use std::io::Write;\n    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(\"count.txt\").unwrap();\n    writeln!(f, \"x\").unwrap();\n}\n\n\
mod a {\n    #[test]\n    fn passes() {}\n}\n\nmod b {\n    #[test]\n    fn passes() {}\n}\n\n\
mod d {\n    #[test]\n    fn fails() {\n        panic!(\"no\");\n    }\n}\n\n\
mod e {\n    #[test]\n    fn skips() {\n        println!(\"nothing to check here; skipped\");\n    }\n}\n\n\
mod f {\n    #[test]\n    fn passes() {}\n}\n",
    ),
];

fn rig(arguments: &str) -> String {
    format!(
        "load(\"shared:cargo_test.star\", \"run_rig_tests\")\n\n\
def probe(ctx: ProbeContext) -> Verdict:\n    return run_rig_tests(ctx, {arguments})\n\n\
def main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 600000)\n"
    )
}

#[test]
fn rig_tests_read_one_cargo_test_run() {
    let shared = common::file(".oughta/shared/cargo_test.star");
    let mut files: Vec<(&str, &str)> = SAMPLE.to_vec();
    files.push((".oughta/shared/cargo_test.star", &shared));
    let passes = rig("[\"passes\"]");
    let fails = rig("[\"fails\"]");
    let skips = rig("[\"skips\"]");
    let renamed = rig("[\"passes\", \"renamed\"]");
    let unit = rig("unit_tests = [\"works\"], unit_module = \"main\"");
    let dir = fixture_project(
        &[
            ("a", &passes),
            ("b", &passes),
            ("d", &fails),
            ("e", &skips),
            ("f", &renamed),
            ("g", &unit),
            ("h", &unit),
        ],
        &files,
    );
    let p = dir.path();
    let (code, found) = readings(p, &[]);
    assert_eq!(code, 1, "{found:?}");
    for name in ["a", "b", "g", "h"] {
        assert_eq!(found[name].0, "PASS", "{name}: {found:?}");
    }
    assert_eq!(found["d"].0, "FAIL", "{found:?}");
    assert!(
        found["d"]
            .1
            .starts_with("1 of the 1 named native tests failed:\nd::fails:\n"),
        "{found:?}"
    );
    assert_eq!(
        found["e"],
        (
            "UNKNOWN".into(),
            "a native test checked nothing on this machine:\ne::skips: nothing to check here; skipped"
                .into()
        )
    );
    assert_eq!(
        found["f"],
        (
            "FAIL".into(),
            "only 1 of the 2 named native tests ran: a named test is missing or renamed: f::renamed"
                .into()
        )
    );
    // One cargo test of each target for the whole run, however many rigs read it.
    for counter in ["count.txt", "bin_count.txt"] {
        let runs = std::fs::read_to_string(p.join(counter)).unwrap_or_default();
        assert_eq!(runs.lines().count(), 1, "{counter}: {found:?}");
    }
}
