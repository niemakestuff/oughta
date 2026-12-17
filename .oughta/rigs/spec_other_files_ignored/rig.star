load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_tests")

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, SOURCE)

# PROGRAMDATA: on Windows, rustc needs it to find the MSVC linker; elsewhere it's unset.
def probe(ctx: Context, PROGRAMDATA: str = "") -> Verdict:
    first = run_tests(ctx, ["--test", "spec_behaviors", "--", "--exact", "spec_other_files_ignored"])
    if first.kind != Verdict.Pass:
        return first
    return run_tests(ctx, ["--test", "spec", "--", "--exact", "readmes_and_empty_directories_are_ignored"])

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
