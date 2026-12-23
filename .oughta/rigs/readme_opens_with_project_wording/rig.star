load("shared:changed.star", "SOURCE_AND_DOCS", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE_AND_DOCS + ["examples/reference", ".github/readme"])

def probe(ctx: ProbeContext) -> Verdict:
    verdict = run_rig_tests(ctx, ["readme_opens_with_the_project_wording"])
    if verdict.kind != Verdict.Pass:
        return verdict
    return run_rig_tests(ctx, ["readme_example_output_is_real"])

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
