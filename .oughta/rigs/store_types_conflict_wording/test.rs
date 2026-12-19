use crate::helpers::rig_checks::*;

#[test]
fn store_types_conflict_wording() {
    assert_broken(
        "hourly",
        "def due(ctx: Context[str]) -> bool:\n    return True\n\ndef probe(ctx: Context[int]) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(due).probe(probe)\n",
        "functions of this rig declare different store types: Context[int] and Context[str]; use one",
    );
    // The drill probe comes last: after a cue, and after a probe.
    assert_broken(
        "hourly",
        "def due(ctx: Context[str]) -> bool:\n    return True\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: Context[int], param: int) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(due).probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n",
        "functions of this rig declare different store types: Context[str] and Context[int]; use one",
    );
    assert_broken(
        "always",
        "def probe(ctx: Context[int]) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: Context[bool], param: int) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n",
        "functions of this rig declare different store types: Context[int] and Context[bool]; use one",
    );
}
