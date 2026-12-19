load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE)

def probe(ctx: ProbeContext) -> Verdict:
    verdict = run_rig_tests(ctx, ["meta_ought_calls_another_rig_on_a_copy"])
    if verdict.kind != Verdict.Pass:
        return verdict
    return run_rig_tests(ctx, ["created_context_reads_the_target_store_read_only"])

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe, timeout_in_ms = 900000)
        .set_drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
