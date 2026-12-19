use crate::helpers::rig_checks::*;

#[test]
fn store_types_conflict_wording() {
    assert_broken(
        "hourly",
        "def due(ctx: CueContext[str]) -> bool:\n    return True\n\ndef probe(ctx: ProbeContext[int]) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_cue(due).set_probe(probe)\n",
        "functions of this rig declare different store types: Context[int] and Context[str]; use one",
    );
    // The drill probe comes last: after a cue, and after a probe.
    assert_broken(
        "hourly",
        "def due(ctx: CueContext[str]) -> bool:\n    return True\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: ProbeContext[int], param: int) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_cue(due).set_probe(probe).set_drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n",
        "functions of this rig declare different store types: Context[str] and Context[int]; use one",
    );
    assert_broken(
        "always",
        "def probe(ctx: ProbeContext[int]) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: ProbeContext[bool], param: int) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe).set_drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n",
        "functions of this rig declare different store types: Context[int] and Context[bool]; use one",
    );
}
