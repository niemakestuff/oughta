use crate::common;
use crate::helpers::snapshots::*;
use common::{lock, write};

#[test]
fn snapshots_of_a_session() {
    let dir = sample();
    let p = dir.path();
    insta::assert_snapshot!("status_missing", stdout(p, &["status", "-v"]));
    insta::assert_snapshot!(
        "status_json_missing",
        stdout(p, &["status", "--format", "json"])
    );
    insta::assert_snapshot!("lock_added", stdout(p, &["lock"]));
    insta::assert_snapshot!("run_human", stdout(p, &["run"]));
    insta::assert_snapshot!("run_json", stdout(p, &["run", "--format", "json"]));
    insta::assert_snapshot!("status_after_run", stdout(p, &["status"]));
    write(
        p,
        "oughts/shop/billing.yaml",
        &std::fs::read_to_string(p.join("oughts/shop/billing.yaml"))
            .unwrap()
            .replace("30 days", "45 days"),
    );
    insta::assert_snapshot!("run_stale", stdout(p, &["run"]));
    insta::assert_snapshot!("lock_changed", stdout(p, &["lock"]));
    let _ = lock(p, &[]);
}

#[test]
fn snapshots_of_errors() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/a.yaml",
        "intent: x\nb:\n  intent: y\n  chekced: always\n",
    );
    insta::assert_snapshot!("error_not_a_field", stdout(p, &["status"]));
    write(
        p,
        "oughts/a.yaml",
        "intent: x\nb:\n  intent: y\n  checked: always\n",
    );
    insta::assert_snapshot!("error_unknown_target", stdout(p, &["run", "nope"]));
    insta::assert_snapshot!(
        "error_unknown_target_json",
        stdout(p, &["status", "nope", "--format", "json"])
    );
}
