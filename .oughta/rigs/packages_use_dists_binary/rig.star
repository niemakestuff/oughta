load("shared:changed.star", "RELEASE", "changed")

# Reads release.yml: in each build job, the npm platform package and the wheel are made from the
# binary `dist build` just built for the job's target, the one in dist's archive, and nothing else
# builds a binary.
WORKFLOW = ".github/workflows/release.yml"

def job(text: str, name: str) -> str | None:
    start = text.find("\n  %s:\n" % name)
    if start < 0:
        return None
    rest = text[start + 1:]
    lines = rest.splitlines()
    end = len(lines)
    for i in range(1, len(lines)):
        line = lines[i]
        if line.startswith("  ") and not line.startswith("   ") and line.strip().endswith(":"):
            end = i
            break
    return "\n".join(lines[:end])

def judge(text: str) -> Verdict:
    build = job(text, "build")
    if build == None:
        return Verdict.Fail("release.yml has no build job")
    problems = []
    dist = build.find("dist build --tag \"$GITHUB_REF_NAME\" --target ${{ matrix.target }} --artifacts=local")
    package = build.find("name: Package for npm and PyPI")
    if dist < 0:
        problems.append("the build job doesn't run dist build for its target")
    if package < 0:
        problems.append("the build job doesn't package for npm and PyPI")
    if dist >= 0 and package >= 0 and package < dist:
        problems.append("the build job packages before dist builds")
    steps = build[package:] if package >= 0 else ""
    for needed in [
        "BIN=\"target/$TARGET/dist/$EXE\"",
        "cp \"$BIN\" \"out/npm/bin/$EXE\"",
        "python3 - \"$BIN\" ",
    ]:
        if needed not in steps:
            problems.append("the packaging step lacks %s" % needed)
    for line in steps.splitlines():
        if line.strip().startswith("[ -f \"$BIN\" ] ||") and "*$TARGET*" not in line:
            problems.append("the fallback for BIN looks beyond the job's target: %s" % line.strip())
    if "target/distrib/*" not in build or "out/*.tgz" not in build or "out/*.whl" not in build:
        problems.append("the build job doesn't upload dist's archives with the npm package and the wheel")
    for builds in ["cargo build", "cargo rustc", "cross build", "maturin"]:
        if builds in text:
            problems.append("release.yml builds a binary another way: %s" % builds)
    if len(problems) > 0:
        return Verdict.Fail("\n".join(problems))
    return Verdict.Pass

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, RELEASE)

def probe(ctx: ProbeContext) -> Verdict:
    text = ctx.read_file(WORKFLOW)
    if not text.is_ok:
        return Verdict.Fail("could not read %s: %s" % (WORKFLOW, text.error.message))
    return judge(text.value.replace("\r\n", "\n"))

def drill(param: str) -> Verdict:
    return judge(param)

GOOD = """on:
  push:

jobs:
  build:
    steps:
      - name: Build the archive
        run: dist build --tag "$GITHUB_REF_NAME" --target ${{ matrix.target }} --artifacts=local --output-format=json > dist-manifest.json
      - name: Package for npm and PyPI
        run: |
          BIN="target/$TARGET/dist/$EXE"
          [ -f "$BIN" ] || BIN="$(find target -path "*$TARGET*" -name "$EXE" -type f | head -1)"
          cp "$BIN" "out/npm/bin/$EXE"
          python3 - "$BIN" "$VERSION" "$WHEEL_TAG" "$EXE" <<'PY'
          PY
      - uses: actions/upload-artifact@v4
        with:
          path: |
            target/distrib/*
            out/*.tgz
            out/*.whl

  global:
    steps:
      - run: dist build --tag "$GITHUB_REF_NAME" --artifacts=global
"""

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe)
        .set_drill_probe(drill, cases = [
            (GOOD, Verdict.Pass),
            # The wheel from another binary.
            (GOOD.replace("python3 - \"$BIN\" ", "python3 - \"target/release/$EXE\" "), Verdict.Fail),
            # The npm package from a binary built separately.
            (GOOD.replace("cp \"$BIN\"", "cargo build --release && cp \"target/release/$EXE\""), Verdict.Fail),
            # Packaged before dist built.
            (GOOD.replace("      - name: Build the archive\n        run: dist build --tag \"$GITHUB_REF_NAME\" --target ${{ matrix.target }} --artifacts=local --output-format=json > dist-manifest.json\n", "").replace("            out/*.whl\n", "            out/*.whl\n      - run: dist build --tag \"$GITHUB_REF_NAME\" --target ${{ matrix.target }} --artifacts=local\n"), Verdict.Fail),
            # A fallback that takes any binary.
            (GOOD.replace("-path \"*$TARGET*\" ", ""), Verdict.Fail),
            # dist's archives uploaded from somewhere else.
            (GOOD.replace("            target/distrib/*\n", ""), Verdict.Fail),
        ])
    )
