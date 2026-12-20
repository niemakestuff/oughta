load("shared:changed.star", "RELEASE", "changed")

# Reads release.yml. The smoke tests run three of the six binaries (Linux x64, Windows x64, macOS
# arm64), so each build job runs its own binary once, on a runner of the binary's own system and
# architecture, before packaging it. The Intel Mac binary may run on Apple Silicon, through
# Rosetta 2: each Mac binary's architecture is checked first, so an arm64 binary built in its place
# can't pass.
WORKFLOW = ".github/workflows/release.yml"
RUNS = "test \"$(\"$BIN\" --version)\" = \"oughta $VERSION\""
ARCHS = [
    "x86_64-apple-darwin) test \"$(lipo -archs \"$BIN\")\" = x86_64 ;;",
    "aarch64-apple-darwin) test \"$(lipo -archs \"$BIN\")\" = arm64 ;;",
]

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

def field(entry: str, name: str) -> str | None:
    at = entry.find(" %s: " % name)
    if at < 0:
        return None
    rest = entry[at + len(name) + 3:]
    return rest.split(",")[0].strip(" }")

# Whether a runner label runs a target's binary natively.
def native(target: str, runner: str) -> bool:
    arm = "arm" in runner
    if "apple-darwin" in target:
        if not runner.startswith("macos-"):
            return False
        intel = "intel" in runner or runner in ["macos-13", "macos-12"]
        # Apple Silicon runs the Intel binary through Rosetta 2, not the other way round.
        return target.startswith("x86_64") or not intel
    if "linux" in target:
        if not runner.startswith("ubuntu-"):
            return False
    elif "windows" in target:
        if not runner.startswith("windows-"):
            return False
    else:
        return False
    return arm == target.startswith("aarch64")

def judge(text: str) -> Verdict:
    build = job(text, "build")
    if build == None:
        return Verdict.Fail("release.yml has no build job")
    problems = []
    entries = [l for l in build.splitlines() if l.strip().startswith("- { target: ")]
    if len(entries) != 6:
        problems.append("the build matrix has %d targets, not 6" % len(entries))
    for entry in entries:
        target = field(entry, "target")
        runner = field(entry, "os")
        if target == None or runner == None or not native(target, runner):
            problems.append("%s doesn't run on its own system: %s" % (target, runner))
    resolved = build.find("BIN=\"target/$TARGET/dist/$EXE\"")
    runs = build.find(RUNS)
    packaged = build.find("cp \"$BIN\" \"out/npm/bin/$EXE\"")
    if runs < 0:
        problems.append("the build job doesn't run its binary: %s" % RUNS)
    elif resolved < 0 or packaged < 0 or not (resolved < runs and runs < packaged):
        problems.append("the build job doesn't run its binary between finding and packaging it")
    for arch in ARCHS:
        at = build.find(arch)
        if at < 0 or at < resolved or (runs >= 0 and at > runs):
            problems.append("the build job doesn't check the Mac binary's architecture before running it: %s" % arch)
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

GOOD = """jobs:
  build:
    strategy:
      matrix:
        include:
          - { target: x86_64-unknown-linux-musl, os: ubuntu-latest, npm: linux-x64 }
          - { target: aarch64-unknown-linux-musl, os: ubuntu-24.04-arm, npm: linux-arm64 }
          - { target: x86_64-apple-darwin, os: macos-latest, npm: darwin-x64 }
          - { target: aarch64-apple-darwin, os: macos-latest, npm: darwin-arm64 }
          - { target: x86_64-pc-windows-msvc, os: windows-latest, npm: win32-x64 }
          - { target: aarch64-pc-windows-msvc, os: windows-11-arm, npm: win32-arm64 }
    steps:
      - run: |
          BIN="target/$TARGET/dist/$EXE"
          case "$TARGET" in
            x86_64-apple-darwin) test "$(lipo -archs "$BIN")" = x86_64 ;;
            aarch64-apple-darwin) test "$(lipo -archs "$BIN")" = arm64 ;;
          esac
          test "$("$BIN" --version)" = "oughta $VERSION"
          cp "$BIN" "out/npm/bin/$EXE"

  global:
    steps:
      - run: dist build
"""

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe)
        .drill_probe(drill, cases = [
            (GOOD, Verdict.Pass),
            # The binary is packaged without ever running.
            (GOOD.replace("          test \"$(\"$BIN\" --version)\" = \"oughta $VERSION\"\n", ""), Verdict.Fail),
            # Run after it's packaged.
            (GOOD.replace("          test \"$(\"$BIN\" --version)\" = \"oughta $VERSION\"\n          cp \"$BIN\" \"out/npm/bin/$EXE\"\n", "          cp \"$BIN\" \"out/npm/bin/$EXE\"\n          test \"$(\"$BIN\" --version)\" = \"oughta $VERSION\"\n"), Verdict.Fail),
            # Cross-built on an x64 runner: the arm64 binary can't run there.
            (GOOD.replace("os: ubuntu-24.04-arm", "os: ubuntu-latest"), Verdict.Fail),
            (GOOD.replace("os: windows-11-arm", "os: windows-latest"), Verdict.Fail),
            # The Intel Mac binary on an Intel Mac too; the arm64 one on an Intel Mac can't run.
            (GOOD.replace("os: macos-latest, npm: darwin-x64", "os: macos-15-intel, npm: darwin-x64"), Verdict.Pass),
            (GOOD.replace("os: macos-latest, npm: darwin-arm64", "os: macos-15-intel, npm: darwin-arm64"), Verdict.Fail),
            # A Mac binary's architecture not checked, or checked after it ran.
            (GOOD.replace("            x86_64-apple-darwin) test \"$(lipo -archs \"$BIN\")\" = x86_64 ;;\n", ""), Verdict.Fail),
            (GOOD.replace("            aarch64-apple-darwin) test \"$(lipo -archs \"$BIN\")\" = arm64 ;;\n", ""), Verdict.Fail),
            (GOOD.replace("          test \"$(\"$BIN\" --version)\" = \"oughta $VERSION\"\n", "").replace("          case \"$TARGET\" in\n", "          test \"$(\"$BIN\" --version)\" = \"oughta $VERSION\"\n          case \"$TARGET\" in\n"), Verdict.Fail),
            # A target missing.
            (GOOD.replace("          - { target: x86_64-pc-windows-msvc, os: windows-latest, npm: win32-x64 }\n", ""), Verdict.Fail),
        ])
    )
