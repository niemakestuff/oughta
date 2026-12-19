# Cookbook: a meta-ought for mutation testing

A meta-ought whose subject is another ought: it shows that `no_debug_in_production`'s probe really fails when the config turns debug on. It loads the other rig with `load("rig:NAME", ...)`, makes a temporary copy of the project, mutates the copy with a patch, and calls the loaded probe with `ctx.create_context_for_rig("NAME", subject_root = COPY)`, so the probe reads files and runs commands in the copy. The working tree is never touched.

Runnable project: `examples/cookbook/meta_ought/`. The real probe needs a git checkout with the project committed (it copies `HEAD` with `git worktree add`).

```text
cd examples/cookbook/meta_ought
oughta drill
oughta run -v
```

## The spec

```yaml
# oughts/config.yaml
intent: Production runs with safe settings.

no_debug_in_production:
  intent: config/production.toml exists and never turns on debug mode.
  when: whenever config/production.toml changes
```

```yaml
# oughts/meta.yaml
intent: The oughts themselves stay trustworthy.

debug_check_can_fail:
  intent: >
    The probe of no_debug_in_production fails on a copy of the project whose
    config/production.toml sets debug = true.
  when: whenever the rig of no_debug_in_production changes
```

## The target rig

```python
# .oughta/rigs/no_debug_in_production/rig.star
# no_debug_in_production: reads the config file directly; no command needed.

CONFIG = "config/production.toml"

# The decision logic, shared by the probe, the drill probe and the meta-ought that loads this rig.
def judge(text: str) -> Verdict:
    for line in text.splitlines():
        setting = line.split("#")[0].replace(" ", "").replace("\t", "")
        if setting == "debug=true":
            return Verdict.Fail("%s turns on debug: %s" % (CONFIG, line.strip()))
    return Verdict.Pass

# The cue: the store holds the file's text as last seen.
def cue(ctx: CueContext[str]) -> bool:
    result = ctx.read_file(CONFIG)
    text = ""
    if result.is_ok:
        text = result.value
    before = ctx.read_store()
    ctx.write_store(text)
    last = ctx.previous_reading
    if before == None or last == None or last.verdict_kind != Verdict.Pass:
        return True
    return text != before

def probe(ctx: ProbeContext[str]) -> Verdict:
    result = ctx.read_file(CONFIG)
    if not result.is_ok:
        if result.error.kind == "NotFound":
            return Verdict.Fail(CONFIG + " is missing")
        return Verdict.Unknown(result.error.message)
    return judge(result.value)

def drill_case(param: str) -> Verdict:
    return judge(param)

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe)
        .set_drill_probe(drill_case, cases = [
            ("[server]\nport = 8080\ndebug = false\n", Verdict.Pass),
            ("[server]\n# debug = true while testing\n", Verdict.Pass),
            ("[server]\nport = 8080\ndebug = true\n", Verdict.Fail),
            ("[server]\ndebug=true # temporary\n", Verdict.Fail),
        ])
    )
```

## The meta-ought's rig

```python
# .oughta/rigs/debug_check_can_fail/rig.star
# debug_check_can_fail: mutation testing. Makes a temporary copy of the project (a git worktree at
# HEAD), applies mutant.patch to it (debug = true), and runs no_debug_in_production's probe there.
# The loaded rig's folder is part of this rig's hash.

load("rig:no_debug_in_production", target_judge = "judge", target_probe = "probe")

TARGET = "no_debug_in_production"
PATCH = ".oughta/rigs/debug_check_can_fail/mutant.patch"

# The decision logic, shared by the probe and the drill probe: the target must fail on the mutant.
def judge_mutant(verdict: Verdict) -> Verdict:
    if verdict.kind == Verdict.Fail:
        return Verdict.Pass
    if verdict.kind == Verdict.Pass:
        return Verdict.Fail("%s passed on a copy with debug = true" % TARGET)
    return Verdict.Unknown("%s couldn't tell on the mutant: %s" % (TARGET, verdict.reason))

# Runs git; its trimmed standard output, or None on any failure.
def git(ctx: Context, arguments: list[str]) -> str | None:
    result = ctx.run_command(["git"] + arguments)
    if not result.is_ok or result.value.exit_code != 0:
        return None
    return result.value.standard_output.strip()

# previous_reading is None after any change to this rig or to the rig it loads.
def cue(ctx: CueContext) -> bool:
    last = ctx.previous_reading
    return last == None or last.verdict_kind != Verdict.Pass

def probe(ctx: ProbeContext, TMPDIR: str = "", TEMP: str = "") -> Verdict:
    top = git(ctx, ["rev-parse", "--show-toplevel"])
    prefix = git(ctx, ["rev-parse", "--show-prefix"])        # the project's folder inside the repository
    if top == None or prefix == None:
        return Verdict.Unknown("needs a git checkout")
    copy = (TMPDIR or TEMP or "/tmp") + "/oughta-mutant-" + ctx.ought_name
    git(ctx, ["worktree", "remove", "--force", copy])          # left over from an interrupted reading
    if git(ctx, ["worktree", "add", "--detach", "--force", copy]) == None:
        return Verdict.Unknown("could not create a copy at " + copy)
    subject = copy + "/" + prefix
    verdict = Verdict.Unknown("could not apply mutant.patch to the copy")
    if git(ctx, ["-C", subject, "apply", top + "/" + prefix + PATCH]) != None:
        verdict = judge_mutant(target_probe(ctx.create_context_for_rig(TARGET, subject_root = subject)))
    git(ctx, ["worktree", "remove", "--force", copy])
    return verdict

# param: the mutated config text. Calls the target's own decision logic on it.
def drill_case(param: str) -> Verdict:
    return judge_mutant(target_judge(param))

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe, timeout_in_ms = 30000)
        .set_drill_probe(drill_case, cases = [
            ("[server]\nport = 8080\ndebug = true\n", Verdict.Pass),
            ("[server]\nport = 8080\ndebug=true\n", Verdict.Pass),
            ("[server]\nport = 8080\ndebug = false\n", Verdict.Fail),
        ])
    )
```

The patch lives in the rig folder, so it's hashed with the rig:

`.oughta/rigs/debug_check_can_fail/mutant.patch`:

```text
--- a/config/production.toml
+++ b/config/production.toml
@@ -1,3 +1,3 @@
 [server]
 port = 8080
-debug = false
+debug = true
```

## Notes

- `load("rig:no_debug_in_production", target_probe = "probe")` renames on load, so the loaded names don't clash with this rig's own. The loaded rig's folder is part of this rig's hash: changing it makes this ought `MODIFIED` and its previous reading `None`, so the cue fires.
- `create_context_for_rig` gives `ERROR` unless the target's drift is `OK`. Nothing is recorded for the target, its store is read-only, and the call runs within this probe's time limit.
- The drill probe calls the target's `judge` on the mutated text, so `oughta drill` runs both rigs' decision logic without git.
- `--show-prefix` keeps it working when the project is a subfolder of the repository.
- Never run `oughta run` on the same project from inside a rig: it refuses. Load the rig instead.
