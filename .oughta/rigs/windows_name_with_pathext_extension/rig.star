load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE)

# The ought claims this only on Windows: on other systems run_rig_tests passes without running a
# test, since the claim doesn't apply there.
def probe(ctx: ProbeContext) -> Verdict:
    return run_rig_tests(ctx, unit_tests = ["windows_name_with_pathext_extension"], unit_module = "command", only_on = "windows")

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe, timeout_in_ms = 900000)
        .set_drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
