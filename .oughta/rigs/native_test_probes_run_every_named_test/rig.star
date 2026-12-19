# The shared native-test probe (shared/cargo_test.star) is the check: this rig feeds it sample
# `cargo test` results and the arguments a rig passes, and checks each verdict.

load("shared:cargo_test.star", "TestRun", "expected_tests", "judge_tests")

ONE_PASSED = "running 1 test\n.\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.10s\n"
TWO_PASSED = "running 2 tests\n..\ntest result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 19 filtered out; finished in 0.10s\n"
NONE_RAN = "running 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 21 filtered out; finished in 0.00s\n"

# The arguments a rig passes, the output of cargo test, and whether the probe should pass.
Sample = record(arguments = list[str], output = str, passes = bool)

SAMPLES = [
    Sample(arguments = ["--test", "t", "--", "--exact", "a", "b"], output = TWO_PASSED, passes = True),
    Sample(arguments = ["--test", "t", "--", "--exact", "a", "b"], output = ONE_PASSED, passes = False),
    Sample(arguments = ["--test", "t", "--", "--exact", "a"], output = ONE_PASSED, passes = True),
    Sample(arguments = ["--test", "t", "a", "--", "--exact"], output = ONE_PASSED, passes = True),
    Sample(arguments = ["--test", "t", "a", "--", "--exact"], output = NONE_RAN, passes = False),
    Sample(arguments = ["--manifest-path", "sample/Cargo.toml", "--", "--exact", "a"], output = ONE_PASSED, passes = True),
    Sample(arguments = ["-p", "x", "--target", "t", "--", "--exact", "a", "b"], output = ONE_PASSED, passes = False),
    Sample(arguments = ["g01_"], output = TWO_PASSED, passes = True),
    Sample(arguments = ["g01_"], output = NONE_RAN, passes = False),
]

def judge(samples: list[Sample]) -> Verdict:
    wrong = []
    for sample in samples:
        got = judge_tests(TestRun(exit_code = 0, output = sample.output, expected = expected_tests(sample.arguments)))
        if (got.kind == Verdict.Pass) != sample.passes:
            wrong.append("%s: %s" % (" ".join(sample.arguments), got.kind))
    if wrong:
        return Verdict.Fail("the shared probe judges wrongly:\n" + "\n".join(wrong))
    return Verdict.Pass

def cue(ctx: CueContext) -> bool:
    last = ctx.previous_reading
    return last == None or last.verdict_kind != Verdict.Pass

def probe(ctx: ProbeContext) -> Verdict:
    return judge(SAMPLES)

def drill(ctx: ProbeContext, param: list[Sample]) -> Verdict:
    return judge(param)

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe)
        .set_drill_probe(drill, cases = [
            (SAMPLES, Verdict.Pass),
            ([Sample(arguments = ["--test", "t", "--", "--exact", "a", "b"], output = ONE_PASSED, passes = True)], Verdict.Fail),
        ])
    )
