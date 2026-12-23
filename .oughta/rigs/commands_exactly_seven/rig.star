load("shared:changed.star", "CLI", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, CLI)

def probe(ctx: ProbeContext) -> Verdict:
    return run_rig_tests(ctx, ["commands_and_flags_are_exactly_these"], unit_tests = ["commands_and_flags_declared_are_exactly_these"], unit_module = "cli")

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
