use crate::common;
use crate::helpers::hashing_and_lock_reports::*;
use common::{read, status_json, write};

#[test]
fn last_json_bad_verdict_or_time() {
    let dir = locked(&[("one", "First.")]);
    let p = dir.path();
    let (code, _, _) = run(p, &["run"]);
    assert_eq!(code, 0);
    let path = ".oughta/rigs/one/state/last.json";
    let good = read(p, path);
    assert_eq!(status_json(p)["one"]["verdict"], "PASS");
    let v: serde_json::Value = serde_json::from_str(&good).unwrap();
    let read_at = v["read_at"].as_str().unwrap();
    for bad in [
        good.replace("\"PASS\"", "\"pass\""),
        good.replace("\"PASS\"", "\"SKIPPED\""),
        good.replace(
            &format!("\"read_at\": \"{read_at}\""),
            "\"read_at\": \"today\"",
        ),
    ] {
        assert_ne!(bad, good);
        write(p, path, &bad);
        assert!(status_json(p)["one"]["verdict"].is_null(), "{bad}");
        let line = status_line(p, "one");
        assert!(
            line.starts_with("· OK ") && line.ends_with(" one  not read yet"),
            "{line}"
        );
    }
}
