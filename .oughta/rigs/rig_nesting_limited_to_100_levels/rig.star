load("shared:changed.star", "SOURCE_AND_DOCS", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_tests")

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, SOURCE_AND_DOCS)

# PROGRAMDATA: on Windows, rustc needs it to find the MSVC linker; elsewhere it's unset.
def probe(ctx: Context, PROGRAMDATA: str = "") -> Verdict:
    for name in ["rig_nesting_limit_is_100_levels", "deep_rig_is_broken_not_a_crash"]:
        verdict = run_tests(ctx, ["--test", "init_cli_and_guides", "--", "--exact", name])
        if verdict.kind != Verdict.Pass:
            return verdict
    return run_tests(ctx, ["--bin", "oughta", "--", "--exact", "rig::tests::nesting_counts_brackets_and_indentation_outside_strings"])

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
