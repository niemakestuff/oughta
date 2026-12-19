load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE)

def probe(ctx: ProbeContext) -> Verdict:
    verdict = run_rig_tests(ctx, unit_tests = ["time_limits_match_the_contract", "probe_without_timeout_gets_the_default"], unit_module = "rig")
    if verdict.kind != Verdict.Pass:
        return verdict
    return run_rig_tests(ctx, ["fixed_time_limits_apply"])

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe, timeout_in_ms = 900000)
        .set_drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
