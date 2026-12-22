use crate::helpers::design_and_mechanisms::*;

#[test]
fn cookbook_real_probes_pass() {
    // invoking: `oughta run` reads README.md.
    let (_d, r) = recipe("invoking");
    let (code, out) = run_recipe(&r, &[]);
    assert_eq!(code, 0, "{out}");
    // The cues of manual_check and meta_ought call git, which can take over their 1s limit on
    // a loaded machine; this checks the probes.
    // manual_check: passes on a committed checkout, and fails as its page shows once the code
    // changes in a later commit.
    let (_d, r) = recipe("manual_check");
    commit_all(&r);
    let (code, out) = run_recipe(&r, &["--skip-cue", "-v"]);
    assert_eq!(code, 0, "{out}");
    let steps = r.join("src/onboarding/steps.txt");
    let text = std::fs::read_to_string(&steps).unwrap();
    std::fs::write(&steps, text + "a new step\n").unwrap();
    git(&r, &["commit", "-q", "-a", "-m", "change the flow"]);
    let (code, out) = run_recipe(&r, &["--skip-cue", "-v"]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("src/onboarding changed after Ana Silva signed off on 2026-12-01: a person needs to review it again"),
        "{out}"
    );
    // meta_ought: the target passes, and its probe fails on the mutated copy.
    let (_d, r) = recipe("meta_ought");
    commit_all(&r);
    let (code, out) = run_recipe(&r, &["--skip-cue", "-v"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("✓ PASS     debug_check_can_fail"), "{out}");
    // native_tests and rust_code: cargo builds and runs the tests.
    let (_d, r) = recipe("native_tests");
    let (code, out) = run_recipe(&r, &["-v"]);
    assert_eq!(code, 0, "{out}");
    let (_d, r) = recipe("rust_code");
    let (code, out) = run_recipe(&r, &["refund_window", "--skip-cue", "-v"]);
    assert_eq!(code, 0, "{out}");
    // cli: cargo builds the program and runs it on the samples.
    let (_d, r) = recipe("cli");
    let (code, out) = run_recipe(&r, &["-v"]);
    assert_eq!(code, 0, "{out}");
}
