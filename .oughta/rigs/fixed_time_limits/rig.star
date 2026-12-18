load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_tests")

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, SOURCE)

# PROGRAMDATA: on Windows, rustc needs it to find the MSVC linker; elsewhere it's unset.
def probe(ctx: Context, PROGRAMDATA: str = "") -> Verdict:
    verdict = run_tests(ctx, ["--bin", "oughta", "--", "--exact", "rig::tests::time_limits_match_the_contract"])
    if verdict.kind != Verdict.Pass:
        return verdict
    return run_tests(ctx, ["--test", "rig_behaviors", "--", "--exact", "fixed_time_limits_apply"])

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
