load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_tests")

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, SOURCE)

# PROGRAMDATA: on Windows, rustc needs it to find the MSVC linker; elsewhere it's unset.
def probe(ctx: Context, PROGRAMDATA: str = "") -> Verdict:
    first = run_tests(ctx, ["--test", "drift_states", "--", "--exact", "orphans_removed_by_full_lock"])
    if first.kind != Verdict.Pass:
        return first
    return run_tests(ctx, ["--test", "drift", "--", "--exact", "orphans_are_removed_by_lock_with_no_targets"])

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
