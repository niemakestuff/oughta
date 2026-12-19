load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE)

def probe(ctx: ProbeContext) -> Verdict:
    # g08_interrupt_writes_nothing has a Unix and a Windows version; SIGTERM exists only on Unix.
    verdict = run_rig_tests(ctx, ["g08_interrupt_writes_nothing", "g08_interrupt_while_waiting_for_the_project_lock"])
    if verdict.kind != Verdict.Pass:
        return verdict
    return run_rig_tests(ctx, ["g08_sigterm_writes_nothing"], only_on = "unix")

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe, timeout_in_ms = 900000)
        .set_drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
