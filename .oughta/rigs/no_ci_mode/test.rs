use crate::helpers::design_and_mechanisms::*;

#[test]
fn no_ci_mode() {
    // src/ reads OUGHTA_IS_RUNNING, the variables a rig declares, the ones it passes on to
    // commands, and in debug builds only, the variable that crashes on purpose for G26: nothing
    // that could tell CI from a laptop.
    let reads = src_lines(&["env::var", "var_os(", "vars_os("]);
    let files: Vec<&str> = reads.iter().map(|(f, _)| f.as_str()).collect();
    assert_eq!(
        files,
        ["command.rs", "main.rs", "project.rs", "rig/mod.rs"],
        "{reads:?}"
    );
    assert!(reads[1].1.contains("CRASH_FOR_TESTS"), "{reads:?}");
    assert!(reads[2].1.contains("IS_RUNNING_VAR"), "{reads:?}");
    assert!(reads[3].1.contains("std::env::var(name)"), "{reads:?}");
    // Nor through a library: anstyle-query's is_ci reads CI.
    assert_eq!(src_lines(&["is_ci"]), Vec::<(String, String)>::new());
    // And CI variables change nothing.
    let rig = probe_rig("", "    return Verdict.Fail(\"same\")");
    let dir = locked(&[("x", "always", &rig)]);
    let p = dir.path();
    let plain = verdict(p, "x", &["run"], &[]);
    let (code, rows) = rows(
        p,
        &["run"],
        &[
            ("CI", "true"),
            ("GITHUB_ACTIONS", "true"),
            ("TF_BUILD", "True"),
        ],
    );
    assert_eq!(code, 1);
    assert_eq!(
        (
            rows["x"]["verdict"].as_str().unwrap(),
            rows["x"]["reason"].as_str().unwrap()
        ),
        (plain.0.as_str(), plain.1.as_str())
    );
}
