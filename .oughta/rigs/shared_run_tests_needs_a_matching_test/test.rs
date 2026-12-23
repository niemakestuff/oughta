use crate::common;
use crate::helpers::self_hosting::*;

#[test]
fn shared_run_tests_needs_a_matching_test() {
    let dir = shared_project(
        "load(\"shared:cargo_test.star\", \"run_tests\")\n\n\
         def probe(ctx: ProbeContext, FILTER: str, ONLY_ON: str = \"\") -> Verdict:\n    \
         return run_tests(ctx, [\"--manifest-path\", \"sample/Cargo.toml\", \"--\", \"--exact\", FILTER], only_on = ONLY_ON)\n\n\
         def main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 600000)\n",
    );
    let p = dir.path();
    common::write(
        p,
        "sample/Cargo.toml",
        "[package]\nname = \"sample\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[workspace]\n",
    );
    common::write(
        p,
        "sample/src/lib.rs",
        "#[cfg(test)]\nmod tests {\n    #[test]\n    fn passes() {}\n\n    #[test]\n    fn fails() {\n        panic!(\"no\");\n    }\n\n    #[test]\n    fn skips() {\n        eprintln!(\"nothing to check here; skipped\");\n    }\n}\n",
    );
    let (verdict, reason, _) = read_x(p, &[("FILTER", "tests::passes")]);
    assert_eq!(verdict, "PASS", "{reason}");
    let (verdict, reason, _) = read_x(p, &[("FILTER", "tests::fails")]);
    assert_eq!(verdict, "FAIL", "{reason}");
    assert!(
        reason.starts_with("cargo test exited 101 with 1 failed:\n"),
        "{reason}"
    );
    // The last lines of cargo's output follow: the failing test and its panic message.
    let tail = &reason["cargo test exited 101 with 1 failed:\n".len()..];
    assert!(
        tail.contains("tests::fails") && tail.contains("panicked") && tail.contains("\nno\n"),
        "{reason}"
    );
    let (verdict, reason, _) = read_x(p, &[("FILTER", "tests::no_such_test")]);
    assert_eq!(
        (verdict.as_str(), reason.as_str()),
        (
            "FAIL",
            "no native test matched (none exists, or all are disabled on this platform), so nothing shows this ought"
        )
    );
    // A test that returned early, saying it skipped, checked nothing.
    let (verdict, reason, _) = read_x(p, &[("FILTER", "tests::skips")]);
    assert_eq!(
        (verdict.as_str(), reason.as_str()),
        (
            "UNKNOWN",
            "a native test checked nothing on this machine:\ntests::skips: nothing to check here; skipped"
        )
    );
    // An ought about other systems only holds here with nothing to run; one about this system
    // runs its tests.
    let (here, elsewhere) = if cfg!(windows) {
        ("windows", "unix")
    } else {
        ("unix", "windows")
    };
    for (only_on, expected) in [(elsewhere, "PASS"), (here, "FAIL")] {
        let (verdict, reason, _) = read_x(
            p,
            &[("FILTER", "tests::no_such_test"), ("ONLY_ON", only_on)],
        );
        assert_eq!(verdict, expected, "only_on {only_on}: {reason}");
    }
}
