load("shared:changed.star", "fingerprint", "git_output")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

# The CI workflow, plus the release tags.
WATCHED = [".github/workflows/ci.yml"]

def cue(ctx: CueContext[str]) -> bool:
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

def probe(ctx: ProbeContext) -> Verdict:
    return run_rig_tests(ctx, ["ci_self_hosting_stage"])

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe, timeout_in_ms = 900000)
        .set_drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
