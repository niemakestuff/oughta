load("shared:changed.star", "SOURCE_AND_DOCS", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_tests")

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, SOURCE_AND_DOCS)

# PROGRAMDATA: on Windows, rustc needs it to find the MSVC linker; elsewhere it's unset.
def probe(ctx: Context, PROGRAMDATA: str = "") -> Verdict:
    verdict = run_tests(ctx, ["--test", "docs_behaviors", "--", "--exact", "help_unknown_topic_is_e0105"])
    if verdict.kind != Verdict.Pass:
        return verdict
    return run_tests(ctx, ["--test", "help", "--", "--exact", "help_lists_topics_and_prints_them"])

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
