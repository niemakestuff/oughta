load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, SOURCE)

def probe(ctx: Context) -> Verdict:
    return run_rig_tests(ctx, ["g22_abstract_never_looks_better", "g22_worst_descendant_wins_and_pass_needs_all"])

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
