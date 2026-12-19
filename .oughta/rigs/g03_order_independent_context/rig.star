load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE)

def probe(ctx: ProbeContext) -> Verdict:
    return run_rig_tests(ctx, ["g03_order_independent_context", "g03_created_contexts_dont_depend_on_order", "g03_targeted_run_sees_other_oughts_as_a_full_run_does", "g03_created_context_drift_doesnt_depend_on_the_caller", "g03_created_contexts_ignore_concurrent_runs", "g03_shared_fixture_same_whoever_creates_it"])

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
