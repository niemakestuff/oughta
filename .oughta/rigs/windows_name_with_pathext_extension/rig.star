load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_tests")

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, SOURCE)

# PROGRAMDATA: on Windows, rustc needs it to find the MSVC linker; elsewhere it's unset.
# The ought claims this only on Windows: on other systems run_tests passes without running a
# test, since the claim doesn't apply there.
def probe(ctx: Context, PROGRAMDATA: str = "") -> Verdict:
    return run_tests(ctx, ["--bin", "oughta", "--", "--exact", "command::tests::windows_name_with_pathext_extension"], only_on = "windows")

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
