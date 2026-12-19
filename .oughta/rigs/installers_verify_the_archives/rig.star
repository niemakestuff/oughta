load("shared:changed.star", "RELEASE", "changed")

# Reads release.yml and the smoke action. dist puts an archive's checksum in the shell installer
# and in sha256.sum only when the global build finds the build jobs' dist manifests in
# target/distrib, as `<target>-dist-manifest.json`: without them the installer says "no checksums
# to verify" and installs whatever it downloaded.
WORKFLOW = ".github/workflows/release.yml"
SMOKE = ".github/actions/smoke/action.yml"
SEPARATOR = "\n# --- the smoke action ---\n"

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

def judge(release: str, smoke: str) -> Verdict:
    problems = []
    build = job(release, "build")
    glob = job(release, "global")
    if build == None or glob == None:
        return Verdict.Fail("release.yml lacks the build or the global job")
    dist = build.find("dist build --tag \"$GITHUB_REF_NAME\" --target ${{ matrix.target }} --artifacts=local --output-format=json > dist-manifest.json")
    keep = build.find("cp dist-manifest.json \"manifest/${{ matrix.target }}-dist-manifest.json\"")
    if dist < 0 or keep < dist:
        problems.append("the build job doesn't keep dist's manifest as manifest/<target>-dist-manifest.json")
    if "name: manifest-${{ matrix.target }}\n          path: manifest/*\n" not in build:
        problems.append("the build job doesn't upload its manifest as the artifact manifest-<target>")
    if "    needs: build\n" not in glob:
        problems.append("the global job doesn't wait for the build jobs")
    fetch = glob.find("pattern: manifest-*\n          path: target/distrib\n          merge-multiple: true\n")
    installers = glob.find("dist build --tag \"$GITHUB_REF_NAME\" --artifacts=global")
    if fetch < 0 or installers < 0 or installers < fetch:
        problems.append("the global job doesn't put the manifests in target/distrib before it builds the installers")
    if "            target/distrib/*\n            !target/distrib/*-dist-manifest.json\n" not in glob:
        problems.append("the global job uploads the manifests with the release files")
    for needed in [
        "for sum in oughta-*.sha256; do",
        "grep -q \"^$hash \" sha256.sum",
        "for sum in oughta-*.tar.xz.sha256; do",
        "grep -q \"_checksum_value=\\\"$hash\\\"\" oughta-installer.sh",
    ]:
        if needed not in smoke:
            problems.append("the smoke action lacks %s" % needed)
    if len(problems) > 0:
        return Verdict.Fail("\n".join(problems))
    return Verdict.Pass

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, RELEASE)

def probe(ctx: ProbeContext) -> Verdict:
    texts = []
    for path in [WORKFLOW, SMOKE]:
        text = ctx.read_file(path)
        if not text.is_ok:
            return Verdict.Fail("could not read %s: %s" % (path, text.error.message))
        texts.append(text.value.replace("\r\n", "\n"))
    return judge(texts[0], texts[1])

def drill(param: str) -> Verdict:
    parts = param.split(SEPARATOR)
    return judge(parts[0], parts[1])

RELEASE_YML = """on:
  push:

jobs:
  build:
    steps:
      - name: Build the archive
        run: |
          dist build --tag "$GITHUB_REF_NAME" --target ${{ matrix.target }} --artifacts=local --output-format=json > dist-manifest.json
          mkdir -p manifest && cp dist-manifest.json "manifest/${{ matrix.target }}-dist-manifest.json"
      - uses: actions/upload-artifact@v4
        with:
          name: manifest-${{ matrix.target }}
          path: manifest/*

  global:
    needs: build
    steps:
      - uses: actions/download-artifact@v4
        with:
          pattern: manifest-*
          path: target/distrib
          merge-multiple: true
      - run: dist build --tag "$GITHUB_REF_NAME" --artifacts=global --output-format=json > dist-manifest.json
      - uses: actions/upload-artifact@v4
        with:
          path: |
            target/distrib/*
            !target/distrib/*-dist-manifest.json
            out/*.tgz

  publish:
    needs: smoke
"""

SMOKE_YML = """    - name: The installers
      shell: bash
      run: |
        cd artifacts/target/distrib
        for sum in oughta-*.sha256; do
          hash=$(cut -d' ' -f1 "$sum")
          grep -q "^$hash " sha256.sum
        done
        for sum in oughta-*.tar.xz.sha256; do
          hash=$(cut -d' ' -f1 "$sum")
          grep -q "_checksum_value=\\"$hash\\"" oughta-installer.sh
        done
"""

GOOD = RELEASE_YML + SEPARATOR + SMOKE_YML

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe)
        .set_drill_probe(drill, cases = [
            (GOOD, Verdict.Pass),
            # The global build finds no manifest: installers without checksums.
            (GOOD.replace("          pattern: manifest-*\n          path: target/distrib\n          merge-multiple: true\n", ""), Verdict.Fail),
            # The manifest isn't kept under the name dist looks for.
            (GOOD.replace("\"manifest/${{ matrix.target }}-dist-manifest.json\"", "manifest/"), Verdict.Fail),
            # Nothing uploads it.
            (GOOD.replace("          name: manifest-${{ matrix.target }}\n", "          name: build-${{ matrix.target }}\n"), Verdict.Fail),
            # The global job runs next to the builds, before their manifests exist.
            (GOOD.replace("    needs: build\n", ""), Verdict.Fail),
            # The per-target manifests end up in the GitHub Release.
            (GOOD.replace("            !target/distrib/*-dist-manifest.json\n", ""), Verdict.Fail),
            # The smoke test doesn't look at the installer.
            (GOOD.replace("grep -q \"_checksum_value", "true \"_checksum_value"), Verdict.Fail),
            # Or at sha256.sum.
            (GOOD.replace("grep -q \"^$hash \" sha256.sum", "true"), Verdict.Fail),
        ])
    )
