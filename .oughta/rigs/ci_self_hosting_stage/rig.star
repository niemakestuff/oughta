load("shared:changed.star", "fingerprint", "git_output")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_tests")

# The CI workflow and the test that reads it, plus the release tags.
WATCHED = [".github/workflows/ci.yml", "tests/design_and_mechanisms.rs"]

def cue(ctx: Context[str]) -> bool:
    files = fingerprint(ctx, WATCHED)
    tags = git_output(ctx, ["tag", "--list", "v*"])
    if files == None or tags == None:
        return True
    current = files + "\n--\n" + tags
    stored = ctx.read_store()
    ctx.write_store(current)
    last = ctx.previous_reading
    if stored == None or last == None or last.verdict_kind != Verdict.Pass:
        return True
    return stored != current

# PROGRAMDATA: on Windows, rustc needs it to find the MSVC linker; elsewhere it's unset.
def probe(ctx: Context, PROGRAMDATA: str = "") -> Verdict:
    return run_tests(ctx, ["--test", "design_and_mechanisms", "--", "--exact", "ci_self_hosting_stage"])

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
