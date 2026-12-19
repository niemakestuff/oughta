use crate::common;
use crate::helpers::drift_behaviors::*;
use common::write;

#[test]
fn drift_codes_in_run_json() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        &spec_with("First thing.", "First thing, changed."),
    );
    let rows = run_rows(p, &[]);
    let one = &rows["one"];
    assert_eq!(one["result"], "not_run");
    assert_eq!(one["code"], "E0203");
    assert_eq!(
        one["message"],
        "one is STALE: its intent changed since it was locked. Rebuild the probe, then run: oughta lock one"
    );
    assert!(rows["two"].get("code").is_none(), "{rows:?}");
}
