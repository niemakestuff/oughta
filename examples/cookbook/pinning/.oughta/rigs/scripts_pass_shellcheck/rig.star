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

# The cue: the store holds a fingerprint of WATCHED: the name and contents of every file in it,
# committed or not.
def changed(ctx: CueContext[str]) -> bool:
    files = ctx.hash_files(WATCHED)
    if not files.is_ok:
        return True                                  # can't tell: look
    before = ctx.read_store()
    ctx.write_store(files.value)                     # kept only on PASS, FAIL or SKIPPED
    last = ctx.previous_reading
    if before == None or last == None or last.verdict_kind != Verdict.Pass:
        return True                                  # never checked, or not passing: keep looking
    return files.value != before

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
