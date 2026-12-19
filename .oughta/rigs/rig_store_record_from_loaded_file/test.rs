use crate::common;
use crate::helpers::rig_behaviors::*;
use common::{lock, unlocked, write};

#[test]
fn rig_store_record_from_loaded_file() {
    let dir = unlocked(
        "always",
        "load(\"lib/store.star\", \"Store\")\n\ndef probe(ctx: ProbeContext[Store]) -> Verdict:\n    s = ctx.read_store()\n    n = 0\n    if s != None:\n        n = s.n\n    ctx.write_store(Store(n = n + 1))\n    return Verdict.Fail(\"n=%d\" % n)\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n",
    );
    let p = dir.path();
    write(
        p,
        ".oughta/rigs/x/lib/store.star",
        "Store = record(n = int)\n",
    );
    assert_eq!(lock(p, &["x"]).0, 0);
    assert_eq!(verdict(p, &[]).1, "n=0");
    assert_eq!(verdict(p, &[]).1, "n=1");
    assert_eq!(verdict(p, &[]).1, "n=2");
}
