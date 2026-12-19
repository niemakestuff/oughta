load("shared:changed.star", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: CueContext[str]) -> bool:
    # The whole repository: the intent rules out stray docs anywhere, not only in the source.
    return changed(ctx, ["."])

def probe(ctx: ProbeContext) -> Verdict:
    return run_rig_tests(ctx, ["docs_have_one_source_printed_verbatim"])

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe, timeout_in_ms = 900000)
        .set_drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
