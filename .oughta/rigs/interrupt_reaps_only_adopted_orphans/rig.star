load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE)

# The unit test checks which children count as adopted orphans; the Linux-only test interrupts a
# run whose rig waits for a command while an orphan it left behind was adopted.
def probe(ctx: ProbeContext) -> Verdict:
    verdict = run_rig_tests(ctx, unit_tests = ["interrupt_reaps_only_adopted_orphans"], unit_module = "command")
    if verdict.kind != Verdict.Pass:
        return verdict
    return run_rig_tests(ctx, ["interrupt_reaps_only_adopted_orphans_on_linux"], only_on = "linux")

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
