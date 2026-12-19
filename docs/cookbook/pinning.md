# Cookbook: pinning a rig with Docker or Nix

`oughta` hashes the rig folder, not the tools a probe runs. To make a tool part of the rig, put its pin in the rig folder and run the tool through that pin. Here shellcheck runs inside an image pinned by digest in the rig's `Dockerfile`: changing the pin changes the rig's hash, so the ought shows `MODIFIED` until re-locked.

Runnable project: `examples/cookbook/pinning/`. `oughta drill` needs no Docker; the real probe needs a running Docker daemon and returns `UNKNOWN` without one.

```text
cd examples/cookbook/pinning
oughta drill
oughta run --skip-cue -v
```

## The spec

```yaml
# oughts/scripts.yaml
intent: The project's tooling is sound.

scripts_pass_shellcheck:
  intent: Every shell script in scripts/ passes shellcheck 0.10.0 with no findings.
  when: whenever a file in scripts/ changes
```

## The pin

`.oughta/rigs/scripts_pass_shellcheck/Dockerfile`:

```text
# shellcheck 0.10.0, pinned by digest. This file is in the rig folder, so changing the pin
# changes the rig's hash and the ought shows as MODIFIED until re-locked.
FROM koalaman/shellcheck-alpine:v0.10.0@sha256:5921d946dac740cbeec2fb1c898747b6105e585130cc7f0602eec9a10f7ddb63
COPY scripts/ /scripts/
RUN shellcheck /scripts/*.sh
```

The build context is the project root; a `.dockerignore` named after the Dockerfile, next to it, limits it to `scripts/`:

`.oughta/rigs/scripts_pass_shellcheck/Dockerfile.dockerignore`:

```text
# The build context is the project root; send only scripts/.
*
!scripts
```

## The rig

```python
# .oughta/rigs/scripts_pass_shellcheck/rig.star
# scripts_pass_shellcheck: runs shellcheck inside the digest-pinned image in this rig's Dockerfile,
# so every machine checks with the same shellcheck. The build context is the project root;
# Dockerfile.dockerignore limits it to scripts/. Docker caches a passing build.

BUILD = ["docker", "build", "--progress=plain", "--file", ".oughta/rigs/scripts_pass_shellcheck/Dockerfile", "."]
WATCHED = ["scripts"]

Build = record(exit_code = int, output = str)

def is_code(word: str) -> bool:
    return len(word) == 6 and word.startswith("SC") and word[2:].isdigit()

# shellcheck's findings in the build log: "In /scripts/x.sh line 6:" then "^-- SC2086 (info): ...".
def findings(output: str) -> list[str]:
    found = []
    where = ""
    for line in output.splitlines():
        start = line.find("In /scripts/")
        if start >= 0:
            where = line[start + len("In /scripts/"):].rstrip(":")
        for word in line.split():
            if is_code(word) and (where + " " + word) not in found:
                found.append(where + " " + word)
    return found

# The decision logic, shared by the probe and the drill probe.
def judge(build: Build) -> Verdict:
    if build.exit_code == 0:
        return Verdict.Pass
    found = findings(build.output)
    if found:
        return Verdict.Fail("shellcheck: " + "; ".join(found))
    lines = build.output.strip().splitlines()
    last = "no output"
    if lines:
        last = lines[-1]
    return Verdict.Unknown("docker build failed before shellcheck ran: " + last)

# The cue: the store holds a snapshot of scripts/ (last commit, uncommitted diff, untracked files).
def snapshot(ctx: Context[str]) -> str | None:
    commit = ctx.run_command(["git", "log", "-1", "--format=%H", "--"] + WATCHED)
    diff = ctx.run_command(["git", "diff", "HEAD", "--"] + WATCHED)
    new = ctx.run_command(["git", "ls-files", "--others", "--exclude-standard", "--"] + WATCHED)
    if not commit.is_ok or not diff.is_ok or not new.is_ok:
        return None
    if commit.value.exit_code != 0 or diff.value.exit_code != 0 or new.value.exit_code != 0:
        return None
    return "%s %d %s" % (commit.value.standard_output.strip(), hash(diff.value.standard_output), new.value.standard_output.strip())

def changed(ctx: CueContext[str]) -> bool:
    now = snapshot(ctx)
    if now == None:
        return True
    before = ctx.read_store()
    ctx.write_store(now)
    last = ctx.previous_reading
    if before == None or last == None or last.verdict_kind != Verdict.Pass:
        return True
    return now != before

def probe(ctx: ProbeContext[str]) -> Verdict:
    result = ctx.run_command(BUILD)
    if not result.is_ok:
        return Verdict.Unknown(result.error.message)        # docker isn't installed
    out = result.value
    return judge(Build(exit_code = out.exit_code, output = out.standard_output + out.standard_error))

def drill_case(param: Build) -> Verdict:
    return judge(param)

CLEAN = """#7 [3/3] RUN shellcheck /scripts/*.sh
#7 DONE 0.4s
#8 exporting to image
#8 DONE 0.0s
"""

UNQUOTED = """#7 [3/3] RUN shellcheck /scripts/*.sh
#7 0.301
#7 0.301 In /scripts/backup.sh line 6:
#7 0.301 cp $dump "$target"
#7 0.301    ^---^ SC2086 (info): Double quote to prevent globbing and word splitting.
#7 ERROR: process "/bin/sh -c shellcheck /scripts/*.sh" did not complete successfully: exit code: 1
"""

NO_DAEMON = "ERROR: failed to connect to the docker API at unix:///var/run/docker.sock; check if the path is correct and if the daemon is running\n"

def main() -> Rig:
    return (
        Rig()
        .set_cue(changed)
        .set_probe(probe, timeout_in_ms = 300000)
        .set_drill_probe(drill_case, cases = [
            (Build(exit_code = 0, output = CLEAN), Verdict.Pass),
            (Build(exit_code = 1, output = UNQUOTED), Verdict.Fail),
            (Build(exit_code = 1, output = NO_DAEMON), Verdict.Unknown),
        ])
    )
```

## Nix instead of Docker

Put `flake.nix` and `flake.lock` in the rig folder and run every command through them:

```text
.oughta/rigs/scripts_pass_shellcheck/
├── flake.nix      # devShell with pkgs.shellcheck
├── flake.lock     # pins nixpkgs: the rig's hash covers it
└── rig.star
```

```python
CHECK = ["nix", "develop", "./.oughta/rigs/scripts_pass_shellcheck", "--command", "shellcheck", "scripts/backup.sh"]
```

Treat a missing `nix` (`CommandError` with kind `NotFound`) as `UNKNOWN`, like a missing `docker`.

## Notes

- Pin by digest (`image:tag@sha256:...`), not by tag alone: a tag can move.
- The pin only counts if the probe runs inside it. A probe that calls whatever `shellcheck` is installed isn't protected.
- Docker and Nix rarely exist on every machine that runs `oughta drill` (CI, other OSes): give pinned rigs a drill probe.
