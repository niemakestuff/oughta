load("shared:changed.star", "SOURCE_AND_DOCS", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")
# The test uses the lockfiles that rig's test.rs writes.
load("rig:init_workflow_installs_the_project_version", version_probe = "probe")

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE_AND_DOCS)

def probe(ctx: ProbeContext) -> Verdict:
    return run_rig_tests(ctx, ["ci_version_warning_says_the_fix"])

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
