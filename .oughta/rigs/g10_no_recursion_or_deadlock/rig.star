load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE)

def probe(ctx: ProbeContext) -> Verdict:
    verdict = run_rig_tests(ctx, ["g10_init_refuses_inside_a_rig_of_the_same_project", "g10_run_refuses_inside_a_rig_of_the_same_project"])
    if verdict.kind != Verdict.Pass:
        return verdict
    # macOS file systems take only Unicode names: the test exists on Linux and Windows.
    verdict = run_rig_tests(ctx, ["g10_refused_in_a_project_whose_path_isnt_unicode"], only_on = "linux")
    if verdict.kind != Verdict.Pass:
        return verdict
    return run_rig_tests(ctx, ["g10_refused_in_a_project_whose_path_isnt_unicode"], only_on = "windows")

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe, timeout_in_ms = 900000)
        .set_drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
