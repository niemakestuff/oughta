load("shared:changed.star", "SOURCE_AND_DOCS", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_tests")

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, SOURCE_AND_DOCS + ["examples/reference"])

# PROGRAMDATA: on Windows, rustc needs it to find the MSVC linker; elsewhere it's unset.
def probe(ctx: Context, PROGRAMDATA: str = "") -> Verdict:
    verdict = run_tests(ctx, ["--test", "wording", "--", "--exact", "readme_opens_with_the_project_wording"])
    if verdict.kind != Verdict.Pass:
        return verdict
    return run_tests(ctx, ["--test", "docs", "--", "--exact", "readme_example_output_is_real"])

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
