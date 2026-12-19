load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, SOURCE + ["examples"])

def probe(ctx: Context) -> Verdict:
    return run_rig_tests(ctx, ["pinning_recipe_passes_and_fails_with_docker"], only_on = "linux")

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
