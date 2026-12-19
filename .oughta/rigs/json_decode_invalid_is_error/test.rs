use crate::helpers::design_and_mechanisms::*;

#[test]
fn json_decode_invalid_is_error() {
    let rig = probe_rig(
        "",
        "    v = json.decode(\"<html>503 Service Unavailable</html>\")\n    return Verdict.Fail(\"decoded %s\" % v)",
    );
    let dir = locked(&[("x", "always", &rig)]);
    let p = dir.path();
    let (code, rows) = rows(p, &["run"], &[]);
    assert_eq!(code, 1);
    assert_eq!(rows["x"]["verdict"], "ERROR", "{}", rows["x"]);
    let reason = rows["x"]["reason"].as_str().unwrap();
    assert!(
        reason.contains("rig.star:2") && !reason.contains("decoded"),
        "{reason}"
    );
}
