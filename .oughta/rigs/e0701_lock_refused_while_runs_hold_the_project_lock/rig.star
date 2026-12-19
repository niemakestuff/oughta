load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE)

def probe(ctx: ProbeContext) -> Verdict:
    first = run_rig_tests(ctx, ["e0701_lock_refused_while_runs_hold_the_project_lock"])
    if first.kind != Verdict.Pass:
        return first
    return run_rig_tests(ctx, ["lock_refuses_while_runs_are_in_progress"])

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe, timeout_in_ms = 900000)
        .set_drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
