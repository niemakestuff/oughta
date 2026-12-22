use crate::common;
use crate::helpers::rig_runtime::*;
use common::setup;

#[test]
fn reading_output_in_order() {
    let rig = "print(\"top\")\n\n\
def cue(ctx: CueContext) -> bool:\n    print(\"cue\")\n    return True\n\n\
def probe(ctx: ProbeContext) -> Verdict:\n    print(\"probe\")\n    return Verdict.Fail(\"f\")\n\n\
def case(ctx: ProbeContext, param: int) -> Verdict:\n    print(\"case %d\" % param)\n    if param > 1:\n        return Verdict.Fail(\"big\")\n    return Verdict.Pass\n\n\
def main() -> Rig:\n    print(\"main\")\n    return Rig().cue(cue).probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n";
    let dir = setup("hourly", rig);
    let p = dir.path();
    let r = row(p, "run", &[], &[]);
    assert_eq!(r["verdict"], "FAIL", "{r}");
    assert_eq!(r["output"], "top\nmain\ncue\nprobe\n");
    let r = row(p, "drill", &[], &[]);
    assert_eq!(common::drill_outcome(&r), Some("DRILL PASS"), "{r}");
    assert_eq!(r["output"], "top\nmain\ncase 1\ncase 2\n");
}
