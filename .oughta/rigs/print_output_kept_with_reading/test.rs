use crate::common;
use crate::helpers::rig::*;
use common::{oughta, read, setup};

#[test]
fn print_output_is_kept_and_shown_on_failure() {
    let body = "    print(\"printed-by-the-rig\")\n    if OUGHTA_V == \"pass\":\n        return Verdict.Pass\n    if OUGHTA_V == \"error\":\n        fail(\"broke\")\n    return Verdict.Fail(\"bad\")";
    let dir = setup("always", &probe_rig(", OUGHTA_V: str", body));
    let p = dir.path();
    let human = |args: &[&str], v: &str| {
        let out = oughta(p)
            .arg("run")
            .args(args)
            .env("OUGHTA_V", v)
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    assert!(!human(&[], "pass").contains("printed-by-the-rig"));
    assert!(read(p, ".oughta/rigs/x/state/last.output").contains("printed-by-the-rig"));
    assert!(human(&["-v"], "pass").contains("printed-by-the-rig"));
    assert!(human(&[], "fail").contains("printed-by-the-rig"));
    let on_error = human(&[], "error");
    assert!(
        on_error.contains("ERROR") && on_error.contains("printed-by-the-rig"),
        "{on_error}"
    );
}
