load("shared:changed.star", "RELEASE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")
# The test installs the launcher with the helpers in that rig's test.rs.
load("rig:npm_launcher_explains_failures", launcher_probe = "probe")

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, RELEASE)

def probe(ctx: ProbeContext) -> Verdict:
    return run_rig_tests(ctx, ["npm_launcher_passes_on_signals"])

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
