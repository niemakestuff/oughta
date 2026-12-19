load("shared:changed.star", "RELEASE", "changed")

# Reads the release files: the build job generates the notices with a pinned cargo-about before
# dist builds the archive, dist puts them in the archive, the npm platform package copies and lists
# them, and cargo-about accepts exactly the licenses deny.toml allows. The wheel is built with
# release.yml's own wheel script, in a temporary directory with stand-ins for the files it reads.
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

def judge(files: dict[str, str], wheel: str) -> Verdict:
    release = files[FILES[0]]
    problems = []
    generate = release.find("cargo about generate")
    build = release.find("dist build --tag")
    if generate < 0 or line_with(release, ["cargo about generate", NOTICES]) == None:
        problems.append("release.yml doesn't generate %s with cargo about generate" % NOTICES)
    elif build < 0 or generate > build:
        problems.append("release.yml generates %s after dist builds the archive" % NOTICES)
    if line_with(release, ["cargo install cargo-about", "--version", "--locked"]) == None:
        problems.append("release.yml doesn't install a pinned cargo-about with --locked")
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
    if len(problems) > 0:
        return Verdict.Fail("\n".join(problems))
    return Verdict.Pass

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, RELEASE + ["about.toml", "about.hbs", "deny.toml"])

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
    errors = []
    for python in ["python3", "python"]:
        built = ctx.run_command([python, "-I", "-c", BUILD, script])
        if not built.is_ok:
            errors.append("%s: %s" % (python, built.error.message))
            continue
        if built.value.exit_code != 0:
            errors.append("%s exited %d: %s" % (python, built.value.exit_code, built.value.standard_error.strip()))
            continue
        return judge(files, built.value.standard_output.replace("\r\n", "\n"))
    return Verdict.Unknown("couldn't build a wheel with Python:\n" + "\n".join(errors))

# Drill cases: one release file changed from a set that passes.
GOOD_RELEASE = """      - run: cargo install cargo-about --version 0.8.4 --locked
      - run: cargo about generate about.hbs -o THIRD-PARTY-LICENSES.txt
      - run: dist build --tag v1
          cp LICENSE-MIT LICENSE-APACHE THIRD-PARTY-LICENSES.txt out/npm/
           "files": ["bin/$EXE", "LICENSE-MIT", "LICENSE-APACHE", "THIRD-PARTY-LICENSES.txt"]}
"""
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
    if param.startswith("wheel:"):
        wheel = param[len("wheel:"):]
    elif param != "":
        at = param.find(":")
        files[FILES[int(param[:at])]] = param[at + 1:]
    return judge(files, wheel)

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe)
        .set_drill_probe(drill, cases = [
            ("", Verdict.Pass),
            # Not generated, or generated after the archive is built.
            ("0:" + GOOD_RELEASE.replace("      - run: cargo about generate about.hbs -o THIRD-PARTY-LICENSES.txt\n", ""), Verdict.Fail),
            ("0:" + GOOD_RELEASE.replace("      - run: cargo about generate about.hbs -o THIRD-PARTY-LICENSES.txt\n", "") + "      - run: cargo about generate about.hbs -o THIRD-PARTY-LICENSES.txt\n", Verdict.Fail),
            # cargo-about not pinned.
            ("0:" + GOOD_RELEASE.replace(" --version 0.8.4", ""), Verdict.Fail),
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
        ])
    )
