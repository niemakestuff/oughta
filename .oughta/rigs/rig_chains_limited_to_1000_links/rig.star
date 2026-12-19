load("shared:changed.star", "SOURCE_AND_DOCS", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE_AND_DOCS)

def probe(ctx: ProbeContext) -> Verdict:
    verdict = run_rig_tests(ctx, ["long_chain_rig_is_broken_not_a_crash"])
    if verdict.kind != Verdict.Pass:
        return verdict
    return run_rig_tests(ctx, unit_tests = ["chains_count_links_outside_strings"], unit_module = "rig")

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe, timeout_in_ms = 900000)
        .set_drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
