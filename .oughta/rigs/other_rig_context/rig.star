load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_tests")

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, SOURCE)

# PROGRAMDATA: on Windows, rustc needs it to find the MSVC linker; elsewhere it's unset.
def probe(ctx: Context, PROGRAMDATA: str = "") -> Verdict:
    for arguments in [
        ["--test", "drill", "--", "--exact", "meta_ought_calls_another_rig_on_a_copy"],
        ["--test", "rig", "--", "--exact", "created_context_reads_the_target_store_read_only"],
    ]:
        verdict = run_tests(ctx, arguments)
        if verdict.kind != Verdict.Pass:
            return verdict
    return Verdict.Pass

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
