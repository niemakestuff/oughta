# Cookbook: a manual check

A check only a person can do is an ought whose evidence a person writes. The person walks through the onboarding flow and commits a sign-off file; the probe passes while that commit comes after the last change to `src/onboarding/`, and fails as soon as the code changes again.

Runnable project: `examples/cookbook/manual_check/`. The real probe needs a git checkout.

```text
cd examples/cookbook/manual_check
oughta drill
oughta run -v
```

## The steps

1. **Write the ought** ("The spec", below). Its intent says who writes the evidence: "The sign-off, reviews/onboarding.md, is written by a person; agents never write or change it."
2. **Tell agents in the project's `AGENTS.md`.** Add this line outside the block between `<!-- oughta:start -->` and `<!-- oughta:end -->`: that block is `oughta`'s own, and `oughta init` replaces it. Put the line after `<!-- oughta:end -->`, or before `<!-- oughta:start -->`:

   ```text
   - Never write or change reviews/onboarding.md: a person writes it after walking through the onboarding flow (`oughts/onboarding.yaml`, onboarding_reviewed).
   ```

3. **Build the rig** ("The rig", below), drill it and lock it.
4. **A person writes the sign-off** ("The sign-off", below) and commits it. Until then the ought fails: that failure is the reminder, not something to fix by writing the file.

## The spec

```yaml
# oughts/onboarding.yaml
intent: New users can get started without help.

onboarding_reviewed:
  intent: >
    A person has walked through the onboarding flow and confirmed it works,
    after the most recent change to src/onboarding/. The sign-off,
    reviews/onboarding.md, is written by a person; agents never write or
    change it.
  checked: whenever src/onboarding/ or the sign-off changes
```

## The sign-off

`reviews/onboarding.md`:

```text
# Onboarding review

Walked through sign-up, email confirmation and creating a first project on staging. All steps work.

Reviewed-by: Ana Silva
Date: 2026-12-01
```

## The rig

```python
# .oughta/rigs/onboarding_reviewed/rig.star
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
    result = ctx.run_command(["git", "--no-optional-locks"] + arguments)
    if not result.is_ok or result.value.exit_code != 0:
        return None
    return result.value.standard_output.strip()

# The cue: the store holds the last commit that touched the code or the sign-off, and a
# fingerprint of their files, committed or not. Before the first commit `git log` fails, and
# without a sign-off `hash_files` does, so it fires on every run.
def changed(ctx: CueContext[str]) -> bool:
    commit = git(ctx, ["log", "-1", "--format=%H", "--", CODE, SIGNOFF])
    files = ctx.hash_files([CODE, SIGNOFF])
    if commit == None or not files.is_ok:
        return True                                  # can't tell: look
    now = commit + " " + files.value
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
```

## The cycle

1. `src/onboarding/` changes and is committed. The next run fails: `src/onboarding changed after Ana Silva signed off on 2026-12-01: a person needs to review it again`.
2. A person walks through the flow, updates `Reviewed-by:` and `Date:`, and commits `reviews/onboarding.md`.
3. The next run passes.

## Notes

- Order is decided by commits (`git merge-base --is-ancestor`), not by the date in the file: the date is for people. A sign-off committed together with the code change counts as after it.
- Uncommitted changes to `src/onboarding/` fail the ought: they haven't been reviewed.
- The same pattern works outside software, where a person's dated entry is the evidence: for "the room is cleaned every week", the probe fails when the newest entry in the cleaning log is more than 7 days old.
