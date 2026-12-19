# The shared native-test probes (shared/cargo_test.star) are the check: this rig feeds them sample
# `cargo test` results and checks each verdict, and checks that they ask cargo to show what
# passing tests printed, where a skip note appears: `judge_tests` for a rig running its own
# command, `judge_rig_tests` for one reading the run's shared outcomes.

load("shared:cargo_test.star", "NATIVE_TEST_TARGETS", "TestRun", "cargo_arguments", "judge_rig_tests", "judge_tests", "native_test_command", "test_outcomes")

def shown(name: str, printed: str) -> str:
    """The output of `cargo test -q -- --show-output` for one passing test `name` that printed
    `printed`."""
    return "running 1 test\n.\nsuccesses:\n\n---- %s stdout ----\n%s\n\n\nsuccesses:\n    %s\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.10s\n" % (name, printed, name)

FAILED_AND_SKIPPED = "running 2 tests\nF.\nfailures:\n\n---- a stdout ----\nassertion failed\n\nsuccesses:\n\n---- b stdout ----\nno console here; skipped\n\ntest result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 19 filtered out; finished in 0.10s\n"

# A sample `cargo test` output, and the verdict and the text its reason must hold ("" for none).
Sample = record(output = str, kind = VerdictKind, reason = str)

SAMPLES = [
    Sample(output = shown("links", "symlinks unavailable here; skipped"), kind = Verdict.Unknown, reason = "links: symlinks unavailable here; skipped"),
    Sample(output = shown("hash::tests::cloud", "  cloud files unavailable here; skipped  "), kind = Verdict.Unknown, reason = "hash::tests::cloud: cloud files unavailable here; skipped"),
    Sample(output = shown("links", "made the link"), kind = Verdict.Pass, reason = ""),
    Sample(output = shown("links", "skipped nothing; skipped the cache, then checked"), kind = Verdict.Pass, reason = ""),
    Sample(output = FAILED_AND_SKIPPED, kind = Verdict.Fail, reason = "cargo test exited 101"),
]

def named_output(name: str, printed: str) -> str:
    """The output of `cargo test -- --show-output` for one passing test `name` that printed
    `printed`, as the run's shared outcomes read it."""
    return "running 1 test\ntest %s ... ok\n\nsuccesses:\n\n---- %s stdout ----\n%s\n\n\nsuccesses:\n    %s\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.10s\n" % (name, name, printed, name)

# What a test that passed printed, and the verdict and the text its reason must hold.
SHARED_SAMPLES = [
    ("symlinks unavailable here; skipped", Verdict.Unknown, "links: symlinks unavailable here; skipped"),
    ("  cloud files unavailable here; skipped  ", Verdict.Unknown, "links: cloud files unavailable here; skipped"),
    ("made the link", Verdict.Pass, ""),
    ("skipped nothing; skipped the cache, then checked", Verdict.Pass, ""),
]

def judge(samples: list[Sample]) -> Verdict:
    wrong = []
    for sample in samples:
        got = judge_tests(TestRun(exit_code = 101 if sample.kind == Verdict.Fail else 0, output = sample.output, expected = 1))
        if got.kind != sample.kind or sample.reason not in got.reason:
            wrong.append("%s for:\n%s" % (got, sample.output))
    for printed, kind, reason in SHARED_SAMPLES:
        got = judge_rig_tests({"rigs": test_outcomes(0, named_output("links", printed))}, [["rigs", "links"]])
        if got.kind != kind or reason not in got.reason:
            wrong.append("%s for: %s" % (got, printed))
    for arguments in NATIVE_TEST_TARGETS.values():
        command = native_test_command(arguments)
        at = command.index("--show-output") if "--show-output" in command else -1
        if at < 0 or "--" not in command[:at]:
            wrong.append("cargo isn't asked to show what passing tests printed: %s" % " ".join(command))
    for arguments in [["--test", "t", "--", "--exact", "a"], ["g01_"]]:
        command = cargo_arguments(arguments)
        at = command.index("--show-output") if "--show-output" in command else -1
        if at < 0 or "--" not in command[:at]:
            wrong.append("cargo isn't asked to show what passing tests printed: %s" % " ".join(command))
    if wrong:
        return Verdict.Fail("the shared probe misses skipped tests:\n" + "\n".join(wrong))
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
        .cue(cue)
        .probe(probe)
        .drill_probe(drill, cases = [
            (SAMPLES, Verdict.Pass),
            ([Sample(output = shown("links", "symlinks unavailable here; skipped"), kind = Verdict.Pass, reason = "")], Verdict.Fail),
            ([Sample(output = shown("links", "made the link"), kind = Verdict.Unknown, reason = "")], Verdict.Fail),
        ])
    )
