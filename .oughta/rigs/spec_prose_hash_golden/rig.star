load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, SOURCE)

def probe(ctx: Context) -> Verdict:
    first = run_rig_tests(ctx, ["spec_prose_hash_golden"])
    if first.kind != Verdict.Pass:
        return first
    return run_rig_tests(ctx, unit_tests = ["golden_prose_hash"], unit_module = "hash")

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
