load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, SOURCE)

def probe(ctx: Context) -> Verdict:
    return run_rig_tests(ctx, ["g04_store_advances_only_when_it_should", "g04_store_kept_on_pass_dropped_on_error_and_in_drills"])

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
