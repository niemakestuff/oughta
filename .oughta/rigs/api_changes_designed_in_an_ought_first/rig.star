load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE + ["oughts", ".oughta/audits"])

def probe(ctx: ProbeContext) -> Verdict:
    return run_rig_tests(ctx, ["data_shapes_named_in_oughts"], unit_tests = ["api_changes_designed_in_an_ought_first"], unit_module = "rig")

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe, timeout_in_ms = 900000)
        .set_drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
