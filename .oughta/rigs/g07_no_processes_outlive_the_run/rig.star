load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE)

def probe(ctx: ProbeContext) -> Verdict:
    verdict = run_rig_tests(ctx, ["g07_no_processes_outlive_the_run"])
    if verdict.kind != Verdict.Pass:
        return verdict
    # A process that leaves its group is killed on Linux only (a child subreaper); the test exists
    # only there.
    return run_rig_tests(ctx, ["g07_escaped_descendants_killed_on_linux"], only_on = "linux")

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe, timeout_in_ms = 900000)
        .set_drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
