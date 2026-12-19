load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE)

def probe(ctx: ProbeContext) -> Verdict:
    return run_rig_tests(ctx, ["init_defaults_on_a_new_project_add_agents_md_and_no_ci", "init_rerun_without_flags_changes_nothing", "init_agents_md_no_on_a_new_project_creates_no_agents_md", "init_agents_md_no_keeps_an_existing_section"])

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe, timeout_in_ms = 900000)
        .set_drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
