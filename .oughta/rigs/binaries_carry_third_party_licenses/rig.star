load("shared:changed.star", "RELEASE", "changed")

# Reads the release files: one job generates the notices of every build target with cargo-about
# downloaded at its pinned version, in a single run for every target, and cuts each target's file
# from it with cargo tree and about.jq; each build job waits for it and puts its target's file in
# place before dist builds the archive, dist puts them in the archive, the npm platform package
# copies and lists them, and cargo-about accepts exactly the licenses deny.toml allows. The wheel is
# built with release.yml's own wheel script, in a temporary directory with stand-ins for the files
# it reads, and about.jq renders a sample with jq.
NOTICES = "THIRD-PARTY-LICENSES.txt"
FILES = [".github/workflows/release.yml", "dist-workspace.toml", "about.toml", "deny.toml"]

# Runs the wheel script (argv[1]) as the build job does; prints the wheel's names, a line "--",
# and its METADATA.
BUILD = """
import os, subprocess, sys, tempfile, zipfile
with tempfile.TemporaryDirectory() as d:
    for f in ["README.md", "LICENSE-MIT", "LICENSE-APACHE", "THIRD-PARTY-LICENSES.txt", "oughta"]:
        with open(os.path.join(d, f), "w") as out:
            out.write(f)
    os.mkdir(os.path.join(d, "out"))
    with open(os.path.join(d, "build.py"), "w", encoding="utf-8") as f:
        f.write(sys.argv[1])
    subprocess.run([sys.executable, "-I", "build.py", "oughta", "1.2.3", "linux_x86_64", "oughta"], cwd=d, check=True)
    with zipfile.ZipFile(os.path.join(d, "out", "oughta-1.2.3-py3-none-linux_x86_64.whl")) as z:
        print("\\n".join(z.namelist()))
        print("--")
        print(z.read("oughta-1.2.3.dist-info/METADATA").decode())
"""

# cargo-about's JSON for two licenses, one used by a crate the target isn't built from, and what
# about.jq makes of it for a target built from a 1.0 and c 3.0: only the licenses and crates of
# that target, in cargo-about's order.
SAMPLE = json.encode({"licenses": [
    {"name": "MIT License", "id": "MIT", "text": "MIT text", "used_by": [
        {"crate": {"name": "a", "version": "1.0"}},
        {"crate": {"name": "b", "version": "2.0"}},
        {"crate": {"name": "c", "version": "3.0"}},
    ]},
    {"name": "ISC License", "id": "ISC", "text": "ISC text", "used_by": [
        {"crate": {"name": "b", "version": "2.0"}},
    ]},
]})
SAMPLE_CRATES = "a 1.0\nc 3.0\n"
RULE = "=" * 80
SAMPLE_NOTICES = (
    "Third-party licenses\n\noughta's binary is built from the crates below. Each license is followed by the crates that use it.\n" +
    "\n" + RULE + "\nMIT License (MIT), used by:\n- a 1.0\n- c 3.0\n\nMIT text\n"
)

def wheel_script(text: str) -> str | None:
    start = text.find("<<'PY'\n")
    end = text.find("\n          PY\n")
    if start < 0 or end < start:
        return None
    lines = []
    for line in text[start + len("<<'PY'\n"):end].splitlines():
        lines.append(line[10:] if line.startswith("          ") else line)
    return "\n".join(lines) + "\n"

# The quoted strings of the first line that starts with `key = [`.
def quoted_list(text: str, key: str) -> list[str] | None:
    for line in text.splitlines():
        if line.strip().startswith(key + " = ["):
            parts = line.split("\"")
            return [parts[i] for i in range(1, len(parts), 2)]
    return None

# The first line holding every one of words, or None.
def line_with(text: str, words: list[str]) -> str | None:
    for line in text.splitlines():
        if all([w in line for w in words]):
            return line
    return None

# The targets of the build matrix, from its `- { target: X, ...` lines.
def matrix_targets(text: str) -> list[str]:
    targets = []
    for line in text.splitlines():
        if line.strip().startswith("- { target: "):
            targets.append(line.strip()[len("- { target: "):].split(",")[0].strip())
    return targets

GENERATE_WORDS = ["cargo about generate --frozen --fail \"${arguments[@]}\" --format json -o \"$RUNNER_TEMP/about.json\""]
ARGUMENTS_WORDS = ["for target in $targets; do arguments+=(--target \"$target\"); done"]
CRATES_WORDS = ["cargo tree --quiet --frozen --package oughta --target \"$target\" --edges normal --prefix none --format '{p}'"]
RENDER_WORDS = ["jq --raw-output --join-output --arg crates \"$crates\" --from-file about.jq \"$RUNNER_TEMP/about.json\" > \"licenses/$target.txt\""]

def judge(files: dict[str, str], wheel: str, rendered: str) -> Verdict:
    release = files[FILES[0]]
    problems = []
    generate = line_with(release, GENERATE_WORDS)
    steps = [generate, line_with(release, ARGUMENTS_WORDS), line_with(release, CRATES_WORDS), line_with(release, RENDER_WORDS)]
    place = line_with(release, ["cp \"$RUNNER_TEMP/licenses/${{ matrix.target }}.txt\" " + NOTICES])
    build = release.find("dist build --tag")
    if generate == None:
        problems.append("release.yml doesn't read every target's licenses in one cargo about generate --frozen --fail run")
    if steps[1] == None:
        problems.append("release.yml doesn't pass cargo-about every target")
    if steps[2] == None:
        problems.append("release.yml doesn't list each target's crates with cargo tree --package oughta --edges normal")
    if steps[3] == None:
        problems.append("release.yml doesn't write each target's notices with about.jq")
    targets = line_with(release, ["targets=\""]) or ""
    for target in matrix_targets(release):
        if (" %s " % target) not in (" " + targets.replace("\"", " ") + " "):
            problems.append("release.yml doesn't generate the notices of %s" % target)
    if place == None:
        problems.append("the build job doesn't put its target's notices in %s" % NOTICES)
    elif build < 0 or release.find(place) > build:
        problems.append("release.yml puts %s in place after dist builds the archive" % NOTICES)
    if "\n  build:\n    needs: licenses\n" not in release:
        problems.append("the build jobs don't wait for the licenses job")
    # Generated once, in the licenses job, not again in each build job.
    jobs = "\n" + release
    lo = jobs.find("\n  licenses:\n")
    hi = jobs.find("\n  build:\n")
    for line in steps:
        at = jobs.find("\n" + line + "\n") if line != None else -1
        if lo < 0 or hi < lo or at < lo or at > hi:
            problems.append("release.yml doesn't generate the notices in the licenses job")
            break
    if line_with(release, ["https://github.com/EmbarkStudios/cargo-about/releases/download/$ABOUT_VERSION/"]) == None:
        problems.append("release.yml doesn't install cargo-about at its pinned version")
    if line_with(release, ["cp ", NOTICES, "out/npm/"]) == None:
        problems.append("the npm platform package doesn't get a copy of %s" % NOTICES)
    if line_with(release, ["\"files\": [", NOTICES]) == None:
        problems.append("the npm platform package's files don't list %s" % NOTICES)
    if NOTICES not in (quoted_list(files[FILES[1]], "include") or []):
        problems.append("dist-workspace.toml doesn't include %s in the archives" % NOTICES)
    accepted = quoted_list(files[FILES[2]], "accepted")
    allowed = quoted_list(files[FILES[3]], "allow")
    if accepted == None or allowed == None or sorted(accepted) != sorted(allowed):
        problems.append("about.toml's accepted licenses aren't deny.toml's allowed ones: %r, %r" % (accepted, allowed))
    at = wheel.find("\n--\n")
    names = wheel[:at].splitlines() if at >= 0 else []
    metadata = wheel[at + 4:].splitlines() if at >= 0 else []
    if "oughta-1.2.3.dist-info/licenses/" + NOTICES not in names:
        problems.append("the wheel has no .dist-info/licenses/%s" % NOTICES)
    if "License-File: " + NOTICES not in metadata:
        problems.append("the wheel's METADATA has no License-File: %s" % NOTICES)
    if rendered != SAMPLE_NOTICES:
        problems.append("about.jq renders the sample as %r, not %r" % (rendered, SAMPLE_NOTICES))
    if len(problems) > 0:
        return Verdict.Fail("\n".join(problems))
    return Verdict.Pass

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, RELEASE + ["about.toml", "about.jq", "deny.toml"])

def probe(ctx: ProbeContext) -> Verdict:
    files = {}
    for path in FILES:
        text = ctx.read_file(path)
        if not text.is_ok:
            return Verdict.Fail("could not read %s: %s" % (path, text.error.message))
        files[path] = text.value.replace("\r\n", "\n")
    script = wheel_script(files[FILES[0]])
    if script == None:
        return Verdict.Fail("release.yml has no wheel script")
    rendered = ctx.run_command(["jq", "--raw-output", "--join-output", "--arg", "crates", SAMPLE_CRATES, "--from-file", "about.jq"], standard_input = SAMPLE)
    if not rendered.is_ok:
        return Verdict.Unknown("couldn't run jq: %s" % rendered.error.message)
    if rendered.value.exit_code != 0:
        return Verdict.Fail("jq exited %d on about.jq: %s" % (rendered.value.exit_code, rendered.value.standard_error.strip()))
    errors = []
    for python in ["python3", "python"]:
        built = ctx.run_command([python, "-I", "-c", BUILD, script])
        if not built.is_ok:
            errors.append("%s: %s" % (python, built.error.message))
            continue
        if built.value.exit_code != 0:
            errors.append("%s exited %d: %s" % (python, built.value.exit_code, built.value.standard_error.strip()))
            continue
        return judge(files, built.value.standard_output.replace("\r\n", "\n"), rendered.value.standard_output.replace("\r\n", "\n"))
    return Verdict.Unknown("couldn't build a wheel with Python:\n" + "\n".join(errors))

# Drill cases: one release file changed from a set that passes.
GOOD_RELEASE = """  licenses:
      - run: curl -fsSL -o "$RUNNER_TEMP/$asset" "https://github.com/EmbarkStudios/cargo-about/releases/download/$ABOUT_VERSION/$asset"
      - run: |
          targets="x86_64-unknown-linux-musl aarch64-apple-darwin"
          arguments=()
          for target in $targets; do arguments+=(--target "$target"); done
          cargo about generate --frozen --fail "${arguments[@]}" --format json -o "$RUNNER_TEMP/about.json"
          for target in $targets; do
            crates=$(cargo tree --quiet --frozen --package oughta --target "$target" --edges normal --prefix none --format '{p}' | sort -u)
            jq --raw-output --join-output --arg crates "$crates" --from-file about.jq "$RUNNER_TEMP/about.json" > "licenses/$target.txt"
          done

  build:
    needs: licenses
          - { target: x86_64-unknown-linux-musl, os: ubuntu-latest }
          - { target: aarch64-apple-darwin, os: macos-latest }
      - run: cp "$RUNNER_TEMP/licenses/${{ matrix.target }}.txt" THIRD-PARTY-LICENSES.txt
      - run: dist build --tag v1
          cp LICENSE-MIT LICENSE-APACHE THIRD-PARTY-LICENSES.txt out/npm/
           "files": ["bin/$EXE", "LICENSE-MIT", "LICENSE-APACHE", "THIRD-PARTY-LICENSES.txt"]}
"""
RENDER = "            jq --raw-output --join-output --arg crates \"$crates\" --from-file about.jq \"$RUNNER_TEMP/about.json\" > \"licenses/$target.txt\"\n"
PLACE = "      - run: cp \"$RUNNER_TEMP/licenses/${{ matrix.target }}.txt\" THIRD-PARTY-LICENSES.txt\n"
GOOD = {
    FILES[0]: GOOD_RELEASE,
    FILES[1]: "[dist]\ninclude = [\"THIRD-PARTY-LICENSES.txt\"]\n",
    FILES[2]: "accepted = [\"MIT\", \"Apache-2.0\"]\n",
    FILES[3]: "[licenses]\nallow = [\"Apache-2.0\", \"MIT\"]\n",
}
GOOD_WHEEL = "oughta-1.2.3.dist-info/METADATA\noughta-1.2.3.dist-info/licenses/THIRD-PARTY-LICENSES.txt\n--\nMetadata-Version: 2.4\nLicense-File: THIRD-PARTY-LICENSES.txt\n"

def drill(param: str) -> Verdict:
    files = dict(GOOD)
    wheel = GOOD_WHEEL
    rendered = SAMPLE_NOTICES
    if param.startswith("wheel:"):
        wheel = param[len("wheel:"):]
    elif param.startswith("rendered:"):
        rendered = param[len("rendered:"):]
    elif param != "":
        at = param.find(":")
        files[FILES[int(param[:at])]] = param[at + 1:]
    return judge(files, wheel, rendered)

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe)
        .drill_probe(drill, cases = [
            ("", Verdict.Pass),
            # Not read in one run, not with --frozen --fail, or not for every target.
            ("0:" + GOOD_RELEASE.replace("--frozen --fail \"${arguments[@]}\"", "--frozen --fail --target \"$target\""), Verdict.Fail),
            ("0:" + GOOD_RELEASE.replace("--frozen --fail ", ""), Verdict.Fail),
            # With the network: --locked alone asks a web service about every crate.
            ("0:" + GOOD_RELEASE.replace("generate --frozen", "generate --locked"), Verdict.Fail),
            ("0:" + GOOD_RELEASE.replace(" aarch64-apple-darwin\"", "\""), Verdict.Fail),
            # Each target's crates from another package's tree, with dev or build dependencies, or
            # its notices not written with about.jq.
            ("0:" + GOOD_RELEASE.replace("--package oughta ", ""), Verdict.Fail),
            ("0:" + GOOD_RELEASE.replace("--edges normal", "--edges normal,build"), Verdict.Fail),
            ("0:" + GOOD_RELEASE.replace(RENDER, ""), Verdict.Fail),
            # Not put in place, or only after the archive is built.
            ("0:" + GOOD_RELEASE.replace(PLACE, ""), Verdict.Fail),
            ("0:" + GOOD_RELEASE.replace(PLACE, "") + PLACE, Verdict.Fail),
            # The build jobs not waiting for them.
            ("0:" + GOOD_RELEASE.replace("    needs: licenses\n", ""), Verdict.Fail),
            # Written in each build job instead, still waiting for the licenses job.
            ("0:" + GOOD_RELEASE.replace(RENDER, "").replace(PLACE, RENDER + PLACE), Verdict.Fail),
            # cargo-about not pinned.
            ("0:" + GOOD_RELEASE.replace("releases/download/$ABOUT_VERSION/", "releases/latest/download/"), Verdict.Fail),
            # The npm platform package without the notices.
            ("0:" + GOOD_RELEASE.replace("LICENSE-APACHE THIRD-PARTY-LICENSES.txt out/npm/", "LICENSE-APACHE out/npm/"), Verdict.Fail),
            ("0:" + GOOD_RELEASE.replace(", \"THIRD-PARTY-LICENSES.txt\"]}", "]}"), Verdict.Fail),
            # The archive without them.
            ("1:[dist]\ninclude = []\n", Verdict.Fail),
            # cargo-about accepting a license deny.toml doesn't allow, or missing one.
            ("2:accepted = [\"MIT\", \"Apache-2.0\", \"GPL-3.0\"]\n", Verdict.Fail),
            ("2:accepted = [\"MIT\"]\n", Verdict.Fail),
            ("2:", Verdict.Fail),
            # The wheel without them, or not naming them.
            ("wheel:oughta-1.2.3.dist-info/METADATA\n--\nMetadata-Version: 2.4\nLicense-File: THIRD-PARTY-LICENSES.txt\n", Verdict.Fail),
            ("wheel:oughta-1.2.3.dist-info/licenses/THIRD-PARTY-LICENSES.txt\n--\nMetadata-Version: 2.4\n", Verdict.Fail),
            # about.jq keeping a crate or a license the target isn't built from.
            ("rendered:" + SAMPLE_NOTICES.replace("- a 1.0\n", "- a 1.0\n- b 2.0\n"), Verdict.Fail),
            ("rendered:" + SAMPLE_NOTICES + "\n" + RULE + "\nISC License (ISC), used by:\n- b 2.0\n\nISC text\n", Verdict.Fail),
        ])
    )
