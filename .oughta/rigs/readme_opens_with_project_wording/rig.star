load("shared:changed.star", "SOURCE_AND_DOCS", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE_AND_DOCS + ["examples/reference"])

def probe(ctx: ProbeContext) -> Verdict:
    verdict = run_rig_tests(ctx, ["readme_opens_with_the_project_wording"])
    if verdict.kind != Verdict.Pass:
        return verdict
    return run_rig_tests(ctx, ["readme_example_output_is_real"])

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe, timeout_in_ms = 900000)
        .set_drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
