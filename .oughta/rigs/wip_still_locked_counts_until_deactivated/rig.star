load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE)

def probe(ctx: ProbeContext) -> Verdict:
    first = run_rig_tests(ctx, ["wip_still_locked_counts_until_deactivated"])
    if first.kind != Verdict.Pass:
        return first
    return run_rig_tests(ctx, ["wip_with_a_lock_entry_until_lock_deactivates_it"])

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe, timeout_in_ms = 900000)
        .set_drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
