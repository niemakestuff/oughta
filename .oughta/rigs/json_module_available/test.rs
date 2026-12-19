use crate::common;
use crate::helpers::rig::*;
use common::setup;

#[test]
fn json_module_is_available() {
    let body = "    d = json.decode(\"{\\\"a\\\": [1, 2]}\")\n    return Verdict.Fail(json.encode(d[\"a\"]))";
    let dir = setup("always", &probe_rig("", body));
    assert_eq!(verdict(dir.path(), &[]), ("FAIL".into(), "[1,2]".into()));
}
