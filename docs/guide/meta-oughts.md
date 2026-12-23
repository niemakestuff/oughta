# Meta-oughts

A meta-ought is an ought whose subject is other oughts. It's an ordinary ought: same spec, same rigs, same lock.

```yaml
# oughts/meta.yaml
intent: The oughts themselves stay trustworthy.

every_probe_can_fail:
  intent: Every concrete ought under app has a probe shown to FAIL against a mutated copy of the code.
  checked: nightly

nothing_rots:
  intent: Every concrete ought that isn't WIP has a PASS reading from the last 7 days.
  checked: every morning
```

A narrower meta-ought checks one probe:

```yaml
domain_imports_check_can_fail:
  intent: The probe of domain_has_no_framework_imports fails on a copy of the code with a forbidden import added to src/domain/.
  checked: whenever the rig of domain_has_no_framework_imports changes
```

## What a meta-ought's rig can use

- **Read-only commands:** `oughta status --format json` and `oughta history --format json`, run with `ctx.run_command`. They answer at once, even while `oughta lock` or a run is in progress. Their fields: `oughta help reference/json-output`.
- **Another rig's functions:** `load("rig:NAME", "probe")`, then call them with `ctx.create_context_for_rig("NAME")` as their `ctx`. That ought must have drift `OK`. Nothing is recorded for it, its store is read-only, and the call runs within the caller's time limit.
- **A copy of the subject:** `ctx.create_context_for_rig("NAME", subject_root = PATH)` runs that rig's commands and file reads in `PATH`, an absolute path to a temporary copy. Mutation testing always mutates a copy, never the working tree.

`oughta run`, `drill`, `lock` and `init` refuse to run inside a rig of the same project. Load the rig instead.

## Example: the probe can fail against the real subject

```python
load("rig:domain_has_no_framework_imports", "probe")

def succeeded(ctx: Context, arguments: list[str]) -> bool:
    result = ctx.run_command(arguments)
    return result.is_ok and result.value.exit_code == 0

def cue(ctx: CueContext) -> bool:
    # previous_reading is None after any change to this rig or the rig it loads
    last = ctx.previous_reading
    return last == None or last.verdict_kind != Verdict.Pass

def check(ctx: ProbeContext, TMPDIR: str = "", TEMP: str = "") -> Verdict:
    top = ctx.run_command(["git", "rev-parse", "--show-toplevel"])
    if not top.is_ok or top.value.exit_code != 0 or (TMPDIR == "" and TEMP == ""):
        return Verdict.Unknown("needs a git checkout and a temp directory")
    patch = top.value.standard_output.strip() + "/.oughta/rigs/domain_imports_check_can_fail/mutant.patch"
    root = (TMPDIR or TEMP) + "/oughta-mutant-" + ctx.ought_name
    if not succeeded(ctx, ["git", "worktree", "add", "--detach", "--force", root]):
        return Verdict.Unknown("could not create a copy at " + root)
    verdict = Verdict.Unknown("could not apply mutant.patch")
    if succeeded(ctx, ["git", "-C", root, "apply", patch]):
        verdict = probe(ctx.create_context_for_rig("domain_has_no_framework_imports", subject_root = root))
    succeeded(ctx, ["git", "worktree", "remove", "--force", root])
    if verdict.kind == Verdict.Unknown:
        return verdict
    if verdict.kind != Verdict.Fail:
        return Verdict.Fail("the probe passed on a copy with a forbidden import")
    return Verdict.Pass

def main() -> Rig:
    return Rig().cue(cue).probe(check, timeout_in_ms = 30000)
```

`mutant.patch`, in the same rig folder, adds `import sqlalchemy` to a file in `src/domain/`. The loaded rig's folder is part of this rig's hash, so changing that rig makes this one `MODIFIED` and its previous reading `None`: the cue then fires.

`oughta lock` already shows that a rig with a drill probe can fail on mock data. A meta-ought like this one shows it against the real subject, and covers rigs without a drill probe.
