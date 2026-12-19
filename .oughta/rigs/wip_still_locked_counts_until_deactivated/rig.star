load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, SOURCE)

def probe(ctx: Context) -> Verdict:
    first = run_rig_tests(ctx, ["wip_still_locked_counts_until_deactivated"])
    if first.kind != Verdict.Pass:
        return first
    return run_rig_tests(ctx, ["wip_with_a_lock_entry_until_lock_deactivates_it"])

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
