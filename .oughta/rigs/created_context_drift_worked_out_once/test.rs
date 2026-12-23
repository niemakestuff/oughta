use crate::common;
use crate::helpers::run::*;
use common::{lock, sleep_cmd, write};

#[test]
fn created_context_drift_worked_out_once() {
    // Working out slow's drift takes about 5 seconds: loading its rig runs until the load limit.
    // `first` names slow at once; `later` names it 8 seconds in, when that's long done, so it
    // waits no longer for it.
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nslow:\n  intent: Slow.\n  checked: always\nfirst:\n  intent: First.\n  checked: always\nlater:\n  intent: Later.\n  checked: always\n",
    );
    let look = "    ctx.create_context_for_rig(\"slow\")\n    return Verdict.Pass";
    write(p, ".oughta/rigs/slow/rig.star", common::PASSING_RIG);
    write(
        p,
        ".oughta/rigs/first/rig.star",
        &probe_rig("", look, 30000),
    );
    write(
        p,
        ".oughta/rigs/later/rig.star",
        &probe_rig(
            "",
            &format!("    ctx.run_command({})\n{look}", sleep_cmd(8)),
            30000,
        ),
    );
    assert_eq!(lock(p, &[]).0, 0);
    write(
        p,
        ".oughta/rigs/slow/rig.star",
        "def main() -> Rig:\n    n = 0\n    for _ in range(100000):\n        for _ in range(100000):\n            n += 1\n    return Rig()\n",
    );
    let (_, rows) = run(p, &["first", "later"]);
    for name in ["first", "later"] {
        let reason = rows[name]["reason"].as_str().unwrap_or("");
        assert!(reason.contains("`slow` has drift BROKEN"), "{rows:?}");
    }
    let first = rows["first"]["probe_ms"].as_u64().unwrap();
    let later = rows["later"]["probe_ms"].as_u64().unwrap();
    assert!(first >= 4000, "first waited for slow's drift: {rows:?}");
    // 8 seconds of sleep and room for a busy machine, but not another 5 seconds of loading.
    assert!(
        later < 11000,
        "later didn't work slow's drift out again: {rows:?}"
    );
}
