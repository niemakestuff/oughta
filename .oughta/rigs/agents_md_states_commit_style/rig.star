load("shared:changed.star", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, ["tests/self_hosting.rs", "AGENTS.md"])

def probe(ctx: Context) -> Verdict:
    return run_rig_tests(ctx, ["agents_md_states_the_commit_style"])

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
