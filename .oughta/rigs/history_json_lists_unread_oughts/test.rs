use crate::helpers::hashing_and_lock_reports::*;

#[test]
fn history_json_lists_unread_oughts() {
    let dir = locked(&[("one", "First."), ("two", "Second.")]);
    let p = dir.path();
    let (code, _, _) = run(p, &["run", "one"]);
    assert_eq!(code, 0);
    let (code, out, err) = run(p, &["history", "--format", "json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    let h = v["history"].as_array().unwrap();
    assert_eq!(h.len(), 2, "{v}");
    assert_eq!(h[0]["name"], "one");
    assert_eq!(h[0]["readings"].as_array().unwrap().len(), 1);
    assert_eq!(h[1], serde_json::json!({ "name": "two", "readings": [] }));
    let (code, out, err) = run(p, &["history", "--stats", "--format", "json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    let s = v["stats"].as_array().unwrap();
    assert_eq!(s.len(), 2, "{v}");
    assert_eq!(s[0]["stats"].as_array().unwrap().len(), 1);
    assert_eq!(s[1], serde_json::json!({ "name": "two", "stats": [] }));
}
