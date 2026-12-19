load("shared:changed.star", "SOURCE_AND_DOCS", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE_AND_DOCS)

def probe(ctx: ProbeContext) -> Verdict:
    verdict = run_rig_tests(ctx, ["init_keeps_line_endings"])
    if verdict.kind != Verdict.Pass:
        return verdict
    return run_rig_tests(ctx, ["init_treats_a_current_section_with_crlf_line_endings_as_settled", "init_treats_a_workflow_with_a_byte_order_mark_as_current"])

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe, timeout_in_ms = 900000)
        .set_drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
