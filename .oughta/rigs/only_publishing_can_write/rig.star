load("shared:changed.star", "RELEASE", "changed")

# Reads release.yml and ci.yml. Permissions set at the top of a workflow apply to every job: the
# release workflow reads only there and gives write and id-token to the publish job alone, and CI
# reads only. A job that sets no permissions gets the top-level ones.
RELEASE_YML = ".github/workflows/release.yml"
CI_YML = ".github/workflows/ci.yml"
SEPARATOR = "\n# --- ci.yml ---\n"
READ_ONLY = "\npermissions:\n  contents: read\n"

def job(text: str, name: str) -> str | None:
    start = text.find("\n  %s:\n" % name)
    if start < 0:
        return None
    lines = text[start + 1:].splitlines()
    end = len(lines)
    for i in range(1, len(lines)):
        line = lines[i]
        if line.startswith("  ") and not line.startswith("   ") and line.strip().endswith(":"):
            end = i
            break
    return "\n".join(lines[:end])

def judge(release: str, ci: str) -> Verdict:
    problems = []
    jobs = release.find("\njobs:\n")
    if jobs < 0:
        return Verdict.Fail("release.yml has no jobs")
    if READ_ONLY not in release[:jobs]:
        problems.append("release.yml doesn't give its jobs read-only permissions by default")
    publish = job(release, "publish")
    if publish == None:
        return Verdict.Fail("release.yml has no publish job")
    if "    permissions:\n      contents: write\n      id-token: write\n" not in publish:
        problems.append("the publish job can't write releases or request an OIDC token")
    elsewhere = release.replace(publish, "")
    for grant in [": write", "write-all"]:
        if grant in elsewhere:
            problems.append("release.yml grants %s outside the publish job" % grant.strip(": "))
    if READ_ONLY not in ci[:max(ci.find("\njobs:\n"), 0)]:
        problems.append("ci.yml doesn't read only")
    for grant in [": write", "write-all"]:
        if grant in ci:
            problems.append("ci.yml grants %s" % grant.strip(": "))
    # A secret, such as a registry token or a token that can push, lets a step publish or push
    # whatever permissions its job has.
    for marker in ["secrets.", "secrets: inherit"]:
        if marker in elsewhere:
            problems.append("release.yml passes %s outside the publish job" % marker.strip("."))
        if marker in ci:
            problems.append("ci.yml uses %s" % marker.strip("."))
    if len(problems) > 0:
        return Verdict.Fail("\n".join(problems))
    return Verdict.Pass

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, RELEASE)

def probe(ctx: ProbeContext) -> Verdict:
    texts = []
    for path in [RELEASE_YML, CI_YML]:
        text = ctx.read_file(path)
        if not text.is_ok:
            return Verdict.Fail("could not read %s: %s" % (path, text.error.message))
        texts.append(text.value.replace("\r\n", "\n"))
    return judge(texts[0], texts[1])

def drill(param: str) -> Verdict:
    parts = param.split(SEPARATOR)
    return judge(parts[0], parts[1])

GOOD_RELEASE = """on:
  push:

permissions:
  contents: read

jobs:
  build:
    steps:
      - run: dist build

  publish:
    needs: smoke
    environment: release
    permissions:
      contents: write
      id-token: write
    steps:
      - run: npm publish
"""

GOOD_CI = """on:
  push:

permissions:
  contents: read

jobs:
  test:
    steps:
      - run: cargo test
"""

GOOD = GOOD_RELEASE + SEPARATOR + GOOD_CI

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe)
        .drill_probe(drill, cases = [
            (GOOD, Verdict.Pass),
            # Write and id-token for every job.
            (GOOD.replace("permissions:\n  contents: read\n\njobs:\n  build:", "permissions:\n  contents: write\n  id-token: write\n\njobs:\n  build:", 1), Verdict.Fail),
            # No default: the repository's, which may be write.
            (GOOD.replace("permissions:\n  contents: read\n\njobs:\n  build:", "jobs:\n  build:", 1), Verdict.Fail),
            # A build job that can mint an OIDC token.
            (GOOD.replace("      - run: dist build\n", "    permissions:\n      id-token: write\n    steps:\n      - run: dist build\n"), Verdict.Fail),
            # The publish job that can't.
            (GOOD.replace("      id-token: write\n", ""), Verdict.Fail),
            # CI with the repository's default.
            (GOOD.replace(SEPARATOR + "on:\n  push:\n\npermissions:\n  contents: read\n", SEPARATOR + "on:\n  push:\n"), Verdict.Fail),
            # CI that can write.
            (GOOD.replace("      - run: cargo test\n", "    permissions:\n      contents: write\n    steps:\n      - run: cargo test\n"), Verdict.Fail),
            # A build step handed the registry token.
            (GOOD.replace("      - run: dist build\n", "      - run: dist build\n        env:\n          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n"), Verdict.Fail),
            # A build job given every secret.
            (GOOD.replace("  build:\n", "  build:\n    secrets: inherit\n", 1), Verdict.Fail),
            # CI checking out with a token that can push.
            (GOOD.replace("      - run: cargo test\n", "      - uses: actions/checkout@v7\n        with:\n          token: ${{ secrets.RELEASE_PLZ_TOKEN }}\n      - run: cargo test\n"), Verdict.Fail),
            # The publish job uses one.
            (GOOD.replace("      - run: npm publish\n", "      - run: cargo publish\n        env:\n          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n"), Verdict.Pass),
        ])
    )
