use crate::common;
use crate::helpers::rig_runtime::*;
use common::setup;

#[test]
fn timeout_reason() {
    let body =
        "    n = 0\n    for i in range(1000000000):\n        n += i\n    return Verdict.Pass";
    let rig = format!(
        "def probe(ctx: ProbeContext) -> Verdict:\n{body}\n\ndef main() -> Rig:\n    return Rig().set_probe(probe, timeout_in_ms = 200)\n"
    );
    let dir = setup("always", &rig);
    assert_eq!(verdict(dir.path(), &[]), ("ERROR".into(), "timeout".into()));
}
