# Runs `oughta status` on a throwaway project holding one audit log, once per `ended_at`, and
# checks the error, or that there's none.

load("shared:changed.star", "SOURCE_AND_DOCS", "changed")
load("shared:sandbox.star", "oughta", "run", "sandbox", "write")

NAME = "20261217T084700Z-k3f9.yaml"

# A valid log started at 2026-12-17T08:47:00Z, but for its `ended_at`.
LOG = """kind: formal
scope: [billing]
initiated_by: ci
agent:
  model: claude-opus-5-5
  harness: Claude Code
started_at: 2026-12-17T08:47:00Z
ended_at: ENDED_AT
finished: true
commit: 4f2a9c1e
environment: { os: linux, architecture: x86_64, oughta_version: 1.4.0 }
oughts:
  login_rate_limited: { intent_hash: a, when_hash: b, rig_hash: c }
summary: Nothing to fix.
findings:
  - id: 1
    ought: login_rate_limited
    kind: OK
    status: new
    evidence: Checks every part of the intent.
    suggested_fix: ""
"""

# Each `ended_at`, and whether it's valid.
CASES = [
    # An hour before it started.
    ("2026-12-17T07:47:00Z", False),
    # 08:00Z, written with another offset.
    ("2026-12-17T09:00:00+01:00", False),
    # When it started.
    ("2026-12-17T08:47:00Z", True),
    # 08:50Z, later, written with another offset.
    ("2026-12-17T09:50:00+01:00", True),
]

def expected(ended_at: str) -> str:
    return "E0609: .oughta/audits/%s: `ended_at` is %s, before `started_at` 2026-12-17T08:47:00Z. Fix the times: an audit ends after it starts" % (NAME, ended_at)

# What `oughta status` did with one `ended_at`.
Status = record(ended_at = str, exit_code = int, stderr = str)

def judge(seen: list[Status]) -> Verdict:
    problems = []
    for status in seen:
        for ended_at, valid in CASES:
            if ended_at != status.ended_at:
                continue
            if valid and status.exit_code != 0:
                problems.append("ended_at %s is valid, but status exited %d: %s" % (ended_at, status.exit_code, status.stderr.strip()))
            if not valid and (status.exit_code != 2 or status.stderr.strip() != expected(ended_at)):
                problems.append("ended_at %s: status exited %d with `%s`, not 2 with `%s`" % (ended_at, status.exit_code, status.stderr.strip(), expected(ended_at)))
    if len(seen) != len(CASES):
        problems.append("read %d of the %d logs" % (len(seen), len(CASES)))
    if problems:
        return Verdict.Fail("\n".join(problems))
    return Verdict.Pass

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, SOURCE_AND_DOCS)

# CARGO_TARGET_DIR: where cargo builds, if not target/. PROGRAMDATA: on Windows, rustc needs it
# to find the MSVC linker; elsewhere it's unset.
def probe(ctx: Context, CARGO_TARGET_DIR: str = "", PROGRAMDATA: str = "") -> Verdict:
    bin = oughta(CARGO_TARGET_DIR)
    steps = run([bin, "init", "--agents-md", "no", "--ci-setup", "none"])
    for ended_at, _ in CASES:
        steps += write(".oughta/audits/" + NAME, LOG.replace("ENDED_AT", ended_at))
        steps += run([bin, "status"])
    done = sandbox(ctx, CARGO_TARGET_DIR, steps)
    if type(done) != "list":
        return done
    if done[0]["exit_code"] != 0:
        return Verdict.Fail("oughta init failed: %s" % done[0]["stderr"])
    seen = []
    for n in range(len(CASES)):
        out = done[n + 1]
        if out["exit_code"] == None:
            return Verdict.Fail("oughta status didn't end within 60 seconds")
        seen.append(Status(ended_at = CASES[n][0], exit_code = out["exit_code"], stderr = out["stderr"]))
    return judge(seen)

def drill(param: list[Status]) -> Verdict:
    return judge(param)

def statuses(code_for_invalid: int, advice: str) -> list[Status]:
    seen = []
    for ended_at, valid in CASES:
        if valid:
            seen.append(Status(ended_at = ended_at, exit_code = 0, stderr = ""))
        else:
            seen.append(Status(ended_at = ended_at, exit_code = code_for_invalid, stderr = expected(ended_at).replace("Fix the times", advice) + "\n"))
    return seen

def main() -> Rig:
    good = statuses(2, "Fix the times")
    # The offset ignored: 09:00+01:00 read as later than 08:47Z.
    offset_ignored = [good[0], Status(ended_at = CASES[1][0], exit_code = 0, stderr = ""), good[2], good[3]]
    # Ending when it started refused.
    equal_refused = [good[0], good[1], Status(ended_at = CASES[2][0], exit_code = 2, stderr = expected(CASES[2][0])), good[3]]
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill, cases = [
            (good, Verdict.Pass),
            (offset_ignored, Verdict.Fail),
            (equal_refused, Verdict.Fail),
            # No word of what to do.
            (statuses(2, "Bad times"), Verdict.Fail),
            (statuses(1, "Fix the times"), Verdict.Fail),
            (good[:3], Verdict.Fail),
        ])
    )
