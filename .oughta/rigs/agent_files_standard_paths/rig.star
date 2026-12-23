load("shared:changed.star", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, ["AGENTS.md", "CLAUDE.md", ".agents", ".claude", "GEMINI.md", ".cursorrules", ".cursor", ".windsurfrules", ".clinerules", ".github", ".aider.conf.yml"])

def probe(ctx: ProbeContext) -> Verdict:
    return run_rig_tests(ctx, ["agent_files_use_standard_paths_and_symlinks"])

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
