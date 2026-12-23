load("shared:cargo_test.star", "run_rig_tests")
load("shared:changed.star", "SOURCE", "changed")

# A static check: no line of code (comments aside) is about a reading being slow or over a
# threshold, but the one message for a cue over its fixed 1-second limit; and the design note
# states the non-goal. Then the native test shows the behavior, however a check might be worded: a
# slow probe and an otherwise identical fast one get the same answers, timings aside.
NOTE = "docs/design/principles.md"
DECISION = "**No built-in performance thresholds.**"
WORDS = ["slow", "threshold"]
ALLOWED = "\"E0420: the cue for "

Sources = record(files = dict[str, str], note = str)

def judge(sources: Sources) -> Verdict:
    problems = []
    for path in sorted(sources.files.keys()):
        for line in sources.files[path].splitlines():
            if line.strip().startswith("//"):
                continue
            lower = line.lower()
            if any([word in lower for word in WORDS]) and ALLOWED not in line:
                problems.append("%s: %s" % (path, line.strip()))
    if DECISION not in sources.note:
        problems.append("%s doesn't state %s" % (NOTE, DECISION))
    if len(problems) > 0:
        return Verdict.Fail("a performance threshold in oughta:\n" + "\n".join(problems))
    return Verdict.Pass

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE)

def probe(ctx: ProbeContext) -> Verdict:
    listed = ctx.run_command(["git", "ls-files", "--cached", "--others", "--exclude-standard", "--", "src"])
    if not listed.is_ok:
        return Verdict.Unknown("could not run git: %s" % listed.error.message)
    if listed.value.exit_code != 0:
        return Verdict.Unknown("git ls-files exited %d: %s" % (listed.value.exit_code, listed.value.standard_error.strip()))
    files = {}
    for path in listed.value.standard_output.splitlines():
        if not path.endswith(".rs"):
            continue
        text = ctx.read_file(path)
        if not text.is_ok:
            # Listed by git but deleted in the working tree: nothing left to check.
            continue
        files[path] = text.value
    if len(files) == 0:
        return Verdict.Unknown("found no Rust source files")
    note = ctx.read_file(NOTE)
    if not note.is_ok:
        return Verdict.Unknown("could not read %s: %s" % (NOTE, note.error.message))
    judged = judge(Sources(files = files, note = note.value))
    if judged.kind != Verdict.Pass:
        return judged
    return run_rig_tests(ctx, ["probe_time_changes_nothing"])

def drill(param: Sources) -> Verdict:
    return judge(param)

STATED = "- " + DECISION + " `oughta` times every cue and probe but has no \"slow\" flag.\n"
E0420 = "    \"E0420: the cue for {name} took over 1s. Cues must be very fast; move slow work into the probe\"\n"

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill, cases = [
            (Sources(files = {"src/runner.rs": E0420, "src/cli.rs": "    verbose: bool,\n"}, note = STATED), Verdict.Pass),
            (Sources(files = {"src/cli.rs": "    /// Flag readings slower than this.\n    slow: Option<u64>,\n"}, note = STATED), Verdict.Fail),
            (Sources(files = {"src/hash.rs": "    // Avoids a slow second pass.\n"}, note = STATED), Verdict.Pass),
            (Sources(files = {"src/report.rs": "const PROBE_THRESHOLD_MS: u64 = 5000;\n"}, note = STATED), Verdict.Fail),
            (Sources(files = {"src/runner.rs": E0420}, note = "- **No daemon.**\n"), Verdict.Fail),
        ])
    )
