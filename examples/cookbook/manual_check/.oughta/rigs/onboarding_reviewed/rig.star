# onboarding_reviewed: a check only a person can do. The person walks through the flow, then
# commits reviews/onboarding.md with "Reviewed-by:" and "Date:" lines. The probe passes while
# that commit comes after (or is) the last commit that changed src/onboarding/, and
# src/onboarding/ has no uncommitted changes.

CODE = "src/onboarding"
SIGNOFF = "reviews/onboarding.md"
FIELDS = ["Reviewed-by", "Date"]

Evidence = record(
    signoff = str,                  # the sign-off file's text
    signoff_committed = bool,       # some commit touched the sign-off file
    signed_after_change = bool,     # that commit is, or comes after, the last commit touching the code
    uncommitted = list[str],        # `git status --porcelain` lines for the code
)

def field(text: str, name: str) -> str:
    for line in text.splitlines():
        if line.startswith(name + ":"):
            return line[len(name) + 1:].strip()
    return ""

# The decision logic, shared by the probe and the drill probe.
def judge(evidence: Evidence) -> Verdict:
    missing = [name for name in FIELDS if field(evidence.signoff, name) == ""]
    if missing:
        return Verdict.Fail("%s has no %s line" % (SIGNOFF, " or ".join(missing)))
    if not evidence.signoff_committed:
        return Verdict.Fail(SIGNOFF + " isn't committed yet")
    if evidence.uncommitted:
        return Verdict.Fail("%s has uncommitted changes since the sign-off: %s" % (CODE, ", ".join(evidence.uncommitted)))
    if not evidence.signed_after_change:
        return Verdict.Fail("%s changed after %s signed off on %s: a person needs to review it again" % (
            CODE, field(evidence.signoff, "Reviewed-by"), field(evidence.signoff, "Date")))
    return Verdict.Pass

# Runs git; its trimmed standard output, or None on any failure.
def git(ctx: Context[str], arguments: list[str]) -> str | None:
    result = ctx.run_command(["git"] + arguments)
    if not result.is_ok or result.value.exit_code != 0:
        return None
    return result.value.standard_output.strip()

# The cue: the store holds a snapshot of the code and the sign-off: last commit, uncommitted diff,
# untracked files and their contents. Before the first commit, `git log` and `git diff HEAD` fail,
# so it fires on every run.
def changed(ctx: CueContext[str]) -> bool:
    commit = git(ctx, ["log", "-1", "--format=%H", "--", CODE, SIGNOFF])
    diff = git(ctx, ["diff", "HEAD", "--", CODE, SIGNOFF])
    new = git(ctx, ["ls-files", "-z", "--others", "--exclude-standard", "--", CODE, SIGNOFF])
    if commit == None or diff == None or new == None:
        return True                                  # can't tell: look
    untracked = [path for path in new.split("\0") if path != ""]
    contents = git(ctx, ["hash-object", "--"] + untracked) if untracked else ""
    if contents == None:
        return True
    now = "%s %d %s %s" % (commit, hash(diff), new, contents)
    before = ctx.read_store()
    ctx.write_store(now)
    last = ctx.previous_reading
    if before == None or last == None or last.verdict_kind != Verdict.Pass:
        return True
    return now != before

def probe(ctx: ProbeContext[str]) -> Verdict:
    text = ctx.read_file(SIGNOFF)
    if not text.is_ok:
        if text.error.kind == "NotFound":
            return Verdict.Fail("no sign-off: %s is missing" % SIGNOFF)
        return Verdict.Unknown(text.error.message)
    code_commit = git(ctx, ["log", "-1", "--format=%H", "--", CODE])
    signoff_commit = git(ctx, ["log", "-1", "--format=%H", "--", SIGNOFF])
    status = git(ctx, ["status", "--porcelain", "--", CODE])
    if code_commit == None or signoff_commit == None or status == None:
        return Verdict.Unknown("needs a git checkout with history")
    after = True
    if code_commit != "" and signoff_commit != "":
        ancestor = ctx.run_command(["git", "merge-base", "--is-ancestor", code_commit, signoff_commit])
        if not ancestor.is_ok or ancestor.value.exit_code not in [0, 1]:
            return Verdict.Unknown("git merge-base failed")
        after = ancestor.value.exit_code == 0
    return judge(Evidence(
        signoff = text.value,
        signoff_committed = signoff_commit != "",
        signed_after_change = after,
        uncommitted = status.splitlines(),
    ))

def drill_case(param: Evidence) -> Verdict:
    return judge(param)

SIGNED = "# Onboarding review\n\nAll steps work.\n\nReviewed-by: Ana Silva\nDate: 2026-12-01\n"

def main() -> Rig:
    return (
        Rig()
        .cue(changed)
        .probe(probe, timeout_in_ms = 10000)
        .drill_probe(drill_case, cases = [
            (Evidence(signoff = SIGNED, signoff_committed = True, signed_after_change = True, uncommitted = []), Verdict.Pass),
            (Evidence(signoff = SIGNED, signoff_committed = True, signed_after_change = False, uncommitted = []), Verdict.Fail),
            (Evidence(signoff = SIGNED, signoff_committed = True, signed_after_change = True, uncommitted = [" M src/onboarding/steps.txt"]), Verdict.Fail),
            (Evidence(signoff = SIGNED, signoff_committed = False, signed_after_change = True, uncommitted = []), Verdict.Fail),
            (Evidence(signoff = "# Onboarding review\n\nLooks fine.\n", signoff_committed = True, signed_after_change = True, uncommitted = []), Verdict.Fail),
        ])
    )
