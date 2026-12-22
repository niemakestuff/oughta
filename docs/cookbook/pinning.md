# Cookbook: pinning the tools a rig runs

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
  checked: whenever a file in scripts/ changes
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

# The cue: the store holds a snapshot of scripts/ (last commit, uncommitted diff, untracked files
# and their contents). Before the first commit, `git log` and `git diff HEAD` fail, so it fires on
# every run.
def snapshot(ctx: Context[str]) -> str | None:
    commit = ctx.run_command(["git", "log", "-1", "--format=%H", "--"] + WATCHED)
    diff = ctx.run_command(["git", "diff", "HEAD", "--"] + WATCHED)
    new = ctx.run_command(["git", "ls-files", "-z", "--others", "--exclude-standard", "--"] + WATCHED)
    if not commit.is_ok or not diff.is_ok or not new.is_ok:
        return None
    if commit.value.exit_code != 0 or diff.value.exit_code != 0 or new.value.exit_code != 0:
        return None
    untracked = [path for path in new.value.standard_output.split("\0") if path != ""]
    contents = ""
    if untracked:
        hashed = ctx.run_command(["git", "hash-object", "--"] + untracked)
        if not hashed.is_ok or hashed.value.exit_code != 0:
            return None
        contents = hashed.value.standard_output
    return "%s %d %s %s" % (commit.value.standard_output.strip(), hash(diff.value.standard_output), new.value.standard_output, contents)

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
        .cue(changed)
        .probe(probe, timeout_in_ms = 300000)
        .drill_probe(drill_case, cases = [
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

## Pins without containers

A version file or lockfile in the rig folder, or in `.oughta/shared/`, pins a tool too, as long as the probe runs the tool through it. These need no Docker or Nix:

- **A Rust toolchain:** a `rust-toolchain.toml` in the rig folder names it (`channel = "1.92.0"`). rustup looks for that file only in the directory a command runs in and its parents, and commands run in the project root, so the probe reads the channel from the file and passes it to cargo: `["cargo", "+" + channel, "clippy", ...]`.
- **Crates:** a crate of its own under `.oughta/shared/` with its own `Cargo.lock`, run with `cargo run --manifest-path ... --locked`, as the checker crate in `oughta help cookbook/rust_code`: `--locked` refuses to run when the lockfile doesn't match, so dependencies change only with the lockfile.
- **Python tools:** a `pyproject.toml` and `uv.lock` in the rig folder, run with `["uv", "run", "--project", ".oughta/rigs/NAME", "--locked", "ruff", "check", "src"]`. The command still runs in the project root; uv's `.venv` in the rig folder ignores itself, so it isn't hashed.
- **A tool that reads no pin file** (`python`, `node`, `bash`, `curl`): keep the exact version expected in the rig folder. The probe runs `TOOL --version` and returns `UNKNOWN` on any other version, so a toolchain change shows, and changing the expected version is drift. With uv, `uv run --python X.Y.Z` pins Python itself. The toolchain stays out of the intent.

Keep what the tool installs or builds out of the boundary, or git-ignored: a `target/` or `node_modules/` in the rig folder would be hashed. Treat a missing `rustup`, `cargo` or `uv`, or a toolchain that isn't installed, as `UNKNOWN`, like a missing `docker`.

**On Windows**, Nix doesn't run and Docker needs Docker Desktop, so a rig pinned that way gets `UNKNOWN` there. When the ought must get a verdict on Windows too, pin with a toolchain file or lockfile, which rustup, cargo and uv read on every system.

## Notes

- Pin by digest (`image:tag@sha256:...`), not by tag alone: a tag can move.
- The pin only counts if the probe runs inside it. A probe that calls whatever `shellcheck` is installed isn't protected.
- Docker and Nix rarely exist on every machine that runs `oughta drill` (CI, other OSes): give pinned rigs a drill probe.
