load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE)

# Where the test can't create a symlink (Windows without Developer Mode or administrator rights), it
# says it skipped, and run_rig_tests reads Unknown.
def probe(ctx: ProbeContext) -> Verdict:
    return run_rig_tests(ctx, ["init_writes_through_a_symlinked_agents_md"])

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe, timeout_in_ms = 900000)
        .set_drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
