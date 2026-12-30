# Auditing rigs

Drift catches changes; it can't tell whether a rig was ever right. A probe can be locked, unchanged and passing while checking something weaker than its intent. An audit reviews rigs against their oughts and logs what it found.

## Who and when

- Audit only rigs you didn't build, so the work isn't grading itself.
- Scope: any targets (one ought, an abstract ought such as `billing`, or everything). Skip WIP oughts.
- A **formal** audit is one requested as a review (before a release, on a schedule). A **quick** audit is a spot check during other work. Log both.
- `oughta` never starts an audit. To require regular audits, write a meta-ought for it ("an audit is logged at least every 30 days").

## Tools

There is no audit command. Use:

```text
oughta status TARGET -v --format json
oughta history TARGET -n 50
oughta drill TARGET -v
oughta help contract
```

Then read each rig (`.oughta/rigs/NAME/rig.star`) next to its intent and `checked`, and read earlier audit logs in `.oughta/audits/`.

## What to check, for each ought

- **The probe matches the intent.** It checks every part of the statement, with the same numbers and limits, and is neither weaker nor stricter. For "the 6th attempt gets HTTP 429, even with the correct password", a probe that only tries wrong passwords is weaker.
- **The check works at a level that can prove the intent.** A probe that searches text where structure matters (a grep for an import where the rule is about calls, scraped output where the command gives JSON), or reads the code where the intent is about what the program does, can pass while the intent is broken: `WEAKER THAN INTENT`.
- **The probe can fail.** Shown by its drill cases for decisions made in Starlark. When code the probe runs decides the verdict (a script, tests in the rig folder, a checker), drill cases that only feed it exit codes show nothing about that code; then, as for a rig without a drill probe, a red run against a stub or a meta-ought that loads the rig and runs it against a deliberately broken copy of the subject shows it.
- **The drill probe matches the probe.** It exercises the same decision logic as the real probe, so `DRILL PASS` says something about the real check. It uses only `param`: no commands, no time.
- **`UNKNOWN` is used honestly.** It means the probe really couldn't tell, not a way to avoid failing.
- **The cue matches `checked`.** It fires in every case `checked` describes, and re-fires on any relevant change while the last verdict isn't `PASS`.
- **The check is inside the boundary.** Everything that decides the verdict is in the rig folder, `.oughta/shared/` or a loaded rig. A rig that checks a behavior by running code outside them that judges the subject (a native test, a checking script) is `CONTRACT VIOLATION`: editing that code changes the verdict with no drift. Running the subject itself (its program, its scripts) to observe what it does is not: that's what a probe does. Running a native test suite is fine only for an ought about the suite; a native test kept in the rig folder is inside the boundary.
- **The rig follows the contract:** the hashing boundary and pins, the language rules, and Linux, macOS and Windows (`oughta help contract`).
- **The intent is checkable.** If a concrete intent is ambiguous ("fast", "secure", "recent"), the finding is to sharpen the intent or split it into children, not to fix the rig.
- **Abstract oughts have enough concrete oughts.** For each abstract ought, at every level:
  1. List the separate claims its intent makes. "The app is secure" implies, among others: no secrets in the repo, passwords stored safely, login can't be brute-forced, no known vulnerable dependencies, access control on every endpoint.
  2. Match each claim to the concrete oughts under it that aren't WIP.
  3. A claim with nothing checking it is a gap: `INSUFFICIENT CHILDREN`, listing the uncovered claims, with a suggested ought (name, intent, checked) for each.
  4. WIP children don't count as coverage, but mention them ("covered only by WIP `export_csv`").

  Directory oughts have no intent: skip them and check their files.
- **Decisions are recorded.** Look at the code the audited oughts cover for conventions other changes must keep: one module owning a job, a layering rule, one way to do something. A convention the code follows with no ought recording it is `UNRECORDED DECISION`; suggest the ought (name, intent, checked). Two ways of doing the same job is also `UNRECORDED DECISION`: say which one the spec should keep, and let the human decide.
- **Children belong to their parent.** A child that checks something its parent's intent doesn't cover is `UNRELATED CHILD`: move it, or the parent's intent should say more.

## Findings

One finding per ought, each with the evidence and a suggested fix:

| Kind | Meaning |
|---|---|
| `OK` | Nothing wrong. |
| `WEAKER THAN INTENT` | The probe accepts something the intent rules out. |
| `STRICTER THAN INTENT` | The probe rejects something the intent allows. |
| `CAN'T FAIL` | Nothing shows the probe can fail. |
| `CUE MISSES CASES` | The cue doesn't fire in a case `checked` describes, or doesn't re-fire while not passing. |
| `CONTRACT VIOLATION` | The rig breaks the rig contract. |
| `INTENT UNCLEAR` | The intent is too ambiguous to check. |
| `INSUFFICIENT CHILDREN` | An abstract ought makes claims no concrete ought under it checks. |
| `UNRELATED CHILD` | A child checks something its parent's intent doesn't cover. |
| `UNRECORDED DECISION` | The code follows a convention other changes must keep, or does one job two ways, and no ought records which way. |

**Change nothing** except writing the audit log. Give the human the summary. Fixes go through the normal cycle: sharpen the ought in `oughts/`, then an agent rebuilds the rig (`oughta help rig`) and locks it.

## The audit log

One YAML file per audit in `.oughta/audits/`, committed.

- **File name:** the audit's ID, its start time in UTC plus four random characters: `.oughta/audits/20261217T084700Z-k3f9.yaml`. The ID isn't repeated inside the file. Only `*.yaml` files directly in `.oughta/audits/` are logs: a `*.yml` file or a file in a subfolder is never read.
- **Append-only:** never edit or delete a log, yours or another's. A correction or a follow-up is a new audit that refers to the old one through `earlier`. `oughta` can't enforce this; it's the rule.
- **Validated** by every command that loads the project (`run`, `drill`, `status`, `lock`, `history`): another `format_version`, unknown or missing fields, a file name that doesn't match `started_at`, an `ended_at` before `started_at`, or an `earlier` reference to a finding that doesn't exist is an error (exit 2) naming the file and field.

```yaml
format_version: 1                     # the audit log format; this oughta writes 1
kind: formal                          # formal | quick
scope: [billing, login_rate_limited]  # targets, as given to oughta
reason: before the 2.0 release        # optional
initiated_by: ci                      # whatever the human gives; a role or username is preferred over a name or email
agent:
  model: claude-opus-5-5
  harness: Claude Code
  reasoning_effort: high              # optional: often unknown to the agent
  subagents: 3 subagents, one per top-level directory   # optional summary
started_at: 2026-12-17T08:47:00Z     # must match the file name
ended_at: 2026-12-17T09:12:41Z
finished: true                        # if false:
# unfinished_reason: ran out of time  # required when finished is false
commit: 4f2a9c1e…                     # or null without version control
environment: { os: linux, architecture: x86_64, oughta_version: 1.4.0 }   # nothing else: hostnames and variables can leak secrets
oughts:                               # hashes at audit time: show whether a finding still applies
  login_rate_limited: { intent_hash: …, checked_hash: …, rig_hash: … }
summary: One probe is weaker than its intent; one earlier finding is fixed.
findings:
  - id: 1
    ought: login_rate_limited
    kind: WEAKER THAN INTENT          # the kinds listed above
    status: still_open                # new | still_open | resolved
    earlier: 20261102T031500Z-m81q#2  # required for still_open and resolved
    evidence: The probe only tries a wrong password; the intent says "even with the correct password".
    suggested_fix: Add a case with the correct password on the 6th attempt.
notes: ""                             # optional
```

Fields:

- `format_version`: the version of the audit log format, `1`. A log with another or no `format_version` is an error (E0610): before 1.0, `oughta` reads no format an older version wrote (`oughta help upgrade`).
- `kind`: `formal` or `quick`.
- `scope`: the targets, as given to `oughta`.
- `reason`: optional.
- `initiated_by`: whatever the human gives. Prefer a role or username over a name or email.
- `agent`: `model` and `harness`; `reasoning_effort` and `subagents` are optional.
- `started_at`, `ended_at`: times with a time zone, written in UTC. `started_at` must match the file name, and `ended_at` can't be before it.
- `finished`: `true` or `false`; `unfinished_reason` is required when `false`.
- `commit`: the commit audited, or `null` without version control.
- `environment`: `os`, `architecture` and `oughta_version` (`oughta --version`), nothing else.
- `oughts`: each audited ought's `intent_hash`, `checked_hash` and `rig_hash` at audit time, as recorded in `.oughta/oughta.lock`, so a later reader can tell whether a finding still applies.
- `summary`: one or two sentences for the human.
- `findings`: one entry per finding: `id` (a number, unique in this log), `ought`, `kind` (from the table above), `status` (`new`, `still_open` or `resolved`), `earlier` (`<audit ID>#<finding id>`, required for `still_open` and `resolved`), `evidence`, `suggested_fix`.
- `notes`: optional.

Ought names in old logs aren't checked against the current spec: old audits may name oughts removed since.

Before starting, read earlier logs that cover the same oughts. Mark their open findings `still_open` or `resolved` in your log, with `earlier` pointing to them.
