use crate::common::write;
use crate::helpers::run_behaviors::*;

#[test]
fn run_json_skipped_rows() {
    let dir = project(
        &spec(&[("n", "when asked")], ""),
        &[("n", &cue_rig("    return Verdict.Pass"))],
    );
    let p = dir.path();
    locked(p, &[]);
    let fields = [
        "name", "drift", "passing", "result", "verdict", "read_at", "cue_ms",
    ];
    let (_, v) = json(p, &["run"]);
    let n = row(&v, "n");
    assert_eq!(keys(n), fields);
    assert_eq!(n["result"], "skipped");
    assert!(n["verdict"].is_null() && n["read_at"].is_null(), "{n}");
    assert!(n["cue_ms"].is_u64(), "{n}");
    assert_eq!(go(p, &["run", "--skip-cue"]).code, 0);
    let (_, v) = json(p, &["run"]);
    let n = row(&v, "n");
    assert_eq!(keys(n), fields);
    assert_eq!(n["verdict"], "PASS");
    let read_at = n["read_at"].as_str().unwrap();
    assert!(read_at.parse::<jiff::Timestamp>().is_ok(), "{read_at}");
    // Busy: the same fields, without a cue time.
    let held = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(p.join(".oughta/rigs/n/state/.guard"))
        .unwrap();
    held.lock().unwrap();
    let (_, v) = json(p, &["run"]);
    let n = row(&v, "n");
    assert_eq!(keys(n), fields);
    assert_eq!(
        (n["result"].as_str(), n["verdict"].as_str()),
        (Some("busy"), Some("PASS"))
    );
    assert_eq!(n["read_at"], read_at);
    assert!(n["cue_ms"].is_null(), "{n}");
    held.unlock().unwrap();
    // A last verdict but PASS adds its reason as detail.
    write(
        p,
        ".oughta/rigs/n/rig.star",
        &cue_rig("    return Verdict.Fail(\"bad\")"),
    );
    locked(p, &[]);
    assert_eq!(go(p, &["run", "--skip-cue"]).code, 1);
    let (_, v) = json(p, &["run"]);
    let n = row(&v, "n");
    let mut with_detail = fields.to_vec();
    with_detail.push("detail");
    assert_eq!(keys(n), with_detail);
    assert_eq!(
        (n["verdict"].as_str(), n["detail"].as_str()),
        (Some("FAIL"), Some("bad"))
    );
}
